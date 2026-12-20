// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait, NameTrait1, NameTrait10, NameTrait3,
    NameTraitLarge, NameTraitSmall,
};
use crate::include::cppgc::name_provider::{HIDDEN_NAME, NameProvider};
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest, custom_spaces_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_registry_unittest, heap_statistics_collector_unittest,
    liveness_broker_unittest, marker_unittest, marking_verifier_unittest, marking_visitor_unittest, member_unittest,
    minor_gc_unittest, object_size_trait_unittest, persistent_family_unittest, prefinalizer_unittest, sweeper_unittest,
    testing_unittest, visitor_unittest, write_barrier_unittest,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor, CustomPadding, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeNormalObject, LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed,
    MovableSampledHolder, SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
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
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixin, GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCed, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{GCedWithCallbackAndChild, Holder};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, InConstructionWithYoungRef, NestedInConstructionWithYoungRef, SimpleGCedVtable,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, DestructionCounter, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithCustomWeakCallback,
    GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
    MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{Child, GCedWithInlinedArray, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, CompactableHolder, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
    ExternalData, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef,
    GCedWithTracedReference, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

pub unsafe fn get_typename_large_normal_object() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_LARGE_NORMAL_OBJECT.p()).name as *const i8
}

pub unsafe fn get_typename_movable_sampled_holder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_MOVABLE_SAMPLED_HOLDER.p()).name as *const i8
}

pub unsafe fn get_typename_check_g_ced_with_mixin_in_construction_before_initializer_list() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST.p()).name
        as *const i8
}

pub unsafe fn get_typename_check_object_in_construction_before_initializer_list() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CHECK_OBJECT_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST.p()).name as *const i8
}

pub unsafe fn get_typename_cloner() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CLONER_4.p()).name as *const i8
}

pub unsafe fn get_typename_concurrently_traceable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CONCURRENTLY_TRACEABLE_G_CED_HOLDER.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_g_ced_holder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_G_CED_HOLDER.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_callback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_G_CED_HOLDER.p()).name as *const i8
}

pub unsafe fn get_typename_mixin() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_MIXIN.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_composite_with_vtable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_COMPOSITE_WITH_VTABLE.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_in_construction_callback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_IN_CONSTRUCTION_CALLBACK.p()).name as *const i8
}

pub unsafe fn get_typename_large() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_LARGE_G_CED_WITH_INLINED_ARRAY.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_mixin_with_post_construction_callback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_multiple_member() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_MEMBER.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_multiple_member_2() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_MEMBER_2.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_callback_and_child() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_AND_CHILD_HOLDER.p()).name as *const i8
}

pub unsafe fn get_typename_nested_in_construction_with_young_ref() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_NESTED_IN_CONSTRUCTION_WITH_YOUNG_REF.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_inherited() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_INHERITED.p()).name as *const i8
}

pub unsafe fn get_typename_console_impl() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CONSOLE_IMPL.p()).name as *const i8
}

pub unsafe fn get_typename_g_ced() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_G_CED_9.p()).name as *const i8
}

pub unsafe fn get_typename_wrapped_with_conservative_gc_in_ctor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR.p()).name as *const i8
}

pub unsafe fn get_typename_ephemeron_container() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_EPHEMERON_CONTAINER.p()).name as *const i8
}

pub unsafe fn get_typename_ephemeron_container_backing() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_EPHEMERON_CONTAINER_BACKING.p()).name as *const i8
}

pub unsafe fn get_typename_ephemeron_key() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_EPHEMERON_KEY.p()).name as *const i8
}

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER_EPHEMERON_CONTAINER_BACKING: rt::Const<NameBuffer<39, 40>> =
    rt::Const::new(NameBuffer::<39, 40> { name: rt::chars(b"v8::internal::EphemeronContainerBacking") });

pub static GET_TYPENAME_BUFFER_G_CED_2: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static GET_TYPENAME_BUFFER_G_CED_3: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<8>") });

pub static GET_TYPENAME_BUFFER_SUB_DATA: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubData") });

pub static GET_TYPENAME_BUFFER_LARGE_NORMAL_OBJECT: rt::Const<NameBuffer<17, 18>> =
    rt::Const::new(NameBuffer::<17, 18> { name: rt::chars(b"LargeNormalObject") });

pub static GET_TYPENAME_BUFFER_BASE_WITH_VIRTUAL_DESTRUCTOR: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::BaseWithVirtualDestructor"),
    });

pub static GET_TYPENAME_BUFFER_CLONER: rt::Const<NameBuffer<65, 66>> = rt::Const::new(NameBuffer::<65, 66> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::Persistent>"),
});

pub static GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_WITH_MIXINS: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderWithMixins"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleComposite"),
    });

pub static GET_TYPENAME_BUFFER_MIXIN_INSTANCE_WITHOUT_TRACE: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::MixinInstanceWithoutTrace"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"),
    });

pub static GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_2: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<1>"),
    });

pub static GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_3: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<3>"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_MIXIN_APPLICATION: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedMixinApplication"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_INLINED_ARRAY: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray"),
    });

pub static GET_TYPENAME_BUFFER_MUTATING_PREFINALIZER: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::MutatingPrefinalizer"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_TRACED_REFERENCE: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithTracedReference"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CUSTOM_WEAK_CALLBACK: rt::Const<NameBuffer<66, 67>> =
    rt::Const::new(NameBuffer::<66, 67> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCustomWeakCallback"),
    });

pub static GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL1: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal1"),
    });

pub static GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL2: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal2"),
    });

pub static GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySized"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallback"),
    });

pub static GET_TYPENAME_BUFFER_NON_TRACEABLE_G_CED: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonTraceableGCed"),
    });

pub static GET_TYPENAME_BUFFER_WEAK_TABLE_BACKING: rt::Const<NameBuffer<56, 57>> =
    rt::Const::new(NameBuffer::<56, 57> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableBacking"),
    });

pub static GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER: rt::Const<NameBuffer<31, 32>> =
    rt::Const::new(NameBuffer::<31, 32> { name: rt::chars(b"v8::internal::CompactableHolder") });

pub static GET_TYPENAME_BUFFER_CONCURRENTLY_TRACEABLE_G_CED_HOLDER: rt::Const<NameBuffer<113, 114>> = rt::Const::new(NameBuffer::<113, 114> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable>") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CONST_WEAK_MEMBER: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithConstWeakMember"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_OBJECT_GC_DURING_CTOR: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectGCDuringCtor"),
    });

pub static GET_TYPENAME_BUFFER_OBJECT_WITH_EPHEMERON_PAIR: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ObjectWithEphemeronPair"),
    });

pub static GET_TYPENAME_BUFFER_MOVABLE_SAMPLED_G_CED: rt::Const<NameBuffer<25, 26>> =
    rt::Const::new(NameBuffer::<25, 26> { name: rt::chars(b"cppgc::MovableSampledGCed") });

pub static GET_TYPENAME_BUFFER_DEFAULT_COMPACTABLE_G_CED: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DefaultCompactableGCed"),
    });

pub static GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED_OBJECT: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySizedObject"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_DOUBLE_WORD_ALIGNED: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeDoubleWordAligned"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_NON_FINALIZABLE: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<131072>"),
    });

pub static GET_TYPENAME_BUFFER_PARENT_WITH_MIXIN_POINTER: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ParentWithMixinPointer"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK: rt::Const<NameBuffer<81, 82>> =
    rt::Const::new(NameBuffer::<81, 82> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithPostConstructionCallback"),
    });

pub static GET_TYPENAME_BUFFER_LINKED_NODE: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LinkedNode") });

pub static GET_TYPENAME_BUFFER_POINTS_BACK: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::PointsBack") });

pub static GET_TYPENAME_BUFFER_SUPER_CLASS: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SuperClass") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_JS_REF: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef") });

pub static GET_TYPENAME_BUFFER_CLONER_3: rt::Const<NameBuffer<84, 85>> = rt::Const::new(NameBuffer::<84, 85> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::CrossThreadPersistent>"),
});

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE: rt::Const<NameBuffer<84, 85>> =
    rt::Const::new(NameBuffer::<84, 85> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleCompositeUninitializedVtable"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER: rt::Const<NameBuffer<80, 81>> =
    rt::Const::new(NameBuffer::<80, 81> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallbackWithMember"),
    });

pub static GET_TYPENAME_BUFFER_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE: rt::Const<NameBuffer<80, 81>> =
    rt::Const::new(NameBuffer::<80, 81> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::InConstructionObjectReferringToGlobalHandle"),
    });

pub static GET_TYPENAME_BUFFER_CALLBACK_IN_CTOR: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CallbackInCtor") });

pub static GET_TYPENAME_BUFFER_GC_IN_DESTRUCTOR: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCInDestructor") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MIXINS: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixins") });

pub static GET_TYPENAME_BUFFER_OTHER_BASIC_TYPE: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherBasicType") });

pub static GET_TYPENAME_BUFFER_SIMPLE_G_CED: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<16>") });

pub static GET_TYPENAME_BUFFER_SMALL_SIMPLE_G_CED: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<64>") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_G_CED_HOLDER: rt::Const<NameBuffer<108, 109>> = rt::Const::new(NameBuffer::<108, 109> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCedWithCallback>") });

pub static GET_TYPENAME_BUFFER_CHECK_OBJECT_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST: rt::Const<NameBuffer<86, 87>> =
    rt::Const::new(NameBuffer::<86, 87> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckObjectInConstructionBeforeInitializerList"),
    });

pub static GET_TYPENAME_BUFFER_EPHEMERON_CONTAINER: rt::Const<NameBuffer<32, 33>> =
    rt::Const::new(NameBuffer::<32, 33> { name: rt::chars(b"v8::internal::EphemeronContainer") });

pub static GET_TYPENAME_BUFFER_G_CED_G_CED_HOLDER: rt::Const<NameBuffer<96, 97>> =
    rt::Const::new(NameBuffer::<96, 97> {
        name: rt::chars(
            b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCed>",
        ),
    });

pub static GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF_2: rt::Const<NameBuffer<122, 123>> = rt::Const::new(NameBuffer::<122, 123> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMajor>") });

pub static GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF: rt::Const<NameBuffer<122, 123>> = rt::Const::new(NameBuffer::<122, 123> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static GET_TYPENAME_BUFFER_G_CED: rt::Const<NameBuffer<44, 45>> =
    rt::Const::new(NameBuffer::<44, 45> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static GET_TYPENAME_BUFFER_SAMPLED_OBJECT: rt::Const<NameBuffer<53, 54>> =
    rt::Const::new(NameBuffer::<53, 54> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SampledObject") });

pub static GET_TYPENAME_BUFFER_TRACEABLE_G_CED: rt::Const<NameBuffer<53, 54>> =
    rt::Const::new(NameBuffer::<53, 54> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceableGCed") });

pub static GET_TYPENAME_BUFFER_DESTRUCTION_COUNTER: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DestructionCounter"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_DESTRUCTOR: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithDestructor"),
    });

pub static GET_TYPENAME_BUFFER_HEAP_ALLOCATED_ARRAY: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::HeapAllocatedArray"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_SAMPLED_OBJECT: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeSampledObject"),
    });

pub static GET_TYPENAME_BUFFER_NORMAL_NON_FINALIZABLE: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<32>"),
    });

pub static GET_TYPENAME_BUFFER_NOT_COMPACTABLE_G_CED: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotCompactableGCed"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_SIMPLE_G_CED: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<131072>"),
    });

pub static GET_TYPENAME_BUFFER_EXTERNAL_DATA_WITH_JS_REF: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalDataWithJSRef"),
    });

pub static GET_TYPENAME_BUFFER_RESETTING_PRE_FINALIZER: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ResettingPreFinalizer"),
    });

pub static GET_TYPENAME_BUFFER_CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST: rt::Const<
    NameBuffer<93, 94>,
> = rt::Const::new(NameBuffer::<93, 94> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckGCedWithMixinInConstructionBeforeInitializerList"),
});

pub static GET_TYPENAME_BUFFER_NESTED_IN_CONSTRUCTION_WITH_YOUNG_REF: rt::Const<NameBuffer<128, 129>> = rt::Const::new(NameBuffer::<128, 129> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NestedInConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static GET_TYPENAME_BUFFER_COMPACTABLE_G_CED: rt::Const<NameBuffer<55, 56>> =
    rt::Const::new(NameBuffer::<55, 56> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableGCed"),
    });

pub static GET_TYPENAME_BUFFER_EPHEMERON_HOLDER: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolder"),
});

pub static GET_TYPENAME_BUFFER_NORMAL_FINALIZABLE: rt::Const<NameBuffer<55, 56>> =
    rt::Const::new(NameBuffer::<55, 56> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<32>"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MEMBERS: rt::Const<NameBuffer<55, 56>> =
    rt::Const::new(NameBuffer::<55, 56> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMembers"),
    });

pub static GET_TYPENAME_BUFFER_KEY_WITH_CALLBACK: rt::Const<NameBuffer<55, 56>> =
    rt::Const::new(NameBuffer::<55, 56> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::KeyWithCallback"),
    });

pub static GET_TYPENAME_BUFFER_WEAK_TABLE_HOLDER: rt::Const<NameBuffer<55, 56>> =
    rt::Const::new(NameBuffer::<55, 56> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableHolder"),
    });

pub static GET_TYPENAME_BUFFER_MOVABLE_SAMPLED_HOLDER: rt::Const<NameBuffer<27, 28>> =
    rt::Const::new(NameBuffer::<27, 28> { name: rt::chars(b"cppgc::MovableSampledHolder") });

pub static GET_TYPENAME_BUFFER_EPHEMERON_KEY: rt::Const<NameBuffer<26, 27>> =
    rt::Const::new(NameBuffer::<26, 27> { name: rt::chars(b"v8::internal::EphemeronKey") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_MEMBER: rt::Const<NameBuffer<136, 137>> = rt::Const::new(NameBuffer::<136, 137> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::Member, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK: rt::Const<NameBuffer<79, 80>> =
    rt::Const::new(NameBuffer::<79, 80> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithInConstructionCallback"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY: rt::Const<NameBuffer<79, 80>> =
    rt::Const::new(NameBuffer::<79, 80> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectCheckingPayloadForZeroMemory"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_11: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<131072>") });

pub static GET_TYPENAME_BUFFER_SIMPLE_OBJECT: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleObject") });

pub static GET_TYPENAME_BUFFER_TRACE_COUNTER: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceCounter") });

pub static GET_TYPENAME_BUFFER_BASE_WITHOUT_NAME: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_HEAP_REF: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithHeapRef") });

pub static GET_TYPENAME_BUFFER_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT: rt::Const<NameBuffer<73, 74>> =
    rt::Const::new(NameBuffer::<73, 74> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedWithDoubleWordAlignment"),
    });

pub static GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK: rt::Const<NameBuffer<73, 74>> =
    rt::Const::new(NameBuffer::<73, 74> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderForKeyWithCallback"),
    });

pub static GET_TYPENAME_BUFFER_FOO: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Foo") });

pub static GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER: rt::Const<NameBuffer<116, 117>> = rt::Const::new(NameBuffer::<116, 117> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable>") });

pub static GET_TYPENAME_BUFFER_SMALL_G_CED_WITH_INLINED_ARRAY: rt::Const<NameBuffer<116, 117>> = rt::Const::new(NameBuffer::<116, 117> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<64>>") });

pub static GET_TYPENAME_BUFFER_LARGE_G_CED_WITH_INLINED_ARRAY: rt::Const<NameBuffer<120, 121>> = rt::Const::new(NameBuffer::<120, 121> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<131072>>") });

pub static GET_TYPENAME_BUFFER_BASIC_TYPE: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::BasicType") });

pub static GET_TYPENAME_BUFFER_G_CED_6: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<128>") });

pub static GET_TYPENAME_BUFFER_G_CED_7: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<240>") });

pub static GET_TYPENAME_BUFFER_G_CED_8: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<256>") });

pub static GET_TYPENAME_BUFFER_EXTERNAL_DATA: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalData") });

pub static GET_TYPENAME_BUFFER_CONSOLE_IMPL: rt::Const<NameBuffer<15, 16>> =
    rt::Const::new(NameBuffer::<15, 16> { name: rt::chars(b"v8::ConsoleImpl") });

pub static GET_TYPENAME_BUFFER_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ChildOfBaseWithVirtualDestructor"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedExpectSweepingOnOwningThread"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_POST_CONSTRUCTION_CALLBACK: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithPostConstructionCallback"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_AND_CHILD_HOLDER: rt::Const<NameBuffer<112, 113>> = rt::Const::new(NameBuffer::<112, 113> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder<cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild>") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_COMPOSITE_WITH_VTABLE: rt::Const<NameBuffer<67, 68>> =
    rt::Const::new(NameBuffer::<67, 68> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCompositeWithVtable"),
    });

pub static GET_TYPENAME_BUFFER_CHILD: rt::Const<NameBuffer<45, 46>> =
    rt::Const::new(NameBuffer::<45, 46> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Child") });

pub static GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_4: rt::Const<NameBuffer<61, 62>> =
    rt::Const::new(NameBuffer::<61, 62> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<10>"),
    });

pub static GET_TYPENAME_BUFFER_CONCURRENTLY_TRACEABLE: rt::Const<NameBuffer<61, 62>> =
    rt::Const::new(NameBuffer::<61, 62> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_4: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<32>") });

pub static GET_TYPENAME_BUFFER_G_CED_5: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<64>") });

pub static GET_TYPENAME_BUFFER_SUB_CLASS: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubClass") });

pub static GET_TYPENAME_BUFFER_WRAPPED_DATA: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedData") });

pub static GET_TYPENAME_BUFFER_CUSTOM_PADDING: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomPadding<16>"),
});

pub static GET_TYPENAME_BUFFER_DOUBLE_WORD_ALIGNED: rt::Const<NameBuffer<57, 58>> =
    rt::Const::new(NameBuffer::<57, 58> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DoubleWordAligned"),
    });

pub static GET_TYPENAME_BUFFER_EXPECT_ATOMIC_PAUSE: rt::Const<NameBuffer<57, 58>> =
    rt::Const::new(NameBuffer::<57, 58> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ExpectAtomicPause"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_COMPOSITE: rt::Const<NameBuffer<57, 58>> =
    rt::Const::new(NameBuffer::<57, 58> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithComposite"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_FINALIZER: rt::Const<NameBuffer<57, 58>> =
    rt::Const::new(NameBuffer::<57, 58> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithFinalizer"),
    });

pub static GET_TYPENAME_BUFFER_EPHEMERON_VALUE: rt::Const<NameBuffer<28, 29>> =
    rt::Const::new(NameBuffer::<28, 29> { name: rt::chars(b"v8::internal::EphemeronValue") });

pub static GET_TYPENAME_BUFFER_CUSTOM_G_CED1: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed1") });

pub static GET_TYPENAME_BUFFER_CUSTOM_G_CED2: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed2") });

pub static GET_TYPENAME_BUFFER_DERIVED_G_CED: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DerivedGCed") });

pub static GET_TYPENAME_BUFFER_G_CED_10: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<65536>") });

pub static GET_TYPENAME_BUFFER_OTHER_NO_NAME: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherNoName") });

pub static GET_TYPENAME_BUFFER_REGULAR_G_CED: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::RegularGCed") });

pub static GET_TYPENAME_BUFFER_CLONER_2: rt::Const<NameBuffer<69, 70>> = rt::Const::new(NameBuffer::<69, 70> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::WeakPersistent>"),
});

pub static GET_TYPENAME_BUFFER_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT: rt::Const<NameBuffer<69, 70>> =
    rt::Const::new(NameBuffer::<69, 70> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ResetReferenceInDestructorObject"),
    });

pub static GET_TYPENAME_BUFFER_NO_NAME: rt::Const<NameBuffer<46, 47>> =
    rt::Const::new(NameBuffer::<46, 47> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NoName") });

pub static GET_TYPENAME_BUFFER_WRAPPABLE: rt::Const<NameBuffer<46, 47>> =
    rt::Const::new(NameBuffer::<46, 47> { name: rt::chars(b"v8::internal::(anonymous namespace)::Wrappable") });

pub static GET_TYPENAME_BUFFER_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR: rt::Const<NameBuffer<68, 69>> =
    rt::Const::new(NameBuffer::<68, 69> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedWithConservativeGCInCtor"),
    });

pub static GET_TYPENAME_BUFFER_CLONER_4: rt::Const<NameBuffer<88, 89>> = rt::Const::new(NameBuffer::<88, 89> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::WeakCrossThreadPersistent>"),
});

pub static GET_TYPENAME_BUFFER_G_CED_INHERITED: rt::Const<NameBuffer<30, 31>> =
    rt::Const::new(NameBuffer::<30, 31> { name: rt::chars(b"cppgc::internal::GCedInherited") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_IN_CONSTRUCTION_CALLBACK: rt::Const<NameBuffer<70, 71>> =
    rt::Const::new(NameBuffer::<70, 71> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallback"),
    });

pub static GET_TYPENAME_BUFFER_ALIGNED_CUSTOM_PADDING: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::AlignedCustomPadding<16>"),
    });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_AND_CHILD: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild"),
    });

pub static GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable"),
    });

pub static GET_TYPENAME_BUFFER_MIXIN: rt::Const<NameBuffer<97, 98>> = rt::Const::new(NameBuffer::<97, 98> {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::Mixin>",
    ),
});

pub static GET_TYPENAME_BUFFER_G_CED_9: rt::Const<NameBuffer<41, 42>> =
    rt::Const::new(NameBuffer::<41, 42> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCed") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_MEMBER_2: rt::Const<NameBuffer<156, 157>> = rt::Const::new(NameBuffer::<156, 157> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::subtle::UncompressedMember, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GET_TYPENAME_BUFFER_ALLOCATING_FINALIZER: rt::Const<NameBuffer<59, 60>> =
    rt::Const::new(NameBuffer::<59, 60> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::AllocatingFinalizer"),
    });

pub static GET_TYPENAME_BUFFER_LARGE_FINALIZABLE: rt::Const<NameBuffer<59, 60>> =
    rt::Const::new(NameBuffer::<59, 60> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<131072>"),
    });

impl NameTrait<LargeNormalObject> {
    #[inline]
    pub unsafe fn get_name_large_normal_object(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_large_normal_object(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_large_normal_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_large_normal_object(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_large_normal_object(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_large_normal_object(), name_was_hidden: false }
    }
}

impl NameTrait<MovableSampledGCed> {
    pub unsafe fn get_name_plain_movable_sampled_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_4(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<MovableSampledHolder> {
    #[inline]
    pub unsafe fn get_name_movable_sampled_holder(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_movable_sampled_holder(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_movable_sampled_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_movable_sampled_holder(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_movable_sampled_holder(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_movable_sampled_holder(), name_was_hidden: false }
    }
}

impl NameTrait<AlignedCustomPadding> {
    pub unsafe fn get_name_plain_aligned_custom_padding(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_5(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<AllocatingFinalizer> {
    pub unsafe fn get_name_plain_allocating_finalizer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_6(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<BaseWithVirtualDestructor> {
    pub unsafe fn get_name_plain_base_with_virtual_destructor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<BasicType> {
    pub unsafe fn get_name_plain_basic_type(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CallbackInCtor> {
    pub unsafe fn get_name_plain_callback_in_ctor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn get_name_check_g_ced_with_mixin_in_construction_before_initializer_list(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_check_g_ced_with_mixin_in_construction_before_initializer_list(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_check_g_ced_with_mixin_in_construction_before_initializer_list(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_check_g_ced_with_mixin_in_construction_before_initializer_list(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_check_g_ced_with_mixin_in_construction_before_initializer_list(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName {
            value: get_typename_check_g_ced_with_mixin_in_construction_before_initializer_list(),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn get_name_check_object_in_construction_before_initializer_list(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_check_object_in_construction_before_initializer_list(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_check_object_in_construction_before_initializer_list(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_check_object_in_construction_before_initializer_list(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_check_object_in_construction_before_initializer_list(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName {
            value: get_typename_check_object_in_construction_before_initializer_list(),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<Child> {
    pub unsafe fn get_name_plain_child(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_10(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<persistent_family_unittest::Child> {
    pub unsafe fn get_name_plain_child(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_10(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ChildOfBaseWithVirtualDestructor> {
    pub unsafe fn get_name_plain_child_of_base_with_virtual_destructor(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_11(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ClassWithName> {
    pub unsafe fn get_name_plain_class_with_name(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Cloner> {
    pub unsafe fn get_name_plain_cloner_persistent(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    pub unsafe fn get_name_plain_cloner_weak_persistent(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_12(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    pub unsafe fn get_name_plain_cloner_cross_thread_persistent(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_13(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_cloner(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_cloner(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_cloner_weak_cross_thread_persistent(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_cloner(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_cloner(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_cloner(), name_was_hidden: false }
    }
}

impl NameTrait<CompactableGCed> {
    pub unsafe fn get_name_plain_compactable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<custom_spaces_unittest::CompactableGCed> {
    pub unsafe fn get_name_plain_compactable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait10 {
    pub unsafe fn get_name_plain_compactable_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_15(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait1 {
    pub unsafe fn get_name_plain_compactable_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait3 {
    pub unsafe fn get_name_plain_compactable_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ConcurrentlyTraceable> {
    pub unsafe fn get_name_plain_concurrently_traceable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_15(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomGCed1> {
    pub unsafe fn get_name_plain_custom_g_ced1(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomGCed2> {
    pub unsafe fn get_name_plain_custom_g_ced2(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomGCedFinal1> {
    pub unsafe fn get_name_plain_custom_g_ced_final1(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomGCedFinal2> {
    pub unsafe fn get_name_plain_custom_g_ced_final2(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomGCedWithDoubleWordAlignment> {
    pub unsafe fn get_name_plain_custom_g_ced_with_double_word_alignment(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_19(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CustomPadding> {
    pub unsafe fn get_name_plain_custom_padding(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DefaultCompactableGCed> {
    pub unsafe fn get_name_plain_default_compactable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_21(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DerivedGCed> {
    pub unsafe fn get_name_plain_derived_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<member_unittest::DerivedGCed> {
    pub unsafe fn get_name_plain_derived_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DestructionCounter> {
    pub unsafe fn get_name_plain_destruction_counter(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DoubleWordAligned> {
    pub unsafe fn get_name_plain_double_word_aligned(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DynamicallySized> {
    pub unsafe fn get_name_plain_dynamically_sized(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DynamicallySizedObject> {
    pub unsafe fn get_name_plain_dynamically_sized_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_21(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<EphemeronHolder> {
    pub unsafe fn get_name_plain_ephemeron_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<EphemeronHolderForKeyWithCallback> {
    pub unsafe fn get_name_plain_ephemeron_holder_for_key_with_callback(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_19(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<EphemeronHolderWithMixins> {
    pub unsafe fn get_name_plain_ephemeron_holder_with_mixins(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ExpectAtomicPause> {
    pub unsafe fn get_name_plain_expect_atomic_pause(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Finalizable<131072>> {
    pub unsafe fn get_name_plain_large_finalizable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_6(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Finalizable<32>> {
    pub unsafe fn get_name_plain_normal_finalizable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Foo> {
    pub unsafe fn get_name_plain_foo(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_23(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCInDestructor> {
    pub unsafe fn get_name_plain_gc_in_destructor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCed<128>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<128>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<128>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<131072>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCed<131072>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<131072>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<heap_statistics_collector_unittest::GCed<1>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCed<1>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<1>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<1>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<240>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<256>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<32>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<32>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCed<32>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<64>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<64>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCed<64>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<heap_statistics_collector_unittest::GCed<65536>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::GCed<8>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedVtable<8>> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marker_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marking_visitor_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<heap_registry_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<prefinalizer_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<testing_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<allocation_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<liveness_broker_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<cross_thread_persistent_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ephemeron_pair_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<visitor_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<concurrent_marking_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<persistent_family_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marking_verifier_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<object_size_trait_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<member_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<garbage_collected_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<write_barrier_unittest::GCed> {
    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedExpectSweepingOnOwningThread> {
    pub unsafe fn get_name_plain_g_ced_expect_sweeping_on_owning_thread(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_11(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn get_name_concurrently_traceable(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_concurrently_traceable(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_concurrently_traceable_g_ced_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_concurrently_traceable(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_concurrently_traceable(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_concurrently_traceable(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn get_name_g_ced_g_ced_holder(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_g_ced_holder(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_g_ced_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_g_ced_holder(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_g_ced_holder(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_g_ced_holder(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_callback(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_callback(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_callback_g_ced_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_callback(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_callback(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_callback(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn get_name_mixin(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_mixin(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_mixin(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_mixin(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_mixin(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<NotConcurrentlyTraceable>> {
    pub unsafe fn get_name_plain_not_concurrently_traceable_g_ced_holder(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_27(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedMixinApplication> {
    pub unsafe fn get_name_plain_g_ced_mixin_application(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithCallback> {
    pub unsafe fn get_name_plain_g_ced_with_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marker_unittest::GCedWithCallback> {
    pub unsafe fn get_name_plain_g_ced_with_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marking_verifier_unittest::GCedWithCallback> {
    pub unsafe fn get_name_plain_g_ced_with_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithCallbackAndChild> {
    pub unsafe fn get_name_plain_g_ced_with_callback_and_child(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_5(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithComposite> {
    pub unsafe fn get_name_plain_g_ced_with_composite(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_composite_with_vtable(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_composite_with_vtable(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_composite_with_vtable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_composite_with_vtable(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_composite_with_vtable(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_composite_with_vtable(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithConstWeakMember> {
    pub unsafe fn get_name_plain_g_ced_with_const_weak_member(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_28(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithCustomWeakCallback> {
    pub unsafe fn get_name_plain_g_ced_with_custom_weak_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_29(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<minor_gc_unittest::GCedWithCustomWeakCallback> {
    pub unsafe fn get_name_plain_g_ced_with_custom_weak_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_29(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithDestructor> {
    pub unsafe fn get_name_plain_g_ced_with_destructor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithFinalizer> {
    pub unsafe fn get_name_plain_g_ced_with_finalizer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_20(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_in_construction_callback(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_in_construction_callback(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_in_construction_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_in_construction_callback(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_in_construction_callback(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_in_construction_callback(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithInConstructionCallbackWithMember> {
    pub unsafe fn get_name_plain_g_ced_with_in_construction_callback_with_member(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_30(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTraitLarge {
    #[inline]
    pub unsafe fn get_name_large(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_large(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_large_g_ced_with_inlined_array(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_large(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_large(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_large(), name_was_hidden: false }
    }
}

impl NameTraitSmall {
    pub unsafe fn get_name_plain_small_g_ced_with_inlined_array(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_27(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithInlinedArray> {
    pub unsafe fn get_name_plain_g_ced_with_inlined_array(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMembers> {
    pub unsafe fn get_name_plain_g_ced_with_members(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<object_size_trait_unittest::GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<prefinalizer_unittest::GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<concurrent_marking_unittest::GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ephemeron_pair_unittest::GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<marking_visitor_unittest::GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMixinWithInConstructionCallback> {
    pub unsafe fn get_name_plain_g_ced_with_mixin_with_in_construction_callback(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_32(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMixinWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_mixin_with_post_construction_callback(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_mixin_with_post_construction_callback(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_mixin_with_post_construction_callback(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_g_ced_with_mixin_with_post_construction_callback(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_mixin_with_post_construction_callback(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName {
            value: get_typename_g_ced_with_mixin_with_post_construction_callback(),
            name_was_hidden: false,
        }
    }
}

impl NameTrait<GCedWithMixins> {
    pub unsafe fn get_name_plain_g_ced_with_mixins(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMultipleComposite> {
    pub unsafe fn get_name_plain_g_ced_with_multiple_composite(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMultipleCompositeUninitializedVtable> {
    pub unsafe fn get_name_plain_g_ced_with_multiple_composite_uninitialized_vtable(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_13(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_multiple_member(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_multiple_member(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_multiple_member(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_multiple_member(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_multiple_member(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_multiple_member(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_multiple_member(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_multiple_member(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_multiple_member(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_multiple_member(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_multiple_member(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_multiple_member_2(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithPostConstructionCallback> {
    pub unsafe fn get_name_plain_g_ced_with_post_construction_callback(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_11(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<HeapAllocatedArray> {
    pub unsafe fn get_name_plain_heap_allocated_array(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Holder> {
    #[inline]
    pub unsafe fn get_name_g_ced_with_callback_and_child(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_with_callback_and_child(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_with_callback_and_child_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_with_callback_and_child(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_with_callback_and_child(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_callback_and_child(), name_was_hidden: false }
    }
}

impl NameTrait<marker_unittest::Holder> {
    pub unsafe fn get_name_plain_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<sweeper_unittest::Holder> {
    pub unsafe fn get_name_plain_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    pub unsafe fn get_name_plain_in_construction_with_young_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_34(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    pub unsafe fn get_name_plain_in_construction_with_young_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_34(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<KeyWithCallback> {
    pub unsafe fn get_name_plain_key_with_callback(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LargeDoubleWordAligned> {
    pub unsafe fn get_name_plain_large_double_word_aligned(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_21(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LargeObjectCheckingPayloadForZeroMemory> {
    pub unsafe fn get_name_plain_large_object_checking_payload_for_zero_memory(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_32(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LargeObjectGCDuringCtor> {
    pub unsafe fn get_name_plain_large_object_gc_during_ctor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_28(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LargeSampledObject> {
    pub unsafe fn get_name_plain_large_sampled_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LinkedNode> {
    pub unsafe fn get_name_plain_linked_node(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<MixinInstanceWithoutTrace> {
    pub unsafe fn get_name_plain_mixin_instance_without_trace(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<MutatingPrefinalizer> {
    pub unsafe fn get_name_plain_mutating_prefinalizer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NestedInConstructionWithYoungRef> {
    #[inline]
    pub unsafe fn get_name_nested_in_construction_with_young_ref(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_nested_in_construction_with_young_ref(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_nested_in_construction_with_young_ref(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_nested_in_construction_with_young_ref(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_nested_in_construction_with_young_ref(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_nested_in_construction_with_young_ref(), name_was_hidden: false }
    }
}

impl NameTrait<NoName> {
    pub unsafe fn get_name_plain_no_name(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NonFinalizable<131072>> {
    pub unsafe fn get_name_plain_large_non_finalizable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_21(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NonFinalizable<32>> {
    pub unsafe fn get_name_plain_normal_non_finalizable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NonTraceableGCed> {
    pub unsafe fn get_name_plain_non_traceable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NotCompactableGCed> {
    pub unsafe fn get_name_plain_not_compactable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<NotConcurrentlyTraceable> {
    pub unsafe fn get_name_plain_not_concurrently_traceable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_5(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ObjectWithEphemeronPair> {
    pub unsafe fn get_name_plain_object_with_ephemeron_pair(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_28(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<OtherBasicType> {
    pub unsafe fn get_name_plain_other_basic_type(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<OtherNoName> {
    pub unsafe fn get_name_plain_other_no_name(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ParentWithMixinPointer> {
    pub unsafe fn get_name_plain_parent_with_mixin_pointer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_21(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<PointsBack> {
    pub unsafe fn get_name_plain_points_back(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<RegularGCed> {
    pub unsafe fn get_name_plain_regular_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SampledObject> {
    pub unsafe fn get_name_plain_sampled_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SimpleGCedVtable<131072>> {
    pub unsafe fn get_name_plain_large_simple_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SimpleGCedVtable<16>> {
    pub unsafe fn get_name_plain_simple_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SimpleGCedVtable<64>> {
    pub unsafe fn get_name_plain_small_simple_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_9(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SimpleObject> {
    pub unsafe fn get_name_plain_simple_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SubClass> {
    pub unsafe fn get_name_plain_sub_class(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SubData> {
    pub unsafe fn get_name_plain_sub_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<SuperClass> {
    pub unsafe fn get_name_plain_super_class(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TraceCounter> {
    pub unsafe fn get_name_plain_trace_counter(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TraceableGCed> {
    pub unsafe fn get_name_plain_traceable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WeakTableBacking> {
    pub unsafe fn get_name_plain_weak_table_backing(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_18(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WeakTableHolder> {
    pub unsafe fn get_name_plain_weak_table_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_14(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedInherited> {
    #[inline]
    pub unsafe fn get_name_g_ced_inherited(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced_inherited(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced_inherited(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced_inherited(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced_inherited(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_inherited(), name_was_hidden: false }
    }
}

impl NameTrait<ConsoleImpl> {
    #[inline]
    pub unsafe fn get_name_console_impl(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_console_impl(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_console_impl(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_console_impl(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_console_impl(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_console_impl(), name_was_hidden: false }
    }
}

impl NameTrait<BaseWithoutName> {
    pub unsafe fn get_name_plain_base_without_name(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ExternalData> {
    pub unsafe fn get_name_plain_external_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_8(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ExternalDataWithJSRef> {
    pub unsafe fn get_name_plain_external_data_with_js_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn get_name_g_ced(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for(
            if (obj as *const unified_heap_snapshot_unittest::GCed).is_null() {
                std::ptr::null::<NameProvider>()
            } else {
                &raw const (*(obj as *const unified_heap_snapshot_unittest::GCed)).base_name_provider
            },
            name_retrieval_mode,
        )
    }

    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn get_name_g_ced(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_g_ced(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_g_ced(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_g_ced(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithCppHeapExternalJSRef> {
    pub unsafe fn get_name_plain_g_ced_with_cpp_heap_external_js_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_7(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithDynamicName> {
    pub unsafe fn get_name_plain_g_ced_with_dynamic_name(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithHeapRef> {
    pub unsafe fn get_name_plain_g_ced_with_heap_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_24(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithJSRef> {
    pub unsafe fn get_name_plain_g_ced_with_js_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithTracedReference> {
    pub unsafe fn get_name_plain_g_ced_with_traced_reference(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_16(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<InConstructionObjectReferringToGlobalHandle> {
    pub unsafe fn get_name_plain_in_construction_object_referring_to_global_handle(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void_30(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ResetReferenceInDestructorObject> {
    pub unsafe fn get_name_plain_reset_reference_in_destructor_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_12(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ResettingPreFinalizer> {
    pub unsafe fn get_name_plain_resetting_pre_finalizer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_22(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Wrappable> {
    pub unsafe fn get_name_plain_wrappable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<young_unified_heap_unittest::Wrappable> {
    pub unsafe fn get_name_plain_wrappable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WrappedContext> {
    pub unsafe fn get_name_plain_wrapped_context(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WrappedData> {
    pub unsafe fn get_name_plain_wrapped_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_26(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn get_name_wrapped_with_conservative_gc_in_ctor(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_wrapped_with_conservative_gc_in_ctor(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_wrapped_with_conservative_gc_in_ctor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_wrapped_with_conservative_gc_in_ctor(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_wrapped_with_conservative_gc_in_ctor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_wrapped_with_conservative_gc_in_ctor(), name_was_hidden: false }
    }
}

impl NameTrait<unified_heap_snapshot_unittest::CompactableGCed> {
    pub unsafe fn get_name_plain_compactable_g_ced(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CompactableHolder> {
    pub unsafe fn get_name_plain_compactable_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_2(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<EphemeronContainer> {
    #[inline]
    pub unsafe fn get_name_ephemeron_container(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_ephemeron_container(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_ephemeron_container(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_ephemeron_container(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_ephemeron_container(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_ephemeron_container(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn get_name_ephemeron_container_backing(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_ephemeron_container_backing(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_ephemeron_container_backing(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_ephemeron_container_backing(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_ephemeron_container_backing(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_ephemeron_container_backing(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronKey> {
    #[inline]
    pub unsafe fn get_name_ephemeron_key(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_ephemeron_key(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_ephemeron_key(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_ephemeron_key(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_ephemeron_key(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_ephemeron_key(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronValue> {
    pub unsafe fn get_name_plain_ephemeron_value(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_3(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithWeakMember> {
    pub unsafe fn get_name_plain_g_ced_with_weak_member(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<DummyWrappable> {
    pub unsafe fn get_name_plain_dummy_wrappable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}
