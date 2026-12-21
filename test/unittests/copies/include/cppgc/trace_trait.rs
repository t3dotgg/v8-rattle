// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::garbage_collected::GarbageCollectedMixin;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest, custom_spaces_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_page_unittest, heap_registry_unittest,
    heap_statistics_collector_unittest, heap_unittest, liveness_broker_unittest, marker_unittest,
    marking_verifier_unittest, marking_visitor_unittest, member_unittest, minor_gc_unittest,
    object_size_trait_unittest, prefinalizer_unittest, sweeper_unittest, testing_unittest, visitor_unittest,
    write_barrier_unittest,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor, CustomPadding, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeNormalObject, LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed,
    MovableSampledHolder, SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTable, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2, CustomGCedWithDoubleWordAlignment,
    DefaultCompactableGCed, NotCompactableGCed, RegularGCed,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckMixinInConstructionBeforeInitializerList,
    CheckObjectInConstructionBeforeInitializerList, GCedWithMixinWithPostConstructionCallback,
    GCedWithPostConstructionCallback, UnmanagedMixinForcingVTable,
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
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithInlinedArray, InConstructionWithYoungRef, Large, NestedInConstructionWithYoungRef, SimpleGCed,
    SimpleGCedBase, Small,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::object_size_trait_unittest::{GCedWithMixin, UnmanagedMixinWithDouble};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, GCed, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedBase, GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable,
    GCedWithCustomWeakCallback, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{InlinedObject, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue, ExternalData,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
    GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<Cloner> {
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn get_trace_descriptor_weak_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_weak_persistent(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cross_thread_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_weak_cross_thread_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(self_)
    }

    pub unsafe fn trace_plain_cloner_persistent(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn trace_plain_cloner_weak_persistent(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn trace_plain_cloner_cross_thread_persistent(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn trace_plain_cloner_weak_cross_thread_persistent(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_void(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImpl::<GCed>::get_trace_descriptor_g_ced(self_)
    }

    pub unsafe fn trace_plain_g_ced_const(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithComposite> {
    pub unsafe fn get_trace_descriptor_plain(p0: *const rt::c_void) -> TraceDescriptor {
        Self::get_trace_descriptor(Ptr::new(p0))
    }

    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_g_ced_with_composite(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithComposite>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_composite(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_composite(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMembers> {
    #[inline]
    pub unsafe fn get_trace_descriptor_void(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(self_)
    }

    pub unsafe fn trace_plain_g_ced_with_members_const(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn trace_plain_g_ced_with_members(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeNormalObject> {
    pub unsafe fn trace_plain_large_normal_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<MovableSampledGCed> {
    pub unsafe fn trace_plain_movable_sampled_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<MovableSampledHolder> {
    #[inline]
    pub unsafe fn trace_movable_sampled_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<MovableSampledHolder>().trace(visitor);
    }

    pub unsafe fn trace_plain_movable_sampled_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_movable_sampled_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<AlignedCustomPadding> {
    pub unsafe fn trace_plain_aligned_custom_padding(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<AllocatingFinalizer> {
    pub unsafe fn trace_plain_allocating_finalizer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<BaseWithVirtualDestructor> {
    pub unsafe fn trace_plain_base_with_virtual_destructor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<BasicType> {
    pub unsafe fn trace_plain_basic_type(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CallbackInCtor> {
    pub unsafe fn trace_plain_callback_in_ctor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn trace_check_g_ced_with_mixin_in_construction_before_initializer_list(
        visitor: Ptr<Visitor>,
        self_: Ptr<rt::c_void>,
    ) {
        rt::base_after!(self_, UnmanagedMixinForcingVTable, CheckMixinInConstructionBeforeInitializerList)
            .trace(visitor);
    }

    pub unsafe fn trace_plain_check_g_ced_with_mixin_in_construction_before_initializer_list(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_check_g_ced_with_mixin_in_construction_before_initializer_list(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CheckObjectInConstructionBeforeInitializerList> {
    pub unsafe fn trace_plain_check_object_in_construction_before_initializer_list(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Child> {
    pub unsafe fn trace_plain_child(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<Parent>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<write_barrier_unittest::Child> {
    pub unsafe fn trace_plain_child(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<write_barrier_unittest::Child>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ChildOfBaseWithVirtualDestructor> {
    pub unsafe fn trace_plain_child_of_base_with_virtual_destructor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ClassWithName> {
    pub unsafe fn trace_plain_class_with_name(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CompactableGCed> {
    #[inline]
    pub unsafe fn trace_compactable_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<CompactableGCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_compactable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<custom_spaces_unittest::CompactableGCed> {
    pub unsafe fn trace_plain_compactable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CompactableHolder<10, 10>> {
    pub unsafe fn trace_plain_compactable_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CompactableHolder<1, 1>> {
    pub unsafe fn trace_plain_compactable_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CompactableHolder<3, 3>> {
    pub unsafe fn trace_plain_compactable_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Composite> {
    #[inline]
    pub unsafe fn trace_composite(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<Composite>().trace(visitor);
    }
}

impl TraceTraitBase<CompositeWithVtable> {
    #[inline]
    pub unsafe fn trace_composite_with_vtable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<CompositeWithVtable>().trace(visitor);
    }
}

impl TraceTraitBase<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn trace_concurrently_traceable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<ConcurrentlyTraceable>().trace(visitor);
    }

    pub unsafe fn trace_plain_concurrently_traceable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_concurrently_traceable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomGCed1> {
    pub unsafe fn trace_plain_custom_g_ced1(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomGCed2> {
    pub unsafe fn trace_plain_custom_g_ced2(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomGCedFinal1> {
    pub unsafe fn trace_plain_custom_g_ced_final1(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomGCedFinal2> {
    pub unsafe fn trace_plain_custom_g_ced_final2(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomGCedWithDoubleWordAlignment> {
    pub unsafe fn trace_plain_custom_g_ced_with_double_word_alignment(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CustomPadding> {
    pub unsafe fn trace_plain_custom_padding(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DefaultCompactableGCed> {
    pub unsafe fn trace_plain_default_compactable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DerivedGCed> {
    pub unsafe fn trace_plain_derived_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<DerivedGCed>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<member_unittest::DerivedGCed> {
    pub unsafe fn trace_plain_derived_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<member_unittest::DerivedGCed>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DestructionCounter> {
    pub unsafe fn trace_plain_destruction_counter(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DoubleWordAligned> {
    pub unsafe fn trace_plain_double_word_aligned(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DynamicallySized> {
    pub unsafe fn trace_plain_dynamically_sized(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DynamicallySizedObject> {
    pub unsafe fn trace_plain_dynamically_sized_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronHolder> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<EphemeronHolder>().trace(visitor);
    }

    pub unsafe fn trace_plain_ephemeron_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_ephemeron_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder_for_key_with_callback(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<EphemeronHolderForKeyWithCallback>().trace(visitor);
    }

    pub unsafe fn trace_plain_ephemeron_holder_for_key_with_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_ephemeron_holder_for_key_with_callback(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn trace_ephemeron_holder_with_mixins(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<EphemeronHolderWithMixins>().trace(visitor);
    }

    pub unsafe fn trace_plain_ephemeron_holder_with_mixins(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_ephemeron_holder_with_mixins(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ExpectAtomicPause> {
    pub unsafe fn trace_plain_expect_atomic_pause(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeFinalizable> {
    pub unsafe fn trace_plain_large_finalizable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<LargeFinalizable>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NormalFinalizable> {
    pub unsafe fn trace_plain_normal_finalizable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<NormalFinalizable>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Foo> {
    pub unsafe fn trace_plain_foo(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<GCInDestructor> {
    pub unsafe fn trace_plain_gc_in_destructor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<128>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<128>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_unittest::GCed<128>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<heap_page_unittest::GCed<128>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<128>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_unittest::GCed<131072>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<heap_page_unittest::GCed<131072>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<131072>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<131072>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<131072>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_unittest::GCed<1>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<heap_statistics_collector_unittest::GCed<1>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<sweeper_unittest::GCed<1>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<1>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_page_unittest::GCed<1>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<1>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<240>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<240>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<256>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<256>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_unittest::GCed<32>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<sweeper_unittest::GCed<32>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<32>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_page_unittest::GCed<32>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<32>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::GCed<64>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<64>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_page_unittest::GCed<64>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<64>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_unittest::GCed<64>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<heap_statistics_collector_unittest::GCed<65536>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<sweeper_unittest::GCed<8>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<sweeper_unittest::GCed<8>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<heap_page_unittest::GCed<8>> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<heap_page_unittest::GCed<8>>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<write_barrier_unittest::GCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marker_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<marker_unittest::GCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<marking_verifier_unittest::GCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<concurrent_marking_unittest::GCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<liveness_broker_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<ephemeron_pair_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<heap_registry_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<member_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<object_size_trait_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<garbage_collected_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<garbage_collected_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<prefinalizer_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<marking_visitor_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<allocation_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<testing_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<visitor_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<cross_thread_persistent_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<GCedExpectSweepingOnOwningThread> {
    pub unsafe fn trace_plain_g_ced_expect_sweeping_on_owning_thread(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedHolder<ConcurrentlyTraceable>> {
    pub unsafe fn trace_plain_concurrently_traceable_g_ced_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedHolder<concurrent_marking_unittest::GCed>> {
    pub unsafe fn trace_plain_g_ced_g_ced_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedHolder<GCedWithCallback>> {
    pub unsafe fn trace_plain_g_ced_with_callback_g_ced_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn trace_mixin(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedHolder<Mixin>>().trace_mixin(visitor);
    }

    pub unsafe fn trace_plain_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_mixin(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedHolder<NotConcurrentlyTraceable>> {
    pub unsafe fn trace_plain_not_concurrently_traceable_g_ced_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedMixinApplication> {
    pub unsafe fn trace_plain_g_ced_mixin_application(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GCedMixinApplication>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<marker_unittest::GCedWithCallback>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_callback(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCallback>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_callback(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marking_verifier_unittest::GCedWithCallback> {
    pub unsafe fn trace_plain_g_ced_with_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback_and_child(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCallbackAndChild>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_callback_and_child(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_callback_and_child(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn trace_g_ced_with_composite_with_vtable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCompositeWithVtable>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_composite_with_vtable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_composite_with_vtable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn trace_g_ced_with_const_weak_member(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithConstWeakMember>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_const_weak_member(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_const_weak_member(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_custom_weak_callback(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCustomWeakCallback>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_custom_weak_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_custom_weak_callback(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<minor_gc_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn trace_g_ced_with_custom_weak_callback(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<minor_gc_unittest::GCedWithCustomWeakCallback>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_custom_weak_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_custom_weak_callback(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithDestructor> {
    pub unsafe fn trace_plain_g_ced_with_destructor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_4(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithFinalizer> {
    pub unsafe fn trace_plain_g_ced_with_finalizer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithInConstructionCallback> {
    pub unsafe fn trace_plain_g_ced_with_in_construction_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithInConstructionCallbackWithMember> {
    pub unsafe fn trace_plain_g_ced_with_in_construction_callback_with_member(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_4(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithInlinedArray<Large>> {
    pub unsafe fn trace_plain_large_g_ced_with_inlined_array(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithInlinedArray<Small>> {
    pub unsafe fn trace_plain_small_g_ced_with_inlined_array(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<write_barrier_unittest::GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn trace_g_ced_with_inlined_array(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<write_barrier_unittest::GCedWithInlinedArray>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_inlined_array(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_inlined_array(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        rt::base_after!(self_, UnmanagedMixinWithDouble, GarbageCollectedMixin).dyn_trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_mixin(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ephemeron_pair_unittest::GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ephemeron_pair_unittest::GCedWithMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<prefinalizer_unittest::GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GarbageCollectedMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<concurrent_marking_unittest::GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<concurrent_marking_unittest::GCedWithMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marking_visitor_unittest::GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<marking_visitor_unittest::GCedWithMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<garbage_collected_unittest::GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GarbageCollectedMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMixinWithInConstructionCallback> {
    pub unsafe fn trace_plain_g_ced_with_mixin_with_in_construction_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GCedWithMixinWithInConstructionCallback>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMixinWithPostConstructionCallback> {
    pub unsafe fn trace_plain_g_ced_with_mixin_with_post_construction_callback(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_visitor_5(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMixins> {
    pub unsafe fn trace_plain_g_ced_with_mixins(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GarbageCollectedMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_composite(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithMultipleComposite>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_multiple_composite(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_multiple_composite(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn trace_g_ced_with_multiple_composite_uninitialized_vtable(
        visitor: Ptr<Visitor>,
        self_: Ptr<rt::c_void>,
    ) {
        self_.cast::<GCedWithMultipleCompositeUninitializedVtable>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_multiple_composite_uninitialized_vtable(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_g_ced_with_multiple_composite_uninitialized_vtable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMultipleMember<CompressedPointer>> {
    pub unsafe fn trace_plain_g_ced_with_multiple_member(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMultipleMember<RawPointer>> {
    pub unsafe fn trace_plain_g_ced_with_multiple_member(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithPostConstructionCallback> {
    pub unsafe fn trace_plain_g_ced_with_post_construction_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_5(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<HeapAllocatedArray> {
    pub unsafe fn trace_plain_heap_allocated_array(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Holder> {
    #[inline]
    pub unsafe fn trace_g_ced_with_callback_and_child_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<Holder>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_callback_and_child_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_callback_and_child_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<marker_unittest::Holder> {
    #[inline]
    pub unsafe fn trace_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<marker_unittest::Holder>().trace(visitor);
    }

    pub unsafe fn trace_plain_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<sweeper_unittest::Holder> {
    pub unsafe fn trace_plain_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    pub unsafe fn trace_plain_in_construction_with_young_ref_major(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    pub unsafe fn trace_plain_in_construction_with_young_ref_minor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_3(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<InlinedObject> {
    #[inline]
    pub unsafe fn trace_inlined_object(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<InlinedObject>().trace(visitor);
    }

    pub unsafe fn trace_plain_inlined_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_inlined_object(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<KeyWithCallback> {
    pub unsafe fn trace_plain_key_with_callback(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeDoubleWordAligned> {
    pub unsafe fn trace_plain_large_double_word_aligned(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<LargeDoubleWordAligned>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeObjectCheckingPayloadForZeroMemory> {
    pub unsafe fn trace_plain_large_object_checking_payload_for_zero_memory(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn trace_large_object_gc_during_ctor(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<LargeObjectGCDuringCtor>().trace(visitor);
    }

    pub unsafe fn trace_plain_large_object_gc_during_ctor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_large_object_gc_during_ctor(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeSampledObject> {
    pub unsafe fn trace_plain_large_sampled_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LinkedNode> {
    #[inline]
    pub unsafe fn trace_linked_node(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<LinkedNode>().trace(visitor);
    }

    pub unsafe fn trace_plain_linked_node(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_linked_node(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<MixinInstanceWithoutTrace> {
    pub unsafe fn trace_plain_mixin_instance_without_trace(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GCedMixin>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn trace_mutating_prefinalizer(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<MutatingPrefinalizer>().trace(visitor);
    }

    pub unsafe fn trace_plain_mutating_prefinalizer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_mutating_prefinalizer(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn trace_nested_in_construction_with_young_ref(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<NestedInConstructionWithYoungRef>().trace(visitor);
    }

    pub unsafe fn trace_plain_nested_in_construction_with_young_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_nested_in_construction_with_young_ref(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NoName> {
    pub unsafe fn trace_plain_no_name(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<NoName>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeNonFinalizable> {
    pub unsafe fn trace_plain_large_non_finalizable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<LargeNonFinalizable>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NormalNonFinalizable> {
    pub unsafe fn trace_plain_normal_non_finalizable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<NormalNonFinalizable>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NonTraceableGCed> {
    #[inline]
    pub unsafe fn trace_non_traceable_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<NonTraceableGCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_non_traceable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_non_traceable_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NotCompactableGCed> {
    pub unsafe fn trace_plain_not_compactable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn trace_not_concurrently_traceable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<NotConcurrentlyTraceable>().trace(visitor);
    }

    pub unsafe fn trace_plain_not_concurrently_traceable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_not_concurrently_traceable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn trace_object_with_ephemeron_pair(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<ObjectWithEphemeronPair>().trace(visitor);
    }

    pub unsafe fn trace_plain_object_with_ephemeron_pair(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_object_with_ephemeron_pair(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<OtherBasicType> {
    pub unsafe fn trace_plain_other_basic_type(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<OtherNoName> {
    pub unsafe fn trace_plain_other_no_name(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<OtherNoName>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Parent> {
    pub unsafe fn trace_plain_parent(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<Parent>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ParentWithMixinPointer> {
    pub unsafe fn trace_plain_parent_with_mixin_pointer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ParentWithMixinPointer>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<PointsBack> {
    #[inline]
    pub unsafe fn trace_points_back(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<PointsBack>().trace(visitor);
    }

    pub unsafe fn trace_plain_points_back(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_points_back(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<RegularGCed> {
    pub unsafe fn trace_plain_regular_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SampledObject> {
    pub unsafe fn trace_plain_sampled_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Large> {
    pub unsafe fn trace_plain_large_simple_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<SimpleGCedBase>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SimpleGCed<16>> {
    pub unsafe fn trace_plain_simple_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<SimpleGCedBase>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Small> {
    pub unsafe fn trace_plain_small_simple_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<SimpleGCedBase>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SimpleGCedBase> {
    pub unsafe fn trace_plain_simple_g_ced_base(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<SimpleGCedBase>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SimpleObject> {
    pub unsafe fn trace_plain_simple_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SubClass> {
    #[inline]
    pub unsafe fn trace_sub_class(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<SubClass>().trace(visitor);
    }

    pub unsafe fn trace_plain_sub_class(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_sub_class(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SubData> {
    pub unsafe fn trace_plain_sub_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<SuperClass> {
    pub unsafe fn trace_plain_super_class(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TraceCounter> {
    #[inline]
    pub unsafe fn trace_trace_counter(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<TraceCounter>().trace(visitor);
    }

    pub unsafe fn trace_plain_trace_counter(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_trace_counter(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TraceableGCed> {
    #[inline]
    pub unsafe fn trace_traceable_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<TraceableGCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_traceable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_traceable_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WeakTable> {
    #[inline]
    pub unsafe fn trace_weak_table(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WeakTable>().trace(visitor);
    }
}

impl TraceTraitBase<WeakTableBacking> {
    #[inline]
    pub unsafe fn trace_weak_table_backing(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WeakTableBacking>().trace(visitor);
    }

    pub unsafe fn trace_plain_weak_table_backing(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_weak_table_backing(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WeakTableHolder> {
    #[inline]
    pub unsafe fn trace_weak_table_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WeakTableHolder>().trace(visitor);
    }

    pub unsafe fn trace_plain_weak_table_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_weak_table_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedBase> {
    pub unsafe fn trace_plain_g_ced_base(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedInherited> {
    pub unsafe fn trace_plain_g_ced_inherited(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ConsoleImpl> {
    pub unsafe fn trace_plain_console_impl(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ConsoleImpl>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<BaseWithoutName> {
    pub unsafe fn trace_plain_base_without_name(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ExternalData> {
    pub unsafe fn trace_plain_external_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn trace_external_data_with_js_ref(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<ExternalDataWithJSRef>().trace(visitor);
    }

    pub unsafe fn trace_plain_external_data_with_js_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_external_data_with_js_ref(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn trace_g_ced(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<unified_heap_snapshot_unittest::GCed>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<unified_heap_unittest::GCed> {
    pub unsafe fn trace_plain_g_ced(p0: *mut Visitor, p1: *const rt::c_void) { Self::trace(Ptr::new(p0), Ptr::new(p1)) }
}

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn trace_g_ced_with_cpp_heap_external_js_ref(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithCppHeapExternalJSRef>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_cpp_heap_external_js_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_cpp_heap_external_js_ref(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithDynamicName> {
    pub unsafe fn trace_plain_g_ced_with_dynamic_name(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GCedWithDynamicName>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn trace_g_ced_with_heap_ref(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithHeapRef>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_heap_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_heap_ref(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithJSRef> {
    pub unsafe fn trace_plain_g_ced_with_js_ref(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<GCedWithJSRef>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithTracedReference> {
    #[inline]
    pub unsafe fn trace_g_ced_with_traced_reference(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithTracedReference>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_traced_reference(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_traced_reference(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn trace_in_construction_object_referring_to_global_handle(
        visitor: Ptr<Visitor>,
        self_: Ptr<rt::c_void>,
    ) {
        self_.cast::<InConstructionObjectReferringToGlobalHandle>().trace(visitor);
    }

    pub unsafe fn trace_plain_in_construction_object_referring_to_global_handle(
        p0: *mut Visitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_in_construction_object_referring_to_global_handle(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn trace_reset_reference_in_destructor_object(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<ResetReferenceInDestructorObject>().trace(visitor);
    }

    pub unsafe fn trace_plain_reset_reference_in_destructor_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_reset_reference_in_destructor_object(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn trace_resetting_pre_finalizer(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<ResettingPreFinalizer>().trace(visitor);
    }

    pub unsafe fn trace_plain_resetting_pre_finalizer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_resetting_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Wrappable> {
    #[inline]
    pub unsafe fn trace_wrappable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<Wrappable>().trace(visitor);
    }

    pub unsafe fn trace_plain_wrappable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wrappable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn trace_wrappable(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<young_unified_heap_unittest::Wrappable>().trace(visitor);
    }

    pub unsafe fn trace_plain_wrappable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wrappable(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WrappedContext> {
    pub unsafe fn trace_plain_wrapped_context(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<WrappedContext>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WrappedData> {
    #[inline]
    pub unsafe fn trace_wrapped_data(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WrappedData>().trace(visitor);
    }

    pub unsafe fn trace_plain_wrapped_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wrapped_data(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn trace_wrapped_with_conservative_gc_in_ctor(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WrappedWithConservativeGCInCtor>().trace(visitor);
    }

    pub unsafe fn trace_plain_wrapped_with_conservative_gc_in_ctor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wrapped_with_conservative_gc_in_ctor(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<unified_heap_snapshot_unittest::CompactableGCed> {
    pub unsafe fn trace_plain_compactable_g_ced(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn trace_compactable_holder(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<unified_heap_snapshot_unittest::CompactableHolder>().trace(visitor);
    }

    pub unsafe fn trace_plain_compactable_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_compactable_holder(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronContainer> {
    #[inline]
    pub unsafe fn trace_ephemeron_container(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<EphemeronContainer>().trace(visitor);
    }

    pub unsafe fn trace_plain_ephemeron_container(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_ephemeron_container(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn trace_ephemeron_container_backing(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<EphemeronContainerBacking>().trace(visitor);
    }

    pub unsafe fn trace_plain_ephemeron_container_backing(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_ephemeron_container_backing(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronKey> {
    pub unsafe fn trace_plain_ephemeron_key(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<EphemeronValue> {
    pub unsafe fn trace_plain_ephemeron_value(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn trace_g_ced_with_weak_member(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithWeakMember>().trace(visitor);
    }

    pub unsafe fn trace_plain_g_ced_with_weak_member(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_g_ced_with_weak_member(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<DummyWrappable> {
    pub unsafe fn trace_plain_dummy_wrappable(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<DummyWrappable>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_const(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCed>::trace_plain_g_ced_const) }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCed>::trace_plain_g_ced) }
    }
}

impl TraceTraitImpl<GCedWithMembers> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_members_const(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::trace_plain_g_ced_with_members_const),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_members(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::trace_plain_g_ced_with_members),
        }
    }
}

impl TraceTraitImpl<MovableSampledGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_movable_sampled_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledGCed>::trace_plain_movable_sampled_g_ced),
        }
    }
}

impl TraceTraitImpl<MovableSampledHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_movable_sampled_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledHolder>::trace_plain_movable_sampled_holder),
        }
    }
}

impl TraceTraitImpl<Child> {
    #[inline]
    pub unsafe fn get_trace_descriptor_child(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Child>::trace_plain_child) }
    }
}

impl TraceTraitImpl<Cloner> {
    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_weak_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_cross_thread_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_cross_thread_persistent),
        }
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_cloner_weak_cross_thread_persistent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_weak_cross_thread_persistent),
        }
    }
}

impl TraceTraitImpl<CompactableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableGCed>::trace_plain_compactable_g_ced),
        }
    }
}

impl TraceTraitImpl<CompactableHolder<10, 10>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableHolder<10, 10>>::trace_plain_compactable_holder),
        }
    }
}

impl TraceTraitImpl<CompactableHolder<1, 1>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableHolder<1, 1>>::trace_plain_compactable_holder),
        }
    }
}

impl TraceTraitImpl<CompactableHolder<3, 3>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableHolder<3, 3>>::trace_plain_compactable_holder),
        }
    }
}

impl TraceTraitImpl<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_concurrently_traceable(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ConcurrentlyTraceable>::trace_plain_concurrently_traceable),
        }
    }
}

impl TraceTraitImpl<DerivedGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_derived_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DerivedGCed>::trace_plain_derived_g_ced),
        }
    }
}

impl TraceTraitImpl<member_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_derived_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<member_unittest::DerivedGCed>::trace_plain_derived_g_ced),
        }
    }
}

impl TraceTraitImpl<DestructionCounter> {
    #[inline]
    pub unsafe fn get_trace_descriptor_destruction_counter(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DestructionCounter>::trace_plain_destruction_counter),
        }
    }
}

impl TraceTraitImpl<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_dynamically_sized_object(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DynamicallySizedObject>::trace_plain_dynamically_sized_object),
        }
    }
}

impl TraceTraitImpl<EphemeronHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolder>::trace_plain_ephemeron_holder),
        }
    }
}

impl TraceTraitImpl<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder_for_key_with_callback(
        self_: Ptr<rt::c_void>,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<EphemeronHolderForKeyWithCallback>::trace_plain_ephemeron_holder_for_key_with_callback,
            ),
        }
    }
}

impl TraceTraitImpl<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_holder_with_mixins(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolderWithMixins>::trace_plain_ephemeron_holder_with_mixins),
        }
    }
}

impl TraceTraitImpl<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn get_trace_descriptor_expect_atomic_pause(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExpectAtomicPause>::trace_plain_expect_atomic_pause),
        }
    }
}

impl TraceTraitImpl<Foo> {
    #[inline]
    pub unsafe fn get_trace_descriptor_foo(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Foo>::trace_plain_foo) }
    }
}

impl TraceTraitImpl<concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<concurrent_marking_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<cross_thread_persistent_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<liveness_broker_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<prefinalizer_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ephemeron_pair_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<testing_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<testing_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marking_visitor_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<visitor_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<write_barrier_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<marker_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<member_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<member_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marking_verifier_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_page_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_page_unittest::GCed<131072>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<1>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_statistics_collector_unittest::GCed<1>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<240>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<sweeper_unittest::GCed<256>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<heap_page_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<heap_page_unittest::GCed<8>>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_concurrently_traceable_g_ced_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::trace_plain_concurrently_traceable_g_ced_holder,
            ),
        }
    }
}

impl TraceTraitImpl<GCedHolder<concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_g_ced_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<concurrent_marking_unittest::GCed>>::trace_plain_g_ced_g_ced_holder,
            ),
        }
    }
}

impl TraceTraitImpl<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_g_ced_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<GCedWithCallback>>::trace_plain_g_ced_with_callback_g_ced_holder,
            ),
        }
    }
}

impl TraceTraitImpl<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mixin(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedHolder<Mixin>>::trace_plain_mixin),
        }
    }
}

impl TraceTraitImpl<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_not_concurrently_traceable_g_ced_holder(
        self_: Ptr<rt::c_void>,
    ) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::trace_plain_not_concurrently_traceable_g_ced_holder) }
    }
}

impl TraceTraitImpl<marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::GCedWithCallback>::trace_plain_g_ced_with_callback),
        }
    }
}

impl TraceTraitImpl<GCedWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallback>::trace_plain_g_ced_with_callback),
        }
    }
}

impl TraceTraitImpl<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_and_child(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallbackAndChild>::trace_plain_g_ced_with_callback_and_child),
        }
    }
}

impl TraceTraitImpl<GCedWithComposite> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_composite(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithComposite>::trace_plain_g_ced_with_composite),
        }
    }
}

impl TraceTraitImpl<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_composite_with_vtable(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCompositeWithVtable>::trace_plain_g_ced_with_composite_with_vtable),
        }
    }
}

impl TraceTraitImpl<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_const_weak_member(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithConstWeakMember>::trace_plain_g_ced_with_const_weak_member),
        }
    }
}

impl TraceTraitImpl<minor_gc_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_custom_weak_callback(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<minor_gc_unittest::GCedWithCustomWeakCallback>::trace_plain_g_ced_with_custom_weak_callback) }
    }
}

impl TraceTraitImpl<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_finalizer(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithFinalizer>::trace_plain_g_ced_with_finalizer),
        }
    }
}

impl TraceTraitImpl<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_in_construction_callback(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithInConstructionCallback>::trace_plain_g_ced_with_in_construction_callback,
            ),
        }
    }
}

impl TraceTraitImpl<GCedWithInlinedArray<Large>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_g_ced_with_inlined_array(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithInlinedArray<Large>>::trace_plain_large_g_ced_with_inlined_array),
        }
    }
}

impl TraceTraitImpl<GCedWithInlinedArray<Small>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_small_g_ced_with_inlined_array(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithInlinedArray<Small>>::trace_plain_small_g_ced_with_inlined_array),
        }
    }
}

impl TraceTraitImpl<prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixin(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<prefinalizer_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin),
        }
    }
}

impl TraceTraitImpl<GCedWithMixins> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixins(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixins>::trace_plain_g_ced_with_mixins),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_composite(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMultipleComposite>::trace_plain_g_ced_with_multiple_composite),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_composite_uninitialized_vtable(
        self_: Ptr<rt::c_void>,
    ) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::trace_plain_g_ced_with_multiple_composite_uninitialized_vtable) }
    }
}

impl TraceTraitImpl<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_member(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::trace_plain_g_ced_with_multiple_member,
            ),
        }
    }
}

impl TraceTraitImpl<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_multiple_member(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::trace_plain_g_ced_with_multiple_member,
            ),
        }
    }
}

impl TraceTraitImpl<marker_unittest::Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<marker_unittest::Holder>::trace_plain_holder),
        }
    }
}

impl TraceTraitImpl<Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_callback_and_child_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Holder>::trace_plain_g_ced_with_callback_and_child_holder),
        }
    }
}

impl TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_in_construction_with_young_ref_major(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::trace_plain_in_construction_with_young_ref_major) }
    }
}

impl TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_in_construction_with_young_ref_minor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::trace_plain_in_construction_with_young_ref_minor) }
    }
}

impl TraceTraitImpl<KeyWithCallback> {
    #[inline]
    pub unsafe fn get_trace_descriptor_key_with_callback(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<KeyWithCallback>::trace_plain_key_with_callback),
        }
    }
}

impl TraceTraitImpl<LargeSampledObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_sampled_object(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<LargeSampledObject>::trace_plain_large_sampled_object),
        }
    }
}

impl TraceTraitImpl<LinkedNode> {
    #[inline]
    pub unsafe fn get_trace_descriptor_linked_node(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<LinkedNode>::trace_plain_linked_node),
        }
    }
}

impl TraceTraitImpl<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mixin_instance_without_trace(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MixinInstanceWithoutTrace>::trace_plain_mixin_instance_without_trace),
        }
    }
}

impl TraceTraitImpl<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_mutating_prefinalizer(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MutatingPrefinalizer>::trace_plain_mutating_prefinalizer),
        }
    }
}

impl TraceTraitImpl<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_nested_in_construction_with_young_ref(
        self_: Ptr<rt::c_void>,
    ) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<NestedInConstructionWithYoungRef>::trace_plain_nested_in_construction_with_young_ref,
            ),
        }
    }
}

impl TraceTraitImpl<NonTraceableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_non_traceable_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NonTraceableGCed>::trace_plain_non_traceable_g_ced),
        }
    }
}

impl TraceTraitImpl<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_not_concurrently_traceable(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NotConcurrentlyTraceable>::trace_plain_not_concurrently_traceable),
        }
    }
}

impl TraceTraitImpl<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn get_trace_descriptor_object_with_ephemeron_pair(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ObjectWithEphemeronPair>::trace_plain_object_with_ephemeron_pair),
        }
    }
}

impl TraceTraitImpl<Parent> {
    #[inline]
    pub unsafe fn get_trace_descriptor_parent(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Parent>::trace_plain_parent) }
    }
}

impl TraceTraitImpl<PointsBack> {
    #[inline]
    pub unsafe fn get_trace_descriptor_points_back(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<PointsBack>::trace_plain_points_back),
        }
    }
}

impl TraceTraitImpl<Large> {
    #[inline]
    pub unsafe fn get_trace_descriptor_large_simple_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Large>::trace_plain_large_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCed<16>>::trace_plain_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<Small> {
    #[inline]
    pub unsafe fn get_trace_descriptor_small_simple_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Small>::trace_plain_small_simple_g_ced),
        }
    }
}

impl TraceTraitImpl<SimpleGCedBase> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_g_ced_base(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedBase>::trace_plain_simple_g_ced_base),
        }
    }
}

impl TraceTraitImpl<SimpleObject> {
    #[inline]
    pub unsafe fn get_trace_descriptor_simple_object(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleObject>::trace_plain_simple_object),
        }
    }
}

impl TraceTraitImpl<SubClass> {
    #[inline]
    pub unsafe fn get_trace_descriptor_sub_class(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SubClass>::trace_plain_sub_class),
        }
    }
}

impl TraceTraitImpl<SubData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_sub_data(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<SubData>::trace_plain_sub_data) }
    }
}

impl TraceTraitImpl<SuperClass> {
    #[inline]
    pub unsafe fn get_trace_descriptor_super_class(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SuperClass>::trace_plain_super_class),
        }
    }
}

impl TraceTraitImpl<TraceCounter> {
    #[inline]
    pub unsafe fn get_trace_descriptor_trace_counter(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceCounter>::trace_plain_trace_counter),
        }
    }
}

impl TraceTraitImpl<TraceableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_traceable_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::trace_plain_traceable_g_ced),
        }
    }
}

impl TraceTraitImpl<WeakTableBacking> {
    #[inline]
    pub unsafe fn get_trace_descriptor_weak_table_backing(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableBacking>::trace_plain_weak_table_backing),
        }
    }
}

impl TraceTraitImpl<WeakTableHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_weak_table_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableHolder>::trace_plain_weak_table_holder),
        }
    }
}

impl TraceTraitImpl<GCedBase> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_base(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedBase>::trace_plain_g_ced_base),
        }
    }
}

impl TraceTraitImpl<BaseWithoutName> {
    #[inline]
    pub unsafe fn get_trace_descriptor_base_without_name(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<BaseWithoutName>::trace_plain_base_without_name),
        }
    }
}

impl TraceTraitImpl<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_external_data_with_js_ref(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExternalDataWithJSRef>::trace_plain_external_data_with_js_ref),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<unified_heap_unittest::GCed>::trace_plain_g_ced),
        }
    }
}

impl TraceTraitImpl<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithCppHeapExternalJSRef>::trace_plain_g_ced_with_cpp_heap_external_js_ref,
            ),
        }
    }
}

impl TraceTraitImpl<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_dynamic_name(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithDynamicName>::trace_plain_g_ced_with_dynamic_name),
        }
    }
}

impl TraceTraitImpl<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_heap_ref(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithHeapRef>::trace_plain_g_ced_with_heap_ref),
        }
    }
}

impl TraceTraitImpl<GCedWithJSRef> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_js_ref(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithJSRef>::trace_plain_g_ced_with_js_ref),
        }
    }
}

impl TraceTraitImpl<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_resetting_pre_finalizer(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ResettingPreFinalizer>::trace_plain_resetting_pre_finalizer),
        }
    }
}

impl TraceTraitImpl<Wrappable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrappable(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Wrappable>::trace_plain_wrappable),
        }
    }
}

impl TraceTraitImpl<young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrappable(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<young_unified_heap_unittest::Wrappable>::trace_plain_wrappable),
        }
    }
}

impl TraceTraitImpl<WrappedContext> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrapped_context(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedContext>::trace_plain_wrapped_context),
        }
    }
}

impl TraceTraitImpl<WrappedData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_wrapped_data(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedData>::trace_plain_wrapped_data),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_g_ced(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<unified_heap_snapshot_unittest::CompactableGCed>::trace_plain_compactable_g_ced,
            ),
        }
    }
}

impl TraceTraitImpl<unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_compactable_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<unified_heap_snapshot_unittest::CompactableHolder>::trace_plain_compactable_holder,
            ),
        }
    }
}

impl TraceTraitImpl<EphemeronContainer> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_container(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronContainer>::trace_plain_ephemeron_container),
        }
    }
}

impl TraceTraitImpl<EphemeronKey> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_key(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronKey>::trace_plain_ephemeron_key),
        }
    }
}

impl TraceTraitImpl<EphemeronValue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_ephemeron_value(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronValue>::trace_plain_ephemeron_value),
        }
    }
}

impl TraceTraitImpl<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_weak_member(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithWeakMember>::trace_plain_g_ced_with_weak_member),
        }
    }
}
