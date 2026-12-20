// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::include::cppgc::internal::finalizer_trait::{FinalizerTrait, FinalizerTraitImpl, FinalizerTraitImplDestructor};
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeObjectCheckingPayloadForZeroMemory;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{LargeFinalizable, NormalFinalizable};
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
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor, GCed, Holder};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithCompositeWithVtable, GCedWithMultipleCompositeUninitializedVtable,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SubData, SuperClass};
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, unified_heap_unittest};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    GCedWithDynamicName, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::ResetReferenceInDestructorObject;
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

impl FinalizerTraitImplDestructor<Cloner> {
    #[inline]
    pub unsafe fn call_weak_persistent(obj: *mut rt::c_void) { Cloner::destroy_weak_persistent(obj as *mut Cloner); }

    #[inline]
    pub unsafe fn call_cross_thread_persistent(obj: *mut rt::c_void) {
        Cloner::destroy_cross_thread_persistent(obj as *mut Cloner);
    }

    #[inline]
    pub unsafe fn call_weak_cross_thread_persistent(obj: *mut rt::c_void) {
        Cloner::destroy_weak_cross_thread_persistent(obj as *mut Cloner);
    }
}

impl FinalizerTraitImpl<Cloner> {
    #[inline]
    pub unsafe fn finalize_weak_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<Cloner>::call_weak_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_cross_thread_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<Cloner>::call_cross_thread_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_weak_cross_thread_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImplDestructor::<Cloner>::call_weak_cross_thread_persistent(obj);
    }
}

impl FinalizerTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn finalize_allocating_finalizer(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<AllocatingFinalizer>::finalize(obj);
    }
}

impl FinalizerTrait<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn finalize_base_with_virtual_destructor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<BaseWithVirtualDestructor>::finalize(obj);
    }
}

impl FinalizerTrait<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn finalize_child_of_base_with_virtual_destructor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ChildOfBaseWithVirtualDestructor>::finalize(obj);
    }
}

impl FinalizerTrait<ClassWithName> {
    #[inline]
    pub unsafe fn finalize_class_with_name(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<Cloner> {
    #[inline]
    pub unsafe fn finalize_cloner_persistent(obj: *mut rt::c_void) { FinalizerTraitImpl::<Cloner>::finalize(obj); }

    #[inline]
    pub unsafe fn finalize_cloner_weak_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::finalize_weak_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_cloner_cross_thread_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::finalize_cross_thread_persistent(obj);
    }

    #[inline]
    pub unsafe fn finalize_cloner_weak_cross_thread_persistent(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<Cloner>::finalize_weak_cross_thread_persistent(obj);
    }
}

impl FinalizerTrait<CompactableGCed> {
    #[inline]
    pub unsafe fn finalize_compactable_g_ced(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CompactableGCed>::finalize(obj);
    }
}

impl FinalizerTrait<CustomGCed1> {
    #[inline]
    pub unsafe fn finalize_custom_g_ced1(obj: *mut rt::c_void) { FinalizerTraitImpl::<CustomGCed1>::finalize(obj); }
}

impl FinalizerTrait<CustomGCed2> {
    #[inline]
    pub unsafe fn finalize_custom_g_ced2(obj: *mut rt::c_void) { FinalizerTraitImpl::<CustomGCed2>::finalize(obj); }
}

impl FinalizerTrait<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn finalize_custom_g_ced_final1(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCedFinal1>::finalize(obj);
    }
}

impl FinalizerTrait<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn finalize_custom_g_ced_final2(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<CustomGCedFinal2>::finalize(obj);
    }
}

impl FinalizerTrait<DestructionCounter> {
    #[inline]
    pub unsafe fn finalize_destruction_counter(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DestructionCounter>::finalize(obj);
    }
}

impl FinalizerTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn finalize_expect_atomic_pause(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ExpectAtomicPause>::finalize(obj);
    }
}

impl FinalizerTrait<LargeFinalizable> {
    #[inline]
    pub unsafe fn finalize_large_finalizable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<LargeFinalizable>::finalize(obj);
    }
}

impl FinalizerTrait<NormalFinalizable> {
    #[inline]
    pub unsafe fn finalize_normal_finalizable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<NormalFinalizable>::finalize(obj);
    }
}

impl FinalizerTrait<Foo> {
    #[inline]
    pub unsafe fn finalize_foo(obj: *mut rt::c_void) { FinalizerTraitImpl::<Foo>::finalize(obj); }
}

impl FinalizerTrait<GCInDestructor> {
    #[inline]
    pub unsafe fn finalize_gc_in_destructor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCInDestructor>::finalize(obj);
    }
}

impl FinalizerTrait<GCed<128>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<128>>::finalize(obj); }
}

impl FinalizerTrait<GCed<131072>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<131072>>::finalize(obj); }
}

impl FinalizerTrait<GCed<1>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<1>>::finalize(obj); }
}

impl FinalizerTrait<GCed<240>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<240>>::finalize(obj); }
}

impl FinalizerTrait<GCed<256>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<256>>::finalize(obj); }
}

impl FinalizerTrait<GCed<32>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<32>>::finalize(obj); }
}

impl FinalizerTrait<GCed<64>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<64>>::finalize(obj); }
}

impl FinalizerTrait<GCed<8>> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<GCed<8>>::finalize(obj); }
}

impl FinalizerTrait<cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<cross_thread_persistent_unittest::GCed>::finalize(obj);
    }
}

impl FinalizerTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn finalize_g_ced_expect_sweeping_on_owning_thread(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedExpectSweepingOnOwningThread>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_composite_with_vtable(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_destructor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithDestructor>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_finalizer(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithFinalizer>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_in_construction_callback_with_member(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithInConstructionCallbackWithMember>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithMembers> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_members(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithMembers>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_multiple_composite_uninitialized_vtable(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<Holder> {
    #[inline]
    pub unsafe fn finalize_holder(obj: *mut rt::c_void) { FinalizerTraitImpl::<Holder>::finalize(obj); }
}

impl FinalizerTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn finalize_large_object_checking_payload_for_zero_memory(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<LargeObjectCheckingPayloadForZeroMemory>::finalize(obj);
    }
}

impl FinalizerTrait<PointsBack> {
    #[inline]
    pub unsafe fn finalize_points_back(obj: *mut rt::c_void) { FinalizerTraitImpl::<PointsBack>::finalize(obj); }
}

impl FinalizerTrait<Large> {
    #[inline]
    pub unsafe fn finalize_large(obj: *mut rt::c_void) { FinalizerTraitImpl::<Large>::finalize(obj); }
}

impl FinalizerTrait<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn finalize_simple_g_ced(obj: *mut rt::c_void) { FinalizerTraitImpl::<SimpleGCed<16>>::finalize(obj); }
}

impl FinalizerTrait<Small> {
    #[inline]
    pub unsafe fn finalize_small(obj: *mut rt::c_void) { FinalizerTraitImpl::<Small>::finalize(obj); }
}

impl FinalizerTrait<SubClass> {
    #[inline]
    pub unsafe fn finalize_sub_class(obj: *mut rt::c_void) { FinalizerTraitImpl::<SubClass>::finalize(obj); }
}

impl FinalizerTrait<SubData> {
    #[inline]
    pub unsafe fn finalize_sub_data(obj: *mut rt::c_void) { FinalizerTraitImpl::<SubData>::finalize(obj); }
}

impl FinalizerTrait<SuperClass> {
    #[inline]
    pub unsafe fn finalize_super_class(obj: *mut rt::c_void) { FinalizerTraitImpl::<SuperClass>::finalize(obj); }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethod> {
    #[inline]
    pub unsafe fn finalize_type_with_custom_finalization_method(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithCustomFinalizationMethod>::finalize_2(obj);
    }
}

impl FinalizerTrait<TypeWithCustomFinalizationMethodAtBase> {
    #[inline]
    pub unsafe fn finalize_type_with_custom_finalization_method_at_base(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithCustomFinalizationMethodAtBase>::finalize_2(obj);
    }
}

impl FinalizerTrait<TypeWithDestructor> {
    #[inline]
    pub unsafe fn finalize_type_with_destructor(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithDestructor>::finalize(obj);
    }
}

impl FinalizerTrait<TypeWithVirtualDestructorBase> {
    #[inline]
    pub unsafe fn finalize_type_with_virtual_destructor_base(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<TypeWithVirtualDestructorBase>::finalize(obj);
    }
}

impl FinalizerTrait<ConsoleImpl> {
    #[inline]
    pub unsafe fn finalize_console_impl(obj: *mut rt::c_void) { FinalizerTraitImpl::<ConsoleImpl>::finalize(obj); }
}

impl FinalizerTrait<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn finalize_g_ced(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_dynamic_name(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<GCedWithDynamicName>::finalize(obj);
    }
}

impl FinalizerTrait<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn finalize_reset_reference_in_destructor_object(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<ResetReferenceInDestructorObject>::finalize(obj);
    }
}

impl FinalizerTrait<Wrappable> {
    #[inline]
    pub unsafe fn finalize_wrappable(obj: *mut rt::c_void) { FinalizerTraitImpl::<Wrappable>::finalize(obj); }
}

impl FinalizerTrait<unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn finalize_wrappable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<unified_heap_unittest::Wrappable>::finalize(obj);
    }
}

impl FinalizerTrait<WrappedContext> {
    #[inline]
    pub unsafe fn finalize_wrapped_context(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<WrappedContext>::finalize(obj);
    }
}

impl FinalizerTrait<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn finalize_compactable_g_ced(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<unified_heap_snapshot_unittest::CompactableGCed>::finalize(obj);
    }
}

impl FinalizerTrait<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn finalize_g_ced_with_weak_member(obj: *mut rt::c_void) {}
}

impl FinalizerTrait<DummyWrappable> {
    #[inline]
    pub unsafe fn finalize_dummy_wrappable(obj: *mut rt::c_void) {
        FinalizerTraitImpl::<DummyWrappable>::finalize(obj);
    }
}

/// The callback used to finalize an object of type T.
pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD: rt::Const<
    Option<unsafe fn(*mut rt::c_void)>,
> = rt::Const::new(Some(
    FinalizerTrait::<TypeWithCustomFinalizationMethod>::finalize_type_with_custom_finalization_method,
));

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_CUSTOM_FINALIZATION_METHOD_AT_BASE: rt::Const<
    Option<unsafe fn(*mut rt::c_void)>,
> = rt::Const::new(Some(
    FinalizerTrait::<TypeWithCustomFinalizationMethodAtBase>::finalize_type_with_custom_finalization_method_at_base,
));

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_DESTRUCTOR: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithDestructor>::finalize_type_with_destructor));

pub static FINALIZER_TRAIT_CALLBACK: rt::Const<Option<unsafe fn(*mut rt::c_void)>> = rt::Const::new(None);

pub static FINALIZER_TRAIT_CALLBACK_TYPE_WITH_VIRTUAL_DESTRUCTOR_BASE: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait::<TypeWithVirtualDestructorBase>::finalize_type_with_virtual_destructor_base));
