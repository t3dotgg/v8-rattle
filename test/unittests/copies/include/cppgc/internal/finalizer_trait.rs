// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImpl_Custom, FinalizerTraitImpl_Destructor,
};
use crate::test_::unittests::execution::thread_termination_unittest::{ConsoleImpl, ConsoleImpl_vtable};
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeObjectCheckingPayloadForZeroMemory;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::Finalizable;
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
};
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase, TypeWithDestructor,
    TypeWithVirtualDestructorBase, TypeWithVirtualDestructorBase_vtable,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BaseWithVirtualDestructor_vtable, ChildOfBaseWithVirtualDestructor,
    ChildOfBaseWithVirtualDestructor_vtable,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallbackWithMember,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCed;
use crate::test_::unittests::heap::cppgc::name_trait_unittest::ClassWithName;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DestructionCounter;
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor, Holder};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithCompositeWithVtable, GCedWithMultipleCompositeUninitializedVtable,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    PointsBack, SubClass, SubData, SuperClass, SuperClass_vtable,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    CompactableGCed_vtable, GCedWithDynamicName, GCedWithDynamicName_vtable, GCedWithWeakMember, WrappedContext,
    WrappedContext_vtable,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{ResetReferenceInDestructorObject, Wrappable};
use crate::test_::unittests::snapshot::serialize_unittest::{DummyWrappable, DummyWrappable_vtable};

impl FinalizerTraitImpl_Custom<TypeWithCustomFinalizationMethod> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_97f44(obj: *mut rt::c_void) {
        TypeWithCustomFinalizationMethod::FinalizeGarbageCollectedObject(obj as *mut TypeWithCustomFinalizationMethod);
    }
}

impl FinalizerTraitImpl_Custom<TypeWithCustomFinalizationMethodAtBase> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_948f5(obj: *mut rt::c_void) {
        TypeWithCustomFinalizationMethodAtBase::FinalizeGarbageCollectedObject(
            obj as *mut TypeWithCustomFinalizationMethodAtBase,
        );
    }
}

impl FinalizerTraitImpl_Destructor<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_91c81(obj: *mut rt::c_void) {
        AllocatingFinalizer::dtor(obj as *mut AllocatingFinalizer);
    }
}

impl FinalizerTraitImpl_Destructor<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_53a97(obj: *mut rt::c_void) {
        ((**(obj as *const *const BaseWithVirtualDestructor_vtable)).destroy)(obj as *mut BaseWithVirtualDestructor);
    }
}

impl FinalizerTraitImpl_Destructor<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_3eecc(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChildOfBaseWithVirtualDestructor_vtable)).destroy)(
            obj as *mut ChildOfBaseWithVirtualDestructor,
        );
    }
}

impl FinalizerTraitImpl_Destructor<Cloner> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_c9bf5(obj: *mut rt::c_void) { Cloner::local_dtor_0e70f(obj as *mut Cloner); }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_64bcf(obj: *mut rt::c_void) { Cloner::local_dtor_604ff(obj as *mut Cloner); }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_c1ee7(obj: *mut rt::c_void) { Cloner::local_dtor_f50ec(obj as *mut Cloner); }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_85e6c(obj: *mut rt::c_void) { Cloner::local_dtor_b533d(obj as *mut Cloner); }
}

impl FinalizerTraitImpl_Destructor<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_1ae04(obj: *mut rt::c_void) {
        CompactableGCed::dtor(obj as *mut CompactableGCed);
    }
}

impl FinalizerTraitImpl_Destructor<CustomGCed1> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_0be5a(obj: *mut rt::c_void) { CustomGCed1::dtor(obj as *mut CustomGCed1); }
}

impl FinalizerTraitImpl_Destructor<CustomGCed2> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_10a07(obj: *mut rt::c_void) { CustomGCed2::dtor(obj as *mut CustomGCed2); }
}

impl FinalizerTraitImpl_Destructor<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_52a9c(obj: *mut rt::c_void) {
        CustomGCedFinal1::dtor(obj as *mut CustomGCedFinal1);
    }
}

impl FinalizerTraitImpl_Destructor<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_ee0a0(obj: *mut rt::c_void) {
        CustomGCedFinal2::dtor(obj as *mut CustomGCedFinal2);
    }
}

impl FinalizerTraitImpl_Destructor<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_6bda3(obj: *mut rt::c_void) {
        DestructionCounter::dtor(obj as *mut DestructionCounter);
    }
}

impl FinalizerTraitImpl_Destructor<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_9bbc8(obj: *mut rt::c_void) {
        ExpectAtomicPause::dtor(obj as *mut ExpectAtomicPause);
    }
}

impl FinalizerTraitImpl_Destructor<Foo> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_2dde5(obj: *mut rt::c_void) { Foo::dtor(obj as *mut Foo); }
}

impl FinalizerTraitImpl_Destructor<GCInDestructor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_15ce1(obj: *mut rt::c_void) {
        GCInDestructor::dtor(obj as *mut GCInDestructor);
    }
}

impl FinalizerTraitImpl_Destructor<GCed> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_f8a70(obj: *mut rt::c_void) { GCed::dtor(obj as *mut GCed); }
}

impl FinalizerTraitImpl_Destructor<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_245e8(obj: *mut rt::c_void) {
        GCedExpectSweepingOnOwningThread::dtor(obj as *mut GCedExpectSweepingOnOwningThread);
    }
}

impl FinalizerTraitImpl_Destructor<GCedWithDestructor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_61a98(obj: *mut rt::c_void) {
        GCedWithDestructor::dtor(obj as *mut GCedWithDestructor);
    }
}

impl FinalizerTraitImpl_Destructor<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_8d565(obj: *mut rt::c_void) {
        GCedWithFinalizer::dtor(obj as *mut GCedWithFinalizer);
    }
}

impl FinalizerTraitImpl_Destructor<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_97f72(obj: *mut rt::c_void) {
        GCedWithInConstructionCallbackWithMember::dtor(obj as *mut GCedWithInConstructionCallbackWithMember);
    }
}

impl FinalizerTraitImpl_Destructor<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_06228(obj: *mut rt::c_void) {
        GCedWithMembers::dtor(obj as *mut GCedWithMembers);
    }
}

impl FinalizerTraitImpl_Destructor<Holder> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_223dc(obj: *mut rt::c_void) { Holder::dtor(obj as *mut Holder); }
}

impl FinalizerTraitImpl_Destructor<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_905b3(obj: *mut rt::c_void) {
        LargeObjectCheckingPayloadForZeroMemory::dtor(obj as *mut LargeObjectCheckingPayloadForZeroMemory);
    }
}

impl FinalizerTraitImpl_Destructor<PointsBack> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_8d841(obj: *mut rt::c_void) { PointsBack::dtor(obj as *mut PointsBack); }
}

impl FinalizerTraitImpl_Destructor<SubClass> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_91c69(obj: *mut rt::c_void) { SubClass::dtor(obj as *mut SubClass); }
}

impl FinalizerTraitImpl_Destructor<SubData> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_99f57(obj: *mut rt::c_void) { SubData::dtor(obj as *mut SubData); }
}

impl FinalizerTraitImpl_Destructor<SuperClass> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_f10a2(obj: *mut rt::c_void) {
        ((**(obj as *const *const SuperClass_vtable)).destroy)(obj as *mut SuperClass);
    }
}

impl FinalizerTraitImpl_Destructor<TypeWithDestructor> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_a8e67(obj: *mut rt::c_void) {
        TypeWithDestructor::dtor(obj as *mut TypeWithDestructor);
    }
}

impl FinalizerTraitImpl_Destructor<TypeWithVirtualDestructorBase> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_4e0f7(obj: *mut rt::c_void) {
        ((**(obj as *const *const TypeWithVirtualDestructorBase_vtable)).destroy)(
            obj as *mut TypeWithVirtualDestructorBase,
        );
    }
}

impl FinalizerTraitImpl_Destructor<ConsoleImpl> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_3a157(obj: *mut rt::c_void) {
        ((**(obj as *const *const ConsoleImpl_vtable)).destroy)(obj as *mut ConsoleImpl);
    }
}

impl FinalizerTraitImpl_Destructor<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_42478(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCedWithDynamicName_vtable)).destroy)(obj as *mut GCedWithDynamicName);
    }
}

impl FinalizerTraitImpl_Destructor<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_6c83e(obj: *mut rt::c_void) {
        ResetReferenceInDestructorObject::dtor(obj as *mut ResetReferenceInDestructorObject);
    }
}

impl FinalizerTraitImpl_Destructor<Wrappable> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_0cd4a(obj: *mut rt::c_void) { Wrappable::dtor(obj as *mut Wrappable); }
}

impl FinalizerTraitImpl_Destructor<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_0418e(obj: *mut rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::dtor(
            obj as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
        );
    }
}

impl FinalizerTraitImpl_Destructor<WrappedContext> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_72c39(obj: *mut rt::c_void) {
        ((**(obj as *const *const WrappedContext_vtable)).destroy)(obj as *mut WrappedContext);
    }
}

impl
    FinalizerTraitImpl_Destructor<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    >
{
    #[inline]
    pub unsafe fn internal_Call_void_ptr_6cad1(obj: *mut rt::c_void) {
        ((**(obj as *const *const CompactableGCed_vtable)).destroy)(
            obj as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        );
    }
}

impl FinalizerTraitImpl_Destructor<DummyWrappable> {
    #[inline]
    pub unsafe fn internal_Call_void_ptr_95664(obj: *mut rt::c_void) {
        ((**(obj as *const *const DummyWrappable_vtable)).destroy)(obj as *mut DummyWrappable);
    }
}

impl FinalizerTraitImpl<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_828e4(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<AllocatingFinalizer>::internal_Call_void_ptr_91c81(obj);
    }
}

impl FinalizerTraitImpl<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_25942(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<BaseWithVirtualDestructor>::internal_Call_void_ptr_53a97(obj);
    }
}

impl FinalizerTraitImpl<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_85745(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ChildOfBaseWithVirtualDestructor>::internal_Call_void_ptr_3eecc(obj);
    }
}

impl FinalizerTraitImpl<Cloner> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_ac82b(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Cloner>::internal_Call_void_ptr_c9bf5(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_07aed(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Cloner>::internal_Call_void_ptr_64bcf(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e638a(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Cloner>::internal_Call_void_ptr_c1ee7(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_78a32(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Cloner>::internal_Call_void_ptr_85e6c(obj);
    }
}

impl FinalizerTraitImpl<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_5de5e(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CompactableGCed>::internal_Call_void_ptr_1ae04(obj);
    }
}

impl FinalizerTraitImpl<CustomGCed1> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b46b3(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CustomGCed1>::internal_Call_void_ptr_0be5a(obj);
    }
}

impl FinalizerTraitImpl<CustomGCed2> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_a2575(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CustomGCed2>::internal_Call_void_ptr_10a07(obj);
    }
}

impl FinalizerTraitImpl<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2d403(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CustomGCedFinal1>::internal_Call_void_ptr_52a9c(obj);
    }
}

impl FinalizerTraitImpl<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b4ae7(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<CustomGCedFinal2>::internal_Call_void_ptr_ee0a0(obj);
    }
}

impl FinalizerTraitImpl<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_58414(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<DestructionCounter>::internal_Call_void_ptr_6bda3(obj);
    }
}

impl FinalizerTraitImpl<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_3c37e(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ExpectAtomicPause>::internal_Call_void_ptr_9bbc8(obj);
    }
}

impl FinalizerTraitImpl<Foo> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b23bf(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Foo>::internal_Call_void_ptr_2dde5(obj);
    }
}

impl FinalizerTraitImpl<GCInDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_a1b41(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCInDestructor>::internal_Call_void_ptr_15ce1(obj);
    }
}

impl FinalizerTraitImpl<GCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_ca396(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCed>::internal_Call_void_ptr_f8a70(obj);
    }
}

impl FinalizerTraitImpl<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_f5243(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedExpectSweepingOnOwningThread>::internal_Call_void_ptr_245e8(obj);
    }
}

impl FinalizerTraitImpl<GCedWithDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_352ec(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedWithDestructor>::internal_Call_void_ptr_61a98(obj);
    }
}

impl FinalizerTraitImpl<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_01de0(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedWithFinalizer>::internal_Call_void_ptr_8d565(obj);
    }
}

impl FinalizerTraitImpl<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_d6b0b(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedWithInConstructionCallbackWithMember>::internal_Call_void_ptr_97f72(obj);
    }
}

impl FinalizerTraitImpl<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_966f2(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedWithMembers>::internal_Call_void_ptr_06228(obj);
    }
}

impl FinalizerTraitImpl<Holder> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fbf67(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Holder>::internal_Call_void_ptr_223dc(obj);
    }
}

impl FinalizerTraitImpl<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_14b97(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<LargeObjectCheckingPayloadForZeroMemory>::internal_Call_void_ptr_905b3(obj);
    }
}

impl FinalizerTraitImpl<PointsBack> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_94144(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<PointsBack>::internal_Call_void_ptr_8d841(obj);
    }
}

impl FinalizerTraitImpl<SubClass> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b34fa(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<SubClass>::internal_Call_void_ptr_91c69(obj);
    }
}

impl FinalizerTraitImpl<SubData> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9a57d(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<SubData>::internal_Call_void_ptr_99f57(obj);
    }
}

impl FinalizerTraitImpl<SuperClass> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e51b6(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<SuperClass>::internal_Call_void_ptr_f10a2(obj);
    }
}

impl FinalizerTraitImpl<TypeWithCustomFinalizationMethod> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2fa80(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Custom::<TypeWithCustomFinalizationMethod>::internal_Call_void_ptr_97f44(obj);
    }
}

impl FinalizerTraitImpl<TypeWithCustomFinalizationMethodAtBase> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fb999(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Custom::<TypeWithCustomFinalizationMethodAtBase>::internal_Call_void_ptr_948f5(obj);
    }
}

impl FinalizerTraitImpl<TypeWithDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_50555(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<TypeWithDestructor>::internal_Call_void_ptr_a8e67(obj);
    }
}

impl FinalizerTraitImpl<TypeWithVirtualDestructorBase> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e8437(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<TypeWithVirtualDestructorBase>::internal_Call_void_ptr_4e0f7(obj);
    }
}

impl FinalizerTraitImpl<ConsoleImpl> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_b29e6(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ConsoleImpl>::internal_Call_void_ptr_3a157(obj);
    }
}

impl FinalizerTraitImpl<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_cec06(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<GCedWithDynamicName>::internal_Call_void_ptr_42478(obj);
    }
}

impl FinalizerTraitImpl<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_8fe43(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<ResetReferenceInDestructorObject>::internal_Call_void_ptr_6c83e(obj);
    }
}

impl FinalizerTraitImpl<Wrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_7cc53(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<Wrappable>::internal_Call_void_ptr_0cd4a(obj);
    }
}

impl FinalizerTraitImpl<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_7bbb3(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_Call_void_ptr_0418e(obj);
    }
}

impl FinalizerTraitImpl<WrappedContext> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_8b6a0(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<WrappedContext>::internal_Call_void_ptr_72c39(obj);
    }
}

impl FinalizerTraitImpl<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_4b9aa(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        >::internal_Call_void_ptr_6cad1(obj);
    }
}

impl FinalizerTraitImpl<DummyWrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_47f32(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Destructor::<DummyWrappable>::internal_Call_void_ptr_95664(obj);
    }
}

impl FinalizerTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_0c5cd(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<AllocatingFinalizer>::internal_Finalize_void_ptr_828e4(obj);
    }
}

impl FinalizerTrait<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_1f170(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<BaseWithVirtualDestructor>::internal_Finalize_void_ptr_25942(obj);
    }
}

impl FinalizerTrait<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_aca5c(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChildOfBaseWithVirtualDestructor>::internal_Finalize_void_ptr_85745(obj);
    }
}

impl FinalizerTrait<ClassWithName> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fb915(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<Cloner> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_dc997(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::internal_Finalize_void_ptr_ac82b(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_daaa2(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::internal_Finalize_void_ptr_07aed(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fd57d(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::internal_Finalize_void_ptr_e638a(obj);
    }

    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_0b7b8(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::internal_Finalize_void_ptr_78a32(obj);
    }
}

impl FinalizerTrait<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_5b866(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CompactableGCed>::internal_Finalize_void_ptr_5de5e(obj);
    }
}

impl FinalizerTrait<CustomGCed1> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_5c8ea(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCed1>::internal_Finalize_void_ptr_b46b3(obj);
    }
}

impl FinalizerTrait<CustomGCed2> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_bd145(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCed2>::internal_Finalize_void_ptr_a2575(obj);
    }
}

impl FinalizerTrait<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_cab23(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCedFinal1>::internal_Finalize_void_ptr_2d403(obj);
    }
}

impl FinalizerTrait<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_545e1(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCedFinal2>::internal_Finalize_void_ptr_b4ae7(obj);
    }
}

impl FinalizerTrait<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_8f0d8(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DestructionCounter>::internal_Finalize_void_ptr_58414(obj);
    }
}

impl FinalizerTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_32d22(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ExpectAtomicPause>::internal_Finalize_void_ptr_3c37e(obj);
    }
}

impl FinalizerTrait<Finalizable<131072>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_5696f(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Finalizable<131072>>::internal_Finalize_void_ptr_2ba99(obj);
    }
}

impl FinalizerTrait<Finalizable<32>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9ef26(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Finalizable<32>>::internal_Finalize_void_ptr_2ba99(obj);
    }
}

impl FinalizerTrait<Foo> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_c771e(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Foo>::internal_Finalize_void_ptr_b23bf(obj);
    }
}

impl FinalizerTrait<GCInDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_0132e(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCInDestructor>::internal_Finalize_void_ptr_a1b41(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_0a4b6(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_97e27(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_2221d(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_dd3be(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9a316(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_aead0(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9bb01(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_dad9b(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::internal_Finalize_void_ptr_2f61b(obj);
    }
}

impl FinalizerTrait<GCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_d68a1(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCed>::internal_Finalize_void_ptr_ca396(obj);
    }
}

impl FinalizerTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_c20ec(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedExpectSweepingOnOwningThread>::internal_Finalize_void_ptr_f5243(obj);
    }
}

impl FinalizerTrait<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_3bfbd(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_c83b1(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithDestructor>::internal_Finalize_void_ptr_352ec(obj);
    }
}

impl FinalizerTrait<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_f50f0(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithFinalizer>::internal_Finalize_void_ptr_01de0(obj);
    }
}

impl FinalizerTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_3083e(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithInConstructionCallbackWithMember>::internal_Finalize_void_ptr_d6b0b(obj);
    }
}

impl FinalizerTrait<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_bc4e3(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithMembers>::internal_Finalize_void_ptr_966f2(obj);
    }
}

impl FinalizerTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_dbd3f(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<Holder> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_4e1ce(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Holder>::internal_Finalize_void_ptr_fbf67(obj);
    }
}

impl FinalizerTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_98a94(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<LargeObjectCheckingPayloadForZeroMemory>::internal_Finalize_void_ptr_14b97(obj);
    }
}

impl FinalizerTrait<PointsBack> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_fbd57(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<PointsBack>::internal_Finalize_void_ptr_94144(obj);
    }
}

impl FinalizerTrait<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_cc94d(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SimpleGCed<131072>>::internal_Finalize_void_ptr_9551f(obj);
    }
}

impl FinalizerTrait<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_6e87c(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SimpleGCed<16>>::internal_Finalize_void_ptr_9551f(obj);
    }
}

impl FinalizerTrait<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_7a353(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SimpleGCed<64>>::internal_Finalize_void_ptr_9551f(obj);
    }
}

impl FinalizerTrait<SubClass> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_6711c(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SubClass>::internal_Finalize_void_ptr_b34fa(obj);
    }
}

impl FinalizerTrait<SubData> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_723a5(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SubData>::internal_Finalize_void_ptr_9a57d(obj);
    }
}

impl FinalizerTrait<SuperClass> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_23066(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<SuperClass>::internal_Finalize_void_ptr_e51b6(obj);
    }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethod> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_7c12b(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithCustomFinalizationMethod>::internal_Finalize_void_ptr_2fa80(obj);
    }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethodAtBase> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_4da9b(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithCustomFinalizationMethodAtBase>::internal_Finalize_void_ptr_fb999(obj);
    }
}

impl FinalizerTrait<TypeWithDestructor> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_c70bf(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithDestructor>::internal_Finalize_void_ptr_50555(obj);
    }
}

impl FinalizerTrait<TypeWithVirtualDestructorBase> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_9ac20(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithVirtualDestructorBase>::internal_Finalize_void_ptr_e8437(obj);
    }
}

impl FinalizerTrait<ConsoleImpl> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e3b3f(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ConsoleImpl>::internal_Finalize_void_ptr_b29e6(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_68f63(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_615c8(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_33997(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithDynamicName>::internal_Finalize_void_ptr_cec06(obj);
    }
}

impl FinalizerTrait<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_6c638(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ResetReferenceInDestructorObject>::internal_Finalize_void_ptr_8fe43(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_faab7(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_Finalize_void_ptr_7bbb3(obj);
    }
}

impl FinalizerTrait<Wrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_1ef73(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Wrappable>::internal_Finalize_void_ptr_7cc53(obj);
    }
}

impl FinalizerTrait<WrappedContext> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_05b40(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<WrappedContext>::internal_Finalize_void_ptr_8b6a0(obj);
    }
}

impl FinalizerTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_e1cf9(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_Finalize_void_ptr_4b9aa(obj);
    }
}

impl FinalizerTrait<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_1fb40(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<DummyWrappable> {
    #[inline]
    pub unsafe fn internal_Finalize_void_ptr_f9280(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DummyWrappable>::internal_Finalize_void_ptr_47f32(obj);
    }
}

/// The callback used to finalize an object of type T.
pub static FinalizerTrait_TypeWithCustomFinalizationMethod_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithCustomFinalizationMethod>::internal_Finalize_void_ptr_7c12b));

pub static FinalizerTrait_f0c4_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithCustomFinalizationMethodAtBase>::internal_Finalize_void_ptr_4da9b));

pub static FinalizerTrait_TypeWithDestructor_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithDestructor>::internal_Finalize_void_ptr_c70bf));

pub static FinalizerTrait_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> = rt::Const::new(None);

pub static FinalizerTrait_TypeWithVirtualDestructorBase_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithVirtualDestructorBase>::internal_Finalize_void_ptr_9ac20));
