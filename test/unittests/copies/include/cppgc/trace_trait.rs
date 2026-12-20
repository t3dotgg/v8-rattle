// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::garbage_collected::{GarbageCollectedMixin, GarbageCollectedMixin_vtable};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::trace_trait::{
    TraceDescriptor, TraceTraitBase, TraceTraitBase_CompactableHolder_1, TraceTraitBase_CompactableHolder_10,
    TraceTraitBase_CompactableHolder_3, TraceTraitBase_GCedWithInlinedArray_Large,
    TraceTraitBase_GCedWithInlinedArray_Small, TraceTraitBase_InlinedObject_Large, TraceTraitBase_InlinedObject_Small,
    TraceTraitImpl_CompactableHolder_10_0, TraceTraitImpl_CompactableHolder_1_0, TraceTraitImpl_CompactableHolder_3_0,
    TraceTraitImpl_GCedWithInlinedArray_Large_0, TraceTraitImpl_GCedWithInlinedArray_Small_0,
    internal_TraceTraitBase_Inner_a0f52, internal_TraceTraitBase_Inner_c3c83, internal_TraceTraitImpl_14d4b,
};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding_16, CallbackInCtor,
    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    CustomPadding_16, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
    SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTable, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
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
    GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, InlinedObject, InlinedObject_Inner,
    NestedInConstructionWithYoungRef_0, SimpleGCed, SimpleGCedBase,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DestructionCounter, GCed, GCed_vtable, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedBase, GCedInherited, GCedWithMixin, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedMixinApplication, GCedMixin_vtable, GCedWithComposite,
    GCedWithCompositeWithVtable, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass, SuperClass_vtable,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::ParentWithMixinPointer;
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, BaseWithoutName_vtable, EphemeronContainer, EphemeronContainerBacking, EphemeronKey,
    EphemeronValue, ExternalData, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName,
    GCedWithJSRef, GCedWithTracedReference, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

impl TraceTraitBase<GCed> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ef972(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCed>::internal_GetTraceDescriptor_void_ptr_84bf6(self_)
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a88d0(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCed>::internal_GetTraceDescriptor_void_ptr_261a9(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_44671(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCed_vtable)).Trace)(self_ as *const GCed, visitor);
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_86d73(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCed_vtable)).Trace)(self_ as *const GCed, visitor);
    }
}

impl TraceTraitBase<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1355f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_642e7(self_)
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_20a10(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_b6c69(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_806de(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::Trace(self_ as *const GCedWithMembers, visitor);
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f6947(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::Trace(self_ as *const GCedWithMembers, visitor);
    }
}

impl TraceTraitBase<MovableSampledGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_658ee(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<MovableSampledGCed>::internal_GetTraceDescriptor_void_ptr_da747(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_18598(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<MovableSampledHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5b66b(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<MovableSampledHolder>::internal_GetTraceDescriptor_void_ptr_57f6d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_deed0(visitor: *mut Visitor, self_: *const rt::c_void) {
        MovableSampledHolder::Trace(self_ as *const MovableSampledHolder, visitor);
    }
}

impl TraceTraitBase<Child> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_37230(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Child>::internal_GetTraceDescriptor_void_ptr_b0b30(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_8c2cf(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::Trace(self_ as *const Parent, visitor);
    }
}

impl TraceTraitBase<Cloner> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ffa68(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Cloner>::internal_GetTraceDescriptor_void_ptr_b4d7a(self_)
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f810f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Cloner>::internal_GetTraceDescriptor_void_ptr_c0de8(self_)
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_40cfb(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Cloner>::internal_GetTraceDescriptor_void_ptr_925c5(self_)
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4e23d(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Cloner>::internal_GetTraceDescriptor_void_ptr_b5882(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_bef44(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4d70d(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_ca581(visitor: *mut Visitor, self_: *const rt::c_void) {}

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d2b97(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f0649(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<CompactableGCed>::internal_GetTraceDescriptor_void_ptr_f6fc1(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_33ae6(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableGCed::Trace(self_ as *const CompactableGCed, visitor);
    }
}

impl TraceTraitBase_CompactableHolder_10 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_559f6(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_10_0::internal_GetTraceDescriptor_void_ptr_0ef2c(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c4a85(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<10, 10>::Trace(self_ as *const CompactableHolder<10, 10>, visitor);
    }
}

impl TraceTraitBase_CompactableHolder_1 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_506af(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_1_0::internal_GetTraceDescriptor_void_ptr_58780(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0decb(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<1, 1>::Trace(self_ as *const CompactableHolder<1, 1>, visitor);
    }
}

impl TraceTraitBase_CompactableHolder_3 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4ed33(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_3_0::internal_GetTraceDescriptor_void_ptr_bd6e4(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_34c30(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::<3, 3>::Trace(self_ as *const CompactableHolder<3, 3>, visitor);
    }
}

impl TraceTraitBase<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5b6ed(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<ConcurrentlyTraceable>::internal_GetTraceDescriptor_void_ptr_f76c7(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_af596(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const ConcurrentlyTraceable)).Trace(visitor);
    }
}

impl TraceTraitBase<DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_68426(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_b449e(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4a1b7(visitor: *mut Visitor, self_: *const rt::c_void) {
        DerivedGCed::Trace(self_ as *const DerivedGCed, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_13cbc(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed>::internal_GetTraceDescriptor_void_ptr_ff395(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4cbd9(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            visitor,
        );
    }
}

impl TraceTraitBase<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_bed44(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<DestructionCounter>::internal_GetTraceDescriptor_void_ptr_677dd(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_239f2(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_3745f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<DynamicallySizedObject>::internal_GetTraceDescriptor_void_ptr_7cc04(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_74489(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EphemeronHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_26982(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronHolder>::internal_GetTraceDescriptor_void_ptr_b966d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6dfc6(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolder::Trace(self_ as *const EphemeronHolder, visitor);
    }
}

impl TraceTraitBase<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_10efd(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronHolderForKeyWithCallback>::internal_GetTraceDescriptor_void_ptr_1127b(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_44597(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderForKeyWithCallback::Trace(self_ as *const EphemeronHolderForKeyWithCallback, visitor);
    }
}

impl TraceTraitBase<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e2902(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronHolderWithMixins>::internal_GetTraceDescriptor_void_ptr_cca3f(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_dac00(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderWithMixins::Trace(self_ as *const EphemeronHolderWithMixins, visitor);
    }
}

impl TraceTraitBase<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_39137(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<ExpectAtomicPause>::internal_GetTraceDescriptor_void_ptr_45990(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5864a(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Foo> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f572f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Foo>::internal_GetTraceDescriptor_void_ptr_ed238(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_dd68c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_db14b(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_GetTraceDescriptor_void_ptr_ca645(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6322c(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<131072>::local_Trace_Visitor_ptr_const_8dd77(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ee807(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_GetTraceDescriptor_void_ptr_0b1c0(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_9fb05(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_6dbf5(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_GetTraceDescriptor_void_ptr_70514(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_10f28(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<1>::local_Trace_Visitor_ptr_const_a82c5(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_70697(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_GetTraceDescriptor_void_ptr_be7e2(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1a03a(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<240>::local_Trace_Visitor_ptr_const_89539(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_aa562(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_GetTraceDescriptor_void_ptr_a7454(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5dad6(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<256>::local_Trace_Visitor_ptr_const_3bbd6(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5b03a(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_GetTraceDescriptor_void_ptr_fa3f9(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a12bf(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<8>::local_Trace_Visitor_ptr_const_06bac(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c3254(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ca115(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5c175(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marker_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_cfb52(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_90491(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_75377(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ed278(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c2805(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_293e2(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_283f4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_6e4f9(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4d4e4(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e00e2(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_62d45(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6f30a(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b2bd3(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_7ff64(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_020bf(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed_vtable)).Trace)(
            self_ as *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f0fc8(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cca04(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_52ce0(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d05fb(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_710ec(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_9934c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1817a(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_1f7c4(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_89b1a(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0d9bd(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_6b49d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6e074(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_fe1b8(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_112a7(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c9776(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const crate::test_::unittests::heap::cppgc::member_unittest::GCed_vtable)).Trace)(
            self_ as *const crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_59a73(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_9f515(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7801d(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_dc391(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedHolder<ConcurrentlyTraceable>>::internal_GetTraceDescriptor_void_ptr_663dc(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_29595(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<ConcurrentlyTraceable>::local_Trace_Visitor_ptr_const_5ffac(
            self_ as *const GCedHolder<ConcurrentlyTraceable>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e69ca(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
        >::internal_GetTraceDescriptor_void_ptr_b2dcd(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_07ce2(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::local_Trace_Visitor_ptr_const_0d775(self_ as *const GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>, visitor);
    }
}

impl TraceTraitBase<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_220aa(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedHolder<GCedWithCallback>>::internal_GetTraceDescriptor_void_ptr_4767e(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f3059(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<GCedWithCallback>::local_Trace_Visitor_ptr_const_253d5(
            self_ as *const GCedHolder<GCedWithCallback>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_fe403(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedHolder<Mixin>>::internal_GetTraceDescriptor_void_ptr_62fa9(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2dad4(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<Mixin>::local_Trace_Visitor_ptr_const_07e3b(self_ as *const GCedHolder<Mixin>, visitor);
    }
}

impl TraceTraitBase<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_09652(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedHolder<NotConcurrentlyTraceable>>::internal_GetTraceDescriptor_void_ptr_1671f(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2fcf5(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder::<NotConcurrentlyTraceable>::local_Trace_Visitor_ptr_const_5b93b(
            self_ as *const GCedHolder<NotConcurrentlyTraceable>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f47f7(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::internal_GetTraceDescriptor_void_ptr_f43af(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_62901(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c45a4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCallback>::internal_GetTraceDescriptor_void_ptr_ad6e2(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d3576(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallback::Trace(self_ as *const GCedWithCallback, visitor);
    }
}

impl TraceTraitBase<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b39d4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCallbackAndChild>::internal_GetTraceDescriptor_void_ptr_5766d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_54e15(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallbackAndChild::Trace(self_ as *const GCedWithCallbackAndChild, visitor);
    }
}

impl TraceTraitBase<GCedWithComposite> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_04713(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithComposite>::internal_GetTraceDescriptor_void_ptr_951c8(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1520b(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithComposite::Trace(self_ as *const GCedWithComposite, visitor);
    }
}

impl TraceTraitBase<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4035a(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCompositeWithVtable>::internal_GetTraceDescriptor_void_ptr_da377(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6931a(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCompositeWithVtable::Trace(self_ as *const GCedWithCompositeWithVtable, visitor);
    }
}

impl TraceTraitBase<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_89984(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithConstWeakMember>::internal_GetTraceDescriptor_void_ptr_01914(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1beca(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithConstWeakMember::Trace(self_ as *const GCedWithConstWeakMember, visitor);
    }
}

impl TraceTraitBase<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ddf6c(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCustomWeakCallback>::internal_GetTraceDescriptor_void_ptr_0b21d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_85f04(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCustomWeakCallback::Trace(self_ as *const GCedWithCustomWeakCallback, visitor);
    }
}

impl TraceTraitBase<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c2230(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithFinalizer>::internal_GetTraceDescriptor_void_ptr_31e06(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0b029(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_27dea(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_c87d2(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_863d8(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2c93c(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithInlinedArray_Large_0::internal_GetTraceDescriptor_void_ptr_ecd57(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_825cd(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray::<SimpleGCed<131072>>::local_Trace_Visitor_ptr_const_fe657(
            self_ as *const GCedWithInlinedArray<SimpleGCed<131072>>,
            visitor,
        );
    }
}

impl TraceTraitBase_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_63b54(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithInlinedArray_Small_0::internal_GetTraceDescriptor_void_ptr_d09f1(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f81a2(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray::<SimpleGCed<64>>::local_Trace_Visitor_ptr_const_aea64(
            self_ as *const GCedWithInlinedArray<SimpleGCed<64>>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_35292(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMixin>::internal_GetTraceDescriptor_void_ptr_2ad3a(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c26fe(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<GCedWithMixins> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_98421(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMixins>::internal_GetTraceDescriptor_void_ptr_e4c50(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0f91c(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_3962c(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMultipleComposite>::internal_GetTraceDescriptor_void_ptr_27093(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d417b(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleComposite::Trace(self_ as *const GCedWithMultipleComposite, visitor);
    }
}

impl TraceTraitBase<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_29202(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMultipleCompositeUninitializedVtable>::internal_GetTraceDescriptor_void_ptr_feac8(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_da6d5(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleCompositeUninitializedVtable::Trace(
            self_ as *const GCedWithMultipleCompositeUninitializedVtable,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_8767a(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMultipleMember<CompressedPointer>>::internal_GetTraceDescriptor_void_ptr_bec27(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_304db(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember::<CompressedPointer>::local_Trace_Visitor_ptr_const_d04b6(
            self_ as *const GCedWithMultipleMember<CompressedPointer>,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5c9b9(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMultipleMember<RawPointer>>::internal_GetTraceDescriptor_void_ptr_ef2ee(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d391e(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember::<RawPointer>::local_Trace_Visitor_ptr_const_7cc58(
            self_ as *const GCedWithMultipleMember<RawPointer>,
            visitor,
        );
    }
}

impl TraceTraitBase<Holder_GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_778ad(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Holder_GCedWithCallbackAndChild>::internal_GetTraceDescriptor_void_ptr_a8807(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_37db4(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder_GCedWithCallbackAndChild::Trace(self_ as *const Holder_GCedWithCallbackAndChild, visitor);
    }
}

impl TraceTraitBase<Holder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2c1d5(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Holder>::internal_GetTraceDescriptor_void_ptr_fe29d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c806f(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::Trace(self_ as *const Holder, visitor);
    }
}

impl TraceTraitBase<InConstructionWithYoungRef<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_73b90(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<InConstructionWithYoungRef<1>>::internal_GetTraceDescriptor_void_ptr_d23e5(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_25c4f(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef::<1>::Trace(self_ as *const InConstructionWithYoungRef<1>, visitor);
    }
}

impl TraceTraitBase<InConstructionWithYoungRef<0>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5a787(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<InConstructionWithYoungRef<0>>::internal_GetTraceDescriptor_void_ptr_bcc9a(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_46714(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef::<0>::Trace(self_ as *const InConstructionWithYoungRef<0>, visitor);
    }
}

impl TraceTraitBase<KeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c5c70(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<KeyWithCallback>::internal_GetTraceDescriptor_void_ptr_22bee(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1c4ec(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<LargeSampledObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_029c1(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<LargeSampledObject>::internal_GetTraceDescriptor_void_ptr_22b51(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d7658(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<LinkedNode> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e91ea(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<LinkedNode>::internal_GetTraceDescriptor_void_ptr_a9ea4(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7daf1(visitor: *mut Visitor, self_: *const rt::c_void) {
        LinkedNode::Trace(self_ as *const LinkedNode, visitor);
    }
}

impl TraceTraitBase<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_76967(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<MixinInstanceWithoutTrace>::internal_GetTraceDescriptor_void_ptr_17d1d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_24f01(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixin::Trace(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_6310d(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<MutatingPrefinalizer>::internal_GetTraceDescriptor_void_ptr_31abe(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b9684(visitor: *mut Visitor, self_: *const rt::c_void) {
        MutatingPrefinalizer::Trace(self_ as *const MutatingPrefinalizer, visitor);
    }
}

impl TraceTraitBase<NestedInConstructionWithYoungRef_0> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_7bb56(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<NestedInConstructionWithYoungRef_0>::internal_GetTraceDescriptor_void_ptr_8d589(
            self_,
        )
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c9be6(visitor: *mut Visitor, self_: *const rt::c_void) {
        NestedInConstructionWithYoungRef_0::Trace(self_ as *const NestedInConstructionWithYoungRef_0, visitor);
    }
}

impl TraceTraitBase<NonTraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1fdb7(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<NonTraceableGCed>::internal_GetTraceDescriptor_void_ptr_dc003(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b70ff(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonTraceableGCed::Trace(self_ as *const NonTraceableGCed, visitor);
    }
}

impl TraceTraitBase<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5fbc4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<NotConcurrentlyTraceable>::internal_GetTraceDescriptor_void_ptr_730f0(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_724bc(visitor: *mut Visitor, self_: *const rt::c_void) {
        NotConcurrentlyTraceable::Trace(self_ as *const NotConcurrentlyTraceable, visitor);
    }
}

impl TraceTraitBase<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d807b(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<ObjectWithEphemeronPair>::internal_GetTraceDescriptor_void_ptr_5878e(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f4470(visitor: *mut Visitor, self_: *const rt::c_void) {
        ObjectWithEphemeronPair::Trace(self_ as *const ObjectWithEphemeronPair, visitor);
    }
}

impl TraceTraitBase<Parent> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0af6c(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Parent>::internal_GetTraceDescriptor_void_ptr_b733b(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_bf53c(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::Trace(self_ as *const Parent, visitor);
    }
}

impl TraceTraitBase<PointsBack> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a2086(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<PointsBack>::internal_GetTraceDescriptor_void_ptr_95fd7(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_56d62(visitor: *mut Visitor, self_: *const rt::c_void) {
        PointsBack::Trace(self_ as *const PointsBack, visitor);
    }
}

impl TraceTraitBase<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_20f1c(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SimpleGCed<131072>>::internal_GetTraceDescriptor_void_ptr_788e0(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_e5d4e(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_639a4(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SimpleGCed<16>>::internal_GetTraceDescriptor_void_ptr_4055a(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a3288(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f1ec2(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SimpleGCed<64>>::internal_GetTraceDescriptor_void_ptr_19614(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1ac63(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleGCedBase> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c546e(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SimpleGCedBase>::internal_GetTraceDescriptor_void_ptr_ee448(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_8ce18(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase<SimpleObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_530f9(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SimpleObject>::internal_GetTraceDescriptor_void_ptr_368a2(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_51320(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SubClass> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5bc0e(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SubClass>::internal_GetTraceDescriptor_void_ptr_dd3c7(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_e65de(visitor: *mut Visitor, self_: *const rt::c_void) {
        SubClass::Trace(self_ as *const SubClass, visitor);
    }
}

impl TraceTraitBase<SubData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_07bb6(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SubData>::internal_GetTraceDescriptor_void_ptr_f5d48(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6a73e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SuperClass> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_05178(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<SuperClass>::internal_GetTraceDescriptor_void_ptr_1229e(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_e1484(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const SuperClass_vtable)).Trace)(self_ as *const SuperClass, visitor);
    }
}

impl TraceTraitBase<TraceCounter> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_de4af(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<TraceCounter>::internal_GetTraceDescriptor_void_ptr_118a1(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_e66e1(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceCounter::Trace(self_ as *const TraceCounter, visitor);
    }
}

impl TraceTraitBase<TraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_99ff7(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<TraceableGCed>::internal_GetTraceDescriptor_void_ptr_a6bf0(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c8ecc(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceableGCed::Trace(self_ as *const TraceableGCed, visitor);
    }
}

impl TraceTraitBase<WeakTableBacking> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a105d(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<WeakTableBacking>::internal_GetTraceDescriptor_void_ptr_afd17(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f4972(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableBacking::Trace(self_ as *const WeakTableBacking, visitor);
    }
}

impl TraceTraitBase<WeakTableHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a335f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<WeakTableHolder>::internal_GetTraceDescriptor_void_ptr_b4c51(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_23054(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableHolder::Trace(self_ as *const WeakTableHolder, visitor);
    }
}

impl TraceTraitBase<GCedBase> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_03247(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedBase>::internal_GetTraceDescriptor_void_ptr_74724(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4de52(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<BaseWithoutName> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a9ec7(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<BaseWithoutName>::internal_GetTraceDescriptor_void_ptr_4d857(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1d6d5(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const BaseWithoutName_vtable)).Trace)(self_ as *const BaseWithoutName, visitor);
    }
}

impl TraceTraitBase<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_19079(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<ExternalDataWithJSRef>::internal_GetTraceDescriptor_void_ptr_b4bd3(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2b65f(visitor: *mut Visitor, self_: *const rt::c_void) {
        ExternalDataWithJSRef::Trace(self_ as *const ExternalDataWithJSRef, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_70732(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_5a68f(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_68f8d(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_cd638(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_f8f81(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_23b33(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_fc5bf(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithCppHeapExternalJSRef>::internal_GetTraceDescriptor_void_ptr_b4dcd(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a0634(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::Trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2ed7f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithDynamicName>::internal_GetTraceDescriptor_void_ptr_0c897(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f5ed1(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDynamicName::Trace(self_ as *const GCedWithDynamicName, visitor);
    }
}

impl TraceTraitBase<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0049b(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithHeapRef>::internal_GetTraceDescriptor_void_ptr_afd4a(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5377f(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithHeapRef::Trace(self_ as *const GCedWithHeapRef, visitor);
    }
}

impl TraceTraitBase<GCedWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e6c29(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithJSRef>::internal_GetTraceDescriptor_void_ptr_5e530(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_ff690(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithJSRef::Trace(self_ as *const GCedWithJSRef, visitor);
    }
}

impl TraceTraitBase<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_350e1(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<ResettingPreFinalizer>::internal_GetTraceDescriptor_void_ptr_68510(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_56c21(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResettingPreFinalizer::Trace(self_ as *const ResettingPreFinalizer, visitor);
    }
}

impl TraceTraitBase<Wrappable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_46491(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Wrappable>::internal_GetTraceDescriptor_void_ptr_e92f4(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_3f4ea(visitor: *mut Visitor, self_: *const rt::c_void) {
        Wrappable::Trace(self_ as *const Wrappable, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_610fd(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_GetTraceDescriptor_void_ptr_f905f(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a0303(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            visitor,
        );
    }
}

impl TraceTraitBase<WrappedContext> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b7123(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<WrappedContext>::internal_GetTraceDescriptor_void_ptr_bf2c0(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c66ec(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedContext::Trace(self_ as *const WrappedContext, visitor);
    }
}

impl TraceTraitBase<WrappedData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1bb73(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<WrappedData>::internal_GetTraceDescriptor_void_ptr_8a720(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_23966(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedData::Trace(self_ as *const WrappedData, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0829b(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        >::internal_GetTraceDescriptor_void_ptr_314c9(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_18523(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_103a1(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
        >::internal_GetTraceDescriptor_void_ptr_0214d(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7ff45(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
            visitor,
        );
    }
}

impl TraceTraitBase<EphemeronContainer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a36f0(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronContainer>::internal_GetTraceDescriptor_void_ptr_343fd(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1aea7(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainer::Trace(self_ as *const EphemeronContainer, visitor);
    }
}

impl TraceTraitBase<EphemeronKey> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2508d(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronKey>::internal_GetTraceDescriptor_void_ptr_ff61a(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c897a(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EphemeronValue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d8ce1(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<EphemeronValue>::internal_GetTraceDescriptor_void_ptr_95256(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_23f5e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d226f(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithWeakMember>::internal_GetTraceDescriptor_void_ptr_e5240(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0b6e2(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithWeakMember::Trace(self_ as *const GCedWithWeakMember, visitor);
    }
}

impl
    TraceTraitBase<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject>
{
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b0a82(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<AlignedCustomPadding_16> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a0c0b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_1d956(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_709a6(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<BasicType> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_3678f(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CallbackInCtor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_76d70(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b59a2(visitor: *mut Visitor, self_: *const rt::c_void) {
        CheckMixinInConstructionBeforeInitializerList::Trace(
            &raw const (*(self_ as *const CheckGCedWithMixinInConstructionBeforeInitializerList))
                .base_CheckMixinInConstructionBeforeInitializerList,
            visitor,
        );
    }
}

impl TraceTraitBase<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_bf69b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_8d830(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child,
            visitor,
        );
    }
}

impl TraceTraitBase<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_135d0(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ClassWithName> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b6c17(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::custom_spaces_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_43f08(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Composite> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d5cef(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const Composite)).Trace(visitor);
    }
}

impl TraceTraitBase<CompositeWithVtable> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_241b3(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompositeWithVtable::Trace(self_ as *const CompositeWithVtable, visitor);
    }
}

impl TraceTraitBase<CustomGCed1> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_ca181(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCed2> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b0279(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a2e3b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_64573(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomGCedWithDoubleWordAlignment> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_20a94(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CustomPadding_16> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_89688(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DefaultCompactableGCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7472e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4fc7c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<DynamicallySized> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d6cc8(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Finalizable<131072>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_474ec(visitor: *mut Visitor, self_: *const rt::c_void) {
        Finalizable::<131072>::local_Trace_Visitor_ptr_const_99b56(self_ as *const Finalizable<131072>, visitor);
    }
}

impl TraceTraitBase<Finalizable<32>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_cdaa7(visitor: *mut Visitor, self_: *const rt::c_void) {
        Finalizable::<32>::local_Trace_Visitor_ptr_const_7c9b0(self_ as *const Finalizable<32>, visitor);
    }
}

impl TraceTraitBase<GCInDestructor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d511d(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_8a5c8(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<128>::local_Trace_Visitor_ptr_const_ea456(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_12f31(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<128>::local_Trace_Visitor_ptr_const_26ea5(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_32878(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_55a1d(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<131072>::local_Trace_Visitor_ptr_const_98ec6(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_69b66(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d74be(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<1>::local_Trace_Visitor_ptr_const_0b500(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c8310(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_00a60(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<32>::local_Trace_Visitor_ptr_const_3ad6b(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_97401(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<32>::local_Trace_Visitor_ptr_const_39b3f(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2063a(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_cf703(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<64>::local_Trace_Visitor_ptr_const_0d0fb(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0f45c(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<64>::local_Trace_Visitor_ptr_const_38c94(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_29344(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7431b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a5d3c(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<8>::local_Trace_Visitor_ptr_const_b10e9(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_9ec59(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4289e(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7997c(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_49cf4(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5e667(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5100c(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCedMixin_vtable)).Trace)(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase<GCedMixinApplication> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_774f9(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixinApplication::Trace(self_ as *const GCedMixinApplication, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_cfa21(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_93133(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithDestructor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6a597(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDestructor::Trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBase<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_12510(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDestructor::Trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0666e(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7f8b1(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_683f8(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(self_ as *const GarbageCollectedMixin, visitor);
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f4edb(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d228d(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_209ea(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(&raw const (*(self_
            as *const crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin))
            .base_Mixin
            .base as *const *const GarbageCollectedMixin_vtable))
            .Trace)(
            &raw const (*(self_
                as *const crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin))
                .base_Mixin
                .base,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixinWithInConstructionCallback> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_605f0(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMixinWithInConstructionCallback::Trace(
            self_ as *const GCedWithMixinWithInConstructionCallback,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithMixinWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f2d6f(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<GCedWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f7bc4(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase<HeapAllocatedArray> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_4cac4(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_5df9d(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_Inner_c3c83 {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d22dd(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Inner::<SimpleGCed<131072>>::local_Trace_Visitor_ptr_const_f7728(
            self_ as *const InlinedObject_Inner<SimpleGCed<131072>>,
            visitor,
        );
    }
}

impl TraceTraitBase_InlinedObject_Large {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c5f70(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject::<SimpleGCed<131072>>::local_Trace_Visitor_ptr_const_182c3(
            self_ as *const InlinedObject<SimpleGCed<131072>>,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_Inner_a0f52 {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c707c(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Inner::<SimpleGCed<64>>::local_Trace_Visitor_ptr_const_9e61b(
            self_ as *const InlinedObject_Inner<SimpleGCed<64>>,
            visitor,
        );
    }
}

impl TraceTraitBase_InlinedObject_Small {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c7a91(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject::<SimpleGCed<64>>::local_Trace_Visitor_ptr_const_e442f(
            self_ as *const InlinedObject<SimpleGCed<64>>,
            visitor,
        );
    }
}

impl TraceTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_83435(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject,
            visitor,
        );
    }
}

impl TraceTraitBase<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_51a03(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeDoubleWordAligned::Trace(self_ as *const LargeDoubleWordAligned, visitor);
    }
}

impl TraceTraitBase<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_09d25(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6ffbd(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeObjectGCDuringCtor::Trace(self_ as *const LargeObjectGCDuringCtor, visitor);
    }
}

impl TraceTraitBase<NoName> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_43b96(visitor: *mut Visitor, self_: *const rt::c_void) {
        NoName::Trace(self_ as *const NoName, visitor);
    }
}

impl TraceTraitBase<NonFinalizable<131072>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_657c8(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonFinalizable::<131072>::local_Trace_Visitor_ptr_const_3e1a7(self_ as *const NonFinalizable<131072>, visitor);
    }
}

impl TraceTraitBase<NonFinalizable<32>> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_97a10(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonFinalizable::<32>::local_Trace_Visitor_ptr_const_2c207(self_ as *const NonFinalizable<32>, visitor);
    }
}

impl TraceTraitBase<NotCompactableGCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_91edd(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<OtherBasicType> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_afaba(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<OtherNoName> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_94481(visitor: *mut Visitor, self_: *const rt::c_void) {
        OtherNoName::Trace(self_ as *const OtherNoName, visitor);
    }
}

impl TraceTraitBase<ParentWithMixinPointer> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_fc99b(visitor: *mut Visitor, self_: *const rt::c_void) {
        ParentWithMixinPointer::Trace(self_ as *const ParentWithMixinPointer, visitor);
    }
}

impl TraceTraitBase<RegularGCed> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2988b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<SampledObject> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_dbfcb(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<WeakTable> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_6cad3(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTable::Trace(self_ as *const WeakTable, visitor);
    }
}

impl TraceTraitBase<GCedInherited> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_57568(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ConsoleImpl> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a76c0(visitor: *mut Visitor, self_: *const rt::c_void) {
        ConsoleImpl::Trace(self_ as *const ConsoleImpl, visitor);
    }
}

impl TraceTraitBase<ExternalData> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_a826f(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<GCedWithTracedReference> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0dc57(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithTracedReference::Trace(self_ as *const GCedWithTracedReference, visitor);
    }
}

impl TraceTraitBase<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_d4cfc(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionObjectReferringToGlobalHandle::Trace(
            self_ as *const InConstructionObjectReferringToGlobalHandle,
            visitor,
        );
    }
}

impl TraceTraitBase<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_c624d(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResetReferenceInDestructorObject::Trace(self_ as *const ResetReferenceInDestructorObject, visitor);
    }
}

impl TraceTraitBase<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_e4391(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedWithConservativeGCInCtor::Trace(self_ as *const WrappedWithConservativeGCInCtor, visitor);
    }
}

impl TraceTraitBase<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_07675(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainerBacking::Trace(self_ as *const EphemeronContainerBacking, visitor);
    }
}

impl TraceTraitBase<DummyWrappable> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_462e4(visitor: *mut Visitor, self_: *const rt::c_void) {
        DummyWrappable::Trace(self_ as *const DummyWrappable, visitor);
    }
}

impl internal_TraceTraitImpl_14d4b<GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_84bf6(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCed>::internal_Trace_Visitor_ptr_void_ptr_44671),
        }
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_261a9(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCed>::internal_Trace_Visitor_ptr_void_ptr_86d73),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_642e7(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::internal_Trace_Visitor_ptr_void_ptr_806de),
        }
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b6c69(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMembers>::internal_Trace_Visitor_ptr_void_ptr_f6947),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<MovableSampledGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_da747(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledGCed>::internal_Trace_Visitor_ptr_void_ptr_18598),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<MovableSampledHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_57f6d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MovableSampledHolder>::internal_Trace_Visitor_ptr_void_ptr_deed0),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Child> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b0b30(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Child>::internal_Trace_Visitor_ptr_void_ptr_8c2cf),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Cloner> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b4d7a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_bef44),
        }
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c0de8(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_4d70d),
        }
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_925c5(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_ca581),
        }
    }

    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b5882(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_d2b97),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f6fc1(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_33ae6),
        }
    }
}

impl TraceTraitImpl_CompactableHolder_10_0 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0ef2c(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_CompactableHolder_10::internal_Trace_Visitor_ptr_void_ptr_c4a85),
        }
    }
}

impl TraceTraitImpl_CompactableHolder_1_0 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_58780(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_CompactableHolder_1::internal_Trace_Visitor_ptr_void_ptr_0decb),
        }
    }
}

impl TraceTraitImpl_CompactableHolder_3_0 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_bd6e4(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_CompactableHolder_3::internal_Trace_Visitor_ptr_void_ptr_34c30),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f76c7(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ConcurrentlyTraceable>::internal_Trace_Visitor_ptr_void_ptr_af596),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ff395(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed>::internal_Trace_Visitor_ptr_void_ptr_4cbd9) }
    }
}

impl internal_TraceTraitImpl_14d4b<DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b449e(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DerivedGCed>::internal_Trace_Visitor_ptr_void_ptr_4a1b7),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_677dd(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DestructionCounter>::internal_Trace_Visitor_ptr_void_ptr_239f2),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_7cc04(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<DynamicallySizedObject>::internal_Trace_Visitor_ptr_void_ptr_74489),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b966d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolder>::internal_Trace_Visitor_ptr_void_ptr_6dfc6),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1127b(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<EphemeronHolderForKeyWithCallback>::internal_Trace_Visitor_ptr_void_ptr_44597,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_cca3f(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronHolderWithMixins>::internal_Trace_Visitor_ptr_void_ptr_dac00),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_45990(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExpectAtomicPause>::internal_Trace_Visitor_ptr_void_ptr_5864a),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Foo> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ed238(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Foo>::internal_Trace_Visitor_ptr_void_ptr_dd68c),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1f7c4(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_89b1a) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_cca04(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_52ce0) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ca115(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_5c175) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_112a7(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_c9776) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_62d45(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_6f30a) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_90491(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_75377) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c2805(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_293e2) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_6e4f9(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_4d4e4) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_6b49d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_6e074) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_7ff64(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_020bf) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_710ec(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_9934c) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_9f515(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_7801d) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ca645(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_6322c) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0b1c0(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_9fb05) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_70514(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_10f28) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_be7e2(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_Trace_Visitor_ptr_void_ptr_1a03a) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a7454(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_Trace_Visitor_ptr_void_ptr_5dad6) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_fa3f9(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_Trace_Visitor_ptr_void_ptr_a12bf) }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_663dc(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::internal_Trace_Visitor_ptr_void_ptr_29595,
            ),
        }
    }
}

impl
    internal_TraceTraitImpl_14d4b<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>
{
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b2dcd(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>::internal_Trace_Visitor_ptr_void_ptr_07ce2) }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4767e(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedHolder<GCedWithCallback>>::internal_Trace_Visitor_ptr_void_ptr_f3059),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_62fa9(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedHolder<Mixin>>::internal_Trace_Visitor_ptr_void_ptr_2dad4),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1671f(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::internal_Trace_Visitor_ptr_void_ptr_2fcf5,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f43af(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::internal_Trace_Visitor_ptr_void_ptr_62901) }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ad6e2(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallback>::internal_Trace_Visitor_ptr_void_ptr_d3576),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5766d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCallbackAndChild>::internal_Trace_Visitor_ptr_void_ptr_54e15),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithComposite> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_951c8(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithComposite>::internal_Trace_Visitor_ptr_void_ptr_1520b),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_da377(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCompositeWithVtable>::internal_Trace_Visitor_ptr_void_ptr_6931a),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_01914(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithConstWeakMember>::internal_Trace_Visitor_ptr_void_ptr_1beca),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0b21d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCustomWeakCallback>::internal_Trace_Visitor_ptr_void_ptr_85f04),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_31e06(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithFinalizer>::internal_Trace_Visitor_ptr_void_ptr_0b029),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c87d2(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithInConstructionCallback>::internal_Trace_Visitor_ptr_void_ptr_863d8),
        }
    }
}

impl TraceTraitImpl_GCedWithInlinedArray_Large_0 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ecd57(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithInlinedArray_Large::internal_Trace_Visitor_ptr_void_ptr_825cd),
        }
    }
}

impl TraceTraitImpl_GCedWithInlinedArray_Small_0 {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d09f1(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithInlinedArray_Small::internal_Trace_Visitor_ptr_void_ptr_f81a2),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_2ad3a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_c26fe),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMixins> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e4c50(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixins>::internal_Trace_Visitor_ptr_void_ptr_0f91c),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_27093(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMultipleComposite>::internal_Trace_Visitor_ptr_void_ptr_d417b),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_feac8(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::internal_Trace_Visitor_ptr_void_ptr_da6d5) }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_bec27(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::internal_Trace_Visitor_ptr_void_ptr_304db,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ef2ee(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::internal_Trace_Visitor_ptr_void_ptr_d391e,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Holder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_fe29d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Holder>::internal_Trace_Visitor_ptr_void_ptr_c806f),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Holder_GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a8807(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<Holder_GCedWithCallbackAndChild>::internal_Trace_Visitor_ptr_void_ptr_37db4,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<InConstructionWithYoungRef<1>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d23e5(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<InConstructionWithYoungRef<1>>::internal_Trace_Visitor_ptr_void_ptr_25c4f),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<InConstructionWithYoungRef<0>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_bcc9a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<InConstructionWithYoungRef<0>>::internal_Trace_Visitor_ptr_void_ptr_46714),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<KeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_22bee(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<KeyWithCallback>::internal_Trace_Visitor_ptr_void_ptr_1c4ec),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<LargeSampledObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_22b51(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<LargeSampledObject>::internal_Trace_Visitor_ptr_void_ptr_d7658),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<LinkedNode> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a9ea4(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<LinkedNode>::internal_Trace_Visitor_ptr_void_ptr_7daf1),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_17d1d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MixinInstanceWithoutTrace>::internal_Trace_Visitor_ptr_void_ptr_24f01),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_31abe(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MutatingPrefinalizer>::internal_Trace_Visitor_ptr_void_ptr_b9684),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<NestedInConstructionWithYoungRef_0> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_8d589(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<NestedInConstructionWithYoungRef_0>::internal_Trace_Visitor_ptr_void_ptr_c9be6,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<NonTraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_dc003(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NonTraceableGCed>::internal_Trace_Visitor_ptr_void_ptr_b70ff),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_730f0(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<NotConcurrentlyTraceable>::internal_Trace_Visitor_ptr_void_ptr_724bc),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5878e(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ObjectWithEphemeronPair>::internal_Trace_Visitor_ptr_void_ptr_f4470),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Parent> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b733b(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Parent>::internal_Trace_Visitor_ptr_void_ptr_bf53c),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<PointsBack> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_95fd7(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<PointsBack>::internal_Trace_Visitor_ptr_void_ptr_56d62),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_788e0(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_e5d4e),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4055a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCed<16>>::internal_Trace_Visitor_ptr_void_ptr_a3288),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_19614(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCed<64>>::internal_Trace_Visitor_ptr_void_ptr_1ac63),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SimpleGCedBase> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ee448(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleGCedBase>::internal_Trace_Visitor_ptr_void_ptr_8ce18),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SimpleObject> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_368a2(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SimpleObject>::internal_Trace_Visitor_ptr_void_ptr_51320),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SubClass> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_dd3c7(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SubClass>::internal_Trace_Visitor_ptr_void_ptr_e65de),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SubData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f5d48(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SubData>::internal_Trace_Visitor_ptr_void_ptr_6a73e),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<SuperClass> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1229e(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<SuperClass>::internal_Trace_Visitor_ptr_void_ptr_e1484),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<TraceCounter> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_118a1(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceCounter>::internal_Trace_Visitor_ptr_void_ptr_e66e1),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<TraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a6bf0(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TraceableGCed>::internal_Trace_Visitor_ptr_void_ptr_c8ecc),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<WeakTableBacking> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_afd17(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableBacking>::internal_Trace_Visitor_ptr_void_ptr_f4972),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<WeakTableHolder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b4c51(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WeakTableHolder>::internal_Trace_Visitor_ptr_void_ptr_23054),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedBase> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_74724(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedBase>::internal_Trace_Visitor_ptr_void_ptr_4de52),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<BaseWithoutName> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_4d857(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<BaseWithoutName>::internal_Trace_Visitor_ptr_void_ptr_1d6d5),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b4bd3(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ExternalDataWithJSRef>::internal_Trace_Visitor_ptr_void_ptr_2b65f),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f8f81(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_23b33) }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5a68f(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_68f8d) }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_b4dcd(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::internal_Trace_Visitor_ptr_void_ptr_a0634),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0c897(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithDynamicName>::internal_Trace_Visitor_ptr_void_ptr_f5ed1),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_afd4a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithHeapRef>::internal_Trace_Visitor_ptr_void_ptr_5377f),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_5e530(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithJSRef>::internal_Trace_Visitor_ptr_void_ptr_ff690),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_68510(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ResettingPreFinalizer>::internal_Trace_Visitor_ptr_void_ptr_56c21),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Wrappable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e92f4(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Wrappable>::internal_Trace_Visitor_ptr_void_ptr_3f4ea),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_f905f(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_Trace_Visitor_ptr_void_ptr_a0303) }
    }
}

impl internal_TraceTraitImpl_14d4b<WrappedContext> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_bf2c0(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedContext>::internal_Trace_Visitor_ptr_void_ptr_c66ec),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<WrappedData> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_8a720(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<WrappedData>::internal_Trace_Visitor_ptr_void_ptr_23966),
        }
    }
}

impl
    internal_TraceTraitImpl_14d4b<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    >
{
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_314c9(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<
                    crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
                >::internal_Trace_Visitor_ptr_void_ptr_18523,
            ),
        }
    }
}

impl
    internal_TraceTraitImpl_14d4b<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
    >
{
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_0214d(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(
                TraceTraitBase::<
                    crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
                >::internal_Trace_Visitor_ptr_void_ptr_7ff45,
            ),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronContainer> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_343fd(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronContainer>::internal_Trace_Visitor_ptr_void_ptr_1aea7),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronKey> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_ff61a(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronKey>::internal_Trace_Visitor_ptr_void_ptr_c897a),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<EphemeronValue> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_95256(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<EphemeronValue>::internal_Trace_Visitor_ptr_void_ptr_23f5e),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_e5240(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithWeakMember>::internal_Trace_Visitor_ptr_void_ptr_0b6e2),
        }
    }
}
