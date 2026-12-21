// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImplCustom, FinalizerTraitImplDestructor,
};
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::sweeper_unittest;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeObjectCheckingPayloadForZeroMemory;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{LargeFinalizable, NormalFinalizable};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
};
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase, TypeWithDestructor,
    TypeWithVirtualDestructorBase,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{BaseWithVirtualDestructor, ChildOfBaseWithVirtualDestructor};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallbackWithMember,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{Large, SimpleGCed, Small};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::ClassWithName;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DestructionCounter;
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor, Holder};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithCompositeWithVtable, GCedWithMultipleCompositeUninitializedVtable,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SubData, SuperClass};
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    GCedWithDynamicName, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{ResetReferenceInDestructorObject, Wrappable};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;
use rt::{Place as _, Ptr, Text as _};

impl FinalizerTraitImplCustom<TypeWithCustomFinalizationMethod> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) {
        obj.cast::<TypeWithCustomFinalizationMethod>().finalize_garbage_collected_object();
    }
}

impl FinalizerTraitImplCustom<TypeWithCustomFinalizationMethodAtBase> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) {
        obj.cast::<TypeWithCustomFinalizationMethodAtBase>().finalize_garbage_collected_object();
    }
}

impl FinalizerTraitImplDestructor<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<AllocatingFinalizer>().destroy(); }
}

impl FinalizerTraitImplDestructor<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<BaseWithVirtualDestructor>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ChildOfBaseWithVirtualDestructor>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<Cloner> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<Cloner>().destroy_persistent(); }

    #[inline]
    pub unsafe fn call_weak_persistent(obj: Ptr<rt::c_void>) { obj.cast::<Cloner>().destroy_weak_persistent(); }

    #[inline]
    pub unsafe fn call_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        obj.cast::<Cloner>().destroy_cross_thread_persistent();
    }

    #[inline]
    pub unsafe fn call_weak_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        obj.cast::<Cloner>().destroy_weak_cross_thread_persistent();
    }
}

impl FinalizerTraitImplDestructor<CompactableGCed> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CompactableGCed>().destroy(); }
}

impl FinalizerTraitImplDestructor<CustomGCed1> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CustomGCed1>().destroy(); }
}

impl FinalizerTraitImplDestructor<CustomGCed2> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CustomGCed2>().destroy(); }
}

impl FinalizerTraitImplDestructor<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CustomGCedFinal1>().destroy(); }
}

impl FinalizerTraitImplDestructor<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<CustomGCedFinal2>().destroy(); }
}

impl FinalizerTraitImplDestructor<DestructionCounter> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<DestructionCounter>().destroy(); }
}

impl FinalizerTraitImplDestructor<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ExpectAtomicPause>().destroy(); }
}

impl FinalizerTraitImplDestructor<Foo> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<Foo>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCInDestructor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCInDestructor>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCed> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCed>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedExpectSweepingOnOwningThread>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCedWithDestructor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedWithDestructor>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedWithFinalizer>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedWithInConstructionCallbackWithMember>().destroy(); }
}

impl FinalizerTraitImplDestructor<GCedWithMembers> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedWithMembers>().destroy(); }
}

impl FinalizerTraitImplDestructor<Holder> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<Holder>().destroy(); }
}

impl FinalizerTraitImplDestructor<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<LargeObjectCheckingPayloadForZeroMemory>().destroy(); }
}

impl FinalizerTraitImplDestructor<PointsBack> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<PointsBack>().destroy(); }
}

impl FinalizerTraitImplDestructor<SubClass> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<SubClass>().destroy(); }
}

impl FinalizerTraitImplDestructor<SubData> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<SubData>().destroy(); }
}

impl FinalizerTraitImplDestructor<SuperClass> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<SuperClass>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<TypeWithDestructor> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<TypeWithDestructor>().destroy(); }
}

impl FinalizerTraitImplDestructor<TypeWithVirtualDestructorBase> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<TypeWithVirtualDestructorBase>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<ConsoleImpl> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ConsoleImpl>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<GCedWithDynamicName>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<ResetReferenceInDestructorObject>().destroy(); }
}

impl FinalizerTraitImplDestructor<Wrappable> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<Wrappable>().destroy(); }
}

impl FinalizerTraitImplDestructor<young_unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<young_unified_heap_unittest::Wrappable>().destroy(); }
}

impl FinalizerTraitImplDestructor<WrappedContext> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<WrappedContext>().dyn_destroy(); }
}

impl FinalizerTraitImplDestructor<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) {
        obj.cast::<unified_heap_snapshot_unittest::CompactableGCed>().dyn_destroy();
    }
}

impl FinalizerTraitImplDestructor<DummyWrappable> {
    #[inline]
    pub unsafe fn call(obj: Ptr<rt::c_void>) { obj.cast::<DummyWrappable>().dyn_destroy(); }
}

impl FinalizerTraitImpl<Cloner> {
    #[inline]
    pub unsafe fn finalize_weak_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImplDestructor::<Cloner>::call_weak_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImplDestructor::<Cloner>::call_cross_thread_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_weak_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImplDestructor::<Cloner>::call_weak_cross_thread_persistent(obj);
    }
}

impl FinalizerTrait<AllocatingFinalizer> {
    pub unsafe fn finalize_plain_allocating_finalizer(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<BaseWithVirtualDestructor> {
    pub unsafe fn finalize_plain_base_with_virtual_destructor(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<ChildOfBaseWithVirtualDestructor> {
    pub unsafe fn finalize_plain_child_of_base_with_virtual_destructor(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}

impl FinalizerTrait<ClassWithName> {
    pub unsafe fn finalize_plain_class_with_name(p0: *mut rt::c_void) { Self::finalize_2(Ptr::new(p0)) }
}

impl FinalizerTrait<Cloner> {
    pub unsafe fn finalize_plain_cloner_persistent(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn finalize_weak_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImpl::<Cloner>::finalize_weak_persistent(obj);
    }

    pub unsafe fn finalize_plain_cloner_weak_persistent(p0: *mut rt::c_void) {
        Self::finalize_weak_persistent(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn finalize_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImpl::<Cloner>::finalize_cross_thread_persistent(obj);
    }

    pub unsafe fn finalize_plain_cloner_cross_thread_persistent(p0: *mut rt::c_void) {
        Self::finalize_cross_thread_persistent(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn finalize_weak_cross_thread_persistent(obj: Ptr<rt::c_void>) {
        FinalizerTraitImpl::<Cloner>::finalize_weak_cross_thread_persistent(obj);
    }

    pub unsafe fn finalize_plain_cloner_weak_cross_thread_persistent(p0: *mut rt::c_void) {
        Self::finalize_weak_cross_thread_persistent(Ptr::new(p0))
    }
}

impl FinalizerTrait<CompactableGCed> {
    pub unsafe fn finalize_plain_compactable_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<CustomGCed1> {
    pub unsafe fn finalize_plain_custom_g_ced1(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<CustomGCed2> {
    pub unsafe fn finalize_plain_custom_g_ced2(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<CustomGCedFinal1> {
    pub unsafe fn finalize_plain_custom_g_ced_final1(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<CustomGCedFinal2> {
    pub unsafe fn finalize_plain_custom_g_ced_final2(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<DestructionCounter> {
    pub unsafe fn finalize_plain_destruction_counter(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<ExpectAtomicPause> {
    pub unsafe fn finalize_plain_expect_atomic_pause(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<LargeFinalizable> {
    pub unsafe fn finalize_plain_large_finalizable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<NormalFinalizable> {
    pub unsafe fn finalize_plain_normal_finalizable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<Foo> {
    pub unsafe fn finalize_plain_foo(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCInDestructor> {
    pub unsafe fn finalize_plain_gc_in_destructor(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<128>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<131072>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<1>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<240>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<256>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<32>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<64>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<sweeper_unittest::GCed<8>> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCed> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedExpectSweepingOnOwningThread> {
    pub unsafe fn finalize_plain_g_ced_expect_sweeping_on_owning_thread(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}

impl FinalizerTrait<GCedWithCompositeWithVtable> {
    pub unsafe fn finalize_plain_g_ced_with_composite_with_vtable(p0: *mut rt::c_void) {
        Self::finalize_2(Ptr::new(p0))
    }
}

impl FinalizerTrait<GCedWithDestructor> {
    pub unsafe fn finalize_plain_g_ced_with_destructor(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedWithFinalizer> {
    pub unsafe fn finalize_plain_g_ced_with_finalizer(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedWithInConstructionCallbackWithMember> {
    pub unsafe fn finalize_plain_g_ced_with_in_construction_callback_with_member(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}

impl FinalizerTrait<GCedWithMembers> {
    pub unsafe fn finalize_plain_g_ced_with_members(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedWithMultipleCompositeUninitializedVtable> {
    pub unsafe fn finalize_plain_g_ced_with_multiple_composite_uninitialized_vtable(p0: *mut rt::c_void) {
        Self::finalize_2(Ptr::new(p0))
    }
}

impl FinalizerTrait<Holder> {
    pub unsafe fn finalize_plain_holder(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<LargeObjectCheckingPayloadForZeroMemory> {
    pub unsafe fn finalize_plain_large_object_checking_payload_for_zero_memory(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}

impl FinalizerTrait<PointsBack> {
    pub unsafe fn finalize_plain_points_back(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<Large> {
    pub unsafe fn finalize_plain_large(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<SimpleGCed<16>> {
    pub unsafe fn finalize_plain_simple_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<Small> {
    pub unsafe fn finalize_plain_small(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<SubClass> {
    pub unsafe fn finalize_plain_sub_class(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<SubData> {
    pub unsafe fn finalize_plain_sub_data(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<SuperClass> {
    pub unsafe fn finalize_plain_super_class(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethod> {
    pub unsafe fn finalize_plain_type_with_custom_finalization_method(p0: *mut rt::c_void) {
        Self::finalize_3(Ptr::new(p0))
    }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethodAtBase> {
    pub unsafe fn finalize_plain_type_with_custom_finalization_method_at_base(p0: *mut rt::c_void) {
        Self::finalize_3(Ptr::new(p0))
    }
}

impl FinalizerTrait<TypeWithDestructor> {
    pub unsafe fn finalize_plain_type_with_destructor(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<TypeWithVirtualDestructorBase> {
    pub unsafe fn finalize_plain_type_with_virtual_destructor_base(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<ConsoleImpl> {
    pub unsafe fn finalize_plain_console_impl(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<unified_heap_snapshot_unittest::GCed> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize_2(Ptr::new(p0)) }
}

impl FinalizerTrait<unified_heap_unittest::GCed> {
    pub unsafe fn finalize_plain_g_ced(p0: *mut rt::c_void) { Self::finalize_2(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedWithDynamicName> {
    pub unsafe fn finalize_plain_g_ced_with_dynamic_name(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<ResetReferenceInDestructorObject> {
    pub unsafe fn finalize_plain_reset_reference_in_destructor_object(p0: *mut rt::c_void) {
        Self::finalize(Ptr::new(p0))
    }
}

impl FinalizerTrait<Wrappable> {
    pub unsafe fn finalize_plain_wrappable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<young_unified_heap_unittest::Wrappable> {
    pub unsafe fn finalize_plain_wrappable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<WrappedContext> {
    pub unsafe fn finalize_plain_wrapped_context(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<unified_heap_snapshot_unittest::CompactableGCed> {
    pub unsafe fn finalize_plain_compactable_g_ced(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

impl FinalizerTrait<GCedWithWeakMember> {
    pub unsafe fn finalize_plain_g_ced_with_weak_member(p0: *mut rt::c_void) { Self::finalize_2(Ptr::new(p0)) }
}

impl FinalizerTrait<DummyWrappable> {
    pub unsafe fn finalize_plain_dummy_wrappable(p0: *mut rt::c_void) { Self::finalize(Ptr::new(p0)) }
}

/// The callback used to finalize an object of type T.
pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD: rt::Const<
    Option<unsafe fn(*mut rt::c_void)>,
> = rt::Const::new(Some(
    FinalizerTrait::<TypeWithCustomFinalizationMethod>::finalize_plain_type_with_custom_finalization_method,
));

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE: rt::Const<Option<unsafe fn(*mut rt::c_void)>> = rt::Const::new(Some(FinalizerTrait::<TypeWithCustomFinalizationMethodAtBase>::finalize_plain_type_with_custom_finalization_method_at_base));

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithDestructor>::finalize_plain_type_with_destructor));

pub static FINALIZER_TRAIT_CALLBACK: rt::Const<Option<unsafe fn(*mut rt::c_void)>> = rt::Const::new(None);

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(
        FinalizerTrait::<TypeWithVirtualDestructorBase>::finalize_plain_type_with_virtual_destructor_base,
    ));
