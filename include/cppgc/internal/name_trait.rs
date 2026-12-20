// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::name_provider::{HIDDEN_NAME, NameProvider, NameProviderVtable};
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{CommandLineAPIData, CommandLineAPIScopeData, TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::internal::name_trait;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::internal::name_trait::GET_TYPENAME_BUFFER_TEST_GARBAGED_COLLECTED_DATA;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::internal::name_trait::{
    GET_TYPENAME_BUFFER_LARGE_OBJECT, GET_TYPENAME_BUFFER_TINY_OBJECT, GET_TYPENAME_BUFFER_TREE_NODE,
};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::include::cppgc::internal::name_trait::{
    GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN, GET_TYPENAME_BUFFER_HOLDER,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::name_trait::{
    GET_TYPENAME_BUFFER_ALIGNED_CUSTOM_PADDING, GET_TYPENAME_BUFFER_ALLOCATING_FINALIZER,
    GET_TYPENAME_BUFFER_BASE_WITHOUT_NAME, GET_TYPENAME_BUFFER_BASE_WITH_VIRTUAL_DESTRUCTOR,
    GET_TYPENAME_BUFFER_BASIC_TYPE, GET_TYPENAME_BUFFER_CALLBACK_IN_CTOR, GET_TYPENAME_BUFFER_CHILD,
    GET_TYPENAME_BUFFER_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR, GET_TYPENAME_BUFFER_CLONER,
    GET_TYPENAME_BUFFER_CLONER_2, GET_TYPENAME_BUFFER_CLONER_3, GET_TYPENAME_BUFFER_COMPACTABLE_G_CED,
    GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER, GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_2,
    GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_3, GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_4,
    GET_TYPENAME_BUFFER_CONCURRENTLY_TRACEABLE, GET_TYPENAME_BUFFER_CUSTOM_G_CED1, GET_TYPENAME_BUFFER_CUSTOM_G_CED2,
    GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL1, GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL2,
    GET_TYPENAME_BUFFER_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT, GET_TYPENAME_BUFFER_CUSTOM_PADDING,
    GET_TYPENAME_BUFFER_DEFAULT_COMPACTABLE_G_CED, GET_TYPENAME_BUFFER_DERIVED_G_CED,
    GET_TYPENAME_BUFFER_DESTRUCTION_COUNTER, GET_TYPENAME_BUFFER_DOUBLE_WORD_ALIGNED,
    GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED, GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED_OBJECT,
    GET_TYPENAME_BUFFER_EPHEMERON_HOLDER, GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK,
    GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_WITH_MIXINS, GET_TYPENAME_BUFFER_EPHEMERON_VALUE,
    GET_TYPENAME_BUFFER_EXPECT_ATOMIC_PAUSE, GET_TYPENAME_BUFFER_EXTERNAL_DATA,
    GET_TYPENAME_BUFFER_EXTERNAL_DATA_WITH_JS_REF, GET_TYPENAME_BUFFER_FOO, GET_TYPENAME_BUFFER_GC_IN_DESTRUCTOR,
    GET_TYPENAME_BUFFER_G_CED, GET_TYPENAME_BUFFER_G_CED_10, GET_TYPENAME_BUFFER_G_CED_11, GET_TYPENAME_BUFFER_G_CED_2,
    GET_TYPENAME_BUFFER_G_CED_3, GET_TYPENAME_BUFFER_G_CED_4, GET_TYPENAME_BUFFER_G_CED_5, GET_TYPENAME_BUFFER_G_CED_6,
    GET_TYPENAME_BUFFER_G_CED_7, GET_TYPENAME_BUFFER_G_CED_8,
    GET_TYPENAME_BUFFER_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD, GET_TYPENAME_BUFFER_G_CED_MIXIN_APPLICATION,
    GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK, GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_AND_CHILD,
    GET_TYPENAME_BUFFER_G_CED_WITH_COMPOSITE, GET_TYPENAME_BUFFER_G_CED_WITH_CONST_WEAK_MEMBER,
    GET_TYPENAME_BUFFER_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF, GET_TYPENAME_BUFFER_G_CED_WITH_CUSTOM_WEAK_CALLBACK,
    GET_TYPENAME_BUFFER_G_CED_WITH_DESTRUCTOR, GET_TYPENAME_BUFFER_G_CED_WITH_FINALIZER,
    GET_TYPENAME_BUFFER_G_CED_WITH_HEAP_REF, GET_TYPENAME_BUFFER_G_CED_WITH_INLINED_ARRAY,
    GET_TYPENAME_BUFFER_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER, GET_TYPENAME_BUFFER_G_CED_WITH_JS_REF,
    GET_TYPENAME_BUFFER_G_CED_WITH_MEMBERS, GET_TYPENAME_BUFFER_G_CED_WITH_MIXINS,
    GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK,
    GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE,
    GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE,
    GET_TYPENAME_BUFFER_G_CED_WITH_POST_CONSTRUCTION_CALLBACK, GET_TYPENAME_BUFFER_G_CED_WITH_TRACED_REFERENCE,
    GET_TYPENAME_BUFFER_HEAP_ALLOCATED_ARRAY, GET_TYPENAME_BUFFER_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE,
    GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF, GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF_2,
    GET_TYPENAME_BUFFER_KEY_WITH_CALLBACK, GET_TYPENAME_BUFFER_LARGE_DOUBLE_WORD_ALIGNED,
    GET_TYPENAME_BUFFER_LARGE_FINALIZABLE, GET_TYPENAME_BUFFER_LARGE_NON_FINALIZABLE,
    GET_TYPENAME_BUFFER_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY, GET_TYPENAME_BUFFER_LARGE_OBJECT_GC_DURING_CTOR,
    GET_TYPENAME_BUFFER_LARGE_SAMPLED_OBJECT, GET_TYPENAME_BUFFER_LARGE_SIMPLE_G_CED, GET_TYPENAME_BUFFER_LINKED_NODE,
    GET_TYPENAME_BUFFER_MIXIN_INSTANCE_WITHOUT_TRACE, GET_TYPENAME_BUFFER_MOVABLE_SAMPLED_G_CED,
    GET_TYPENAME_BUFFER_MUTATING_PREFINALIZER, GET_TYPENAME_BUFFER_NON_TRACEABLE_G_CED,
    GET_TYPENAME_BUFFER_NORMAL_FINALIZABLE, GET_TYPENAME_BUFFER_NORMAL_NON_FINALIZABLE,
    GET_TYPENAME_BUFFER_NOT_COMPACTABLE_G_CED, GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE,
    GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER, GET_TYPENAME_BUFFER_NO_NAME,
    GET_TYPENAME_BUFFER_OBJECT_WITH_EPHEMERON_PAIR, GET_TYPENAME_BUFFER_OTHER_BASIC_TYPE,
    GET_TYPENAME_BUFFER_OTHER_NO_NAME, GET_TYPENAME_BUFFER_PARENT_WITH_MIXIN_POINTER, GET_TYPENAME_BUFFER_POINTS_BACK,
    GET_TYPENAME_BUFFER_REGULAR_G_CED, GET_TYPENAME_BUFFER_RESETTING_PRE_FINALIZER,
    GET_TYPENAME_BUFFER_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT, GET_TYPENAME_BUFFER_SAMPLED_OBJECT,
    GET_TYPENAME_BUFFER_SIMPLE_G_CED, GET_TYPENAME_BUFFER_SIMPLE_OBJECT,
    GET_TYPENAME_BUFFER_SMALL_G_CED_WITH_INLINED_ARRAY, GET_TYPENAME_BUFFER_SMALL_SIMPLE_G_CED,
    GET_TYPENAME_BUFFER_SUB_CLASS, GET_TYPENAME_BUFFER_SUB_DATA, GET_TYPENAME_BUFFER_SUPER_CLASS,
    GET_TYPENAME_BUFFER_TRACEABLE_G_CED, GET_TYPENAME_BUFFER_TRACE_COUNTER, GET_TYPENAME_BUFFER_WEAK_TABLE_BACKING,
    GET_TYPENAME_BUFFER_WEAK_TABLE_HOLDER, GET_TYPENAME_BUFFER_WRAPPABLE, GET_TYPENAME_BUFFER_WRAPPED_DATA,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, compactor_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_registry_unittest, heap_unittest,
    liveness_broker_unittest, marker_unittest, marking_verifier_unittest, marking_visitor_unittest, member_unittest,
    minor_gc_unittest, object_size_trait_unittest, persistent_family_unittest, prefinalizer_unittest, sweeper_unittest,
    testing_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor, CustomPadding, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed, SampledObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, NotConcurrentlyTraceable, WeakTableBacking, WeakTableHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableGCed, CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2, CustomGCedWithDoubleWordAlignment,
    DefaultCompactableGCed, NotCompactableGCed, RegularGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{GCedWithMixin, GCedWithPostConstructionCallback};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallbackWithMember, GCedWithMixinWithInConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{GCType, InConstructionWithYoungRef, SimpleGCedVtable};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DestructionCounter, TraceCounter};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixins, LinkedNode, MutatingPrefinalizer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCustomWeakCallback, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{Child, GCedWithInlinedArray, ParentWithMixinPointer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, young_unified_heap_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronValue, ExternalData, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithJSRef,
    GCedWithTracedReference,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData,
};

/// Provides constexpr c-string storage for a name of fixed |Size| characters.
/// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer<const SIZE: usize, const N: usize> {
    pub name: [i8; N],
}

pub unsafe fn get_typename_2<T: Copy>() -> *const i8
where
    T: Buffer_27,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_27>::value().p()).name as *const i8
}

pub unsafe fn get_typename_3<T: Copy>() -> *const i8
where
    T: Buffer_22,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_22>::value().p()).name as *const i8
}

pub unsafe fn get_typename_4<T: Copy>() -> *const i8
where
    T: Buffer_23,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_23>::value().p()).name as *const i8
}

pub unsafe fn get_typename_5<T: Copy>() -> *const i8
where
    T: Buffer_19,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_19>::value().p()).name as *const i8
}

pub unsafe fn get_typename_6<T: Copy>() -> *const i8
where
    T: Buffer_26,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_26>::value().p()).name as *const i8
}

pub unsafe fn get_typename_7<T: Copy>() -> *const i8
where
    T: Buffer_11,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_11>::value().p()).name as *const i8
}

pub unsafe fn get_typename_8<T: Copy>() -> *const i8
where
    T: Buffer_10,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_10>::value().p()).name as *const i8
}

pub unsafe fn get_typename_9<T: Copy>() -> *const i8
where
    T: Buffer_14,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_14>::value().p()).name as *const i8
}

pub unsafe fn get_typename_child<T: Copy>() -> *const i8
where
    T: Buffer_34,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_34>::value().p()).name as *const i8
}

pub unsafe fn get_typename_10<T: Copy>() -> *const i8
where
    T: Buffer_18,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_18>::value().p()).name as *const i8
}

pub unsafe fn get_typename_11<T: Copy>() -> *const i8
where
    T: Buffer_33,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_33>::value().p()).name as *const i8
}

pub unsafe fn get_typename_12<T: Copy>() -> *const i8
where
    T: Buffer_29,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_29>::value().p()).name as *const i8
}

pub unsafe fn get_typename_13<T: Copy>() -> *const i8
where
    T: Buffer_9,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_9>::value().p()).name as *const i8
}

pub unsafe fn get_typename_14<T: Copy>() -> *const i8
where
    T: Buffer_31,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_31>::value().p()).name as *const i8
}

pub unsafe fn get_typename_15<T: Copy>() -> *const i8
where
    T: Buffer_15,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_15>::value().p()).name as *const i8
}

pub unsafe fn get_typename<T: Copy>() -> *const i8
where
    T: Buffer_2,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_2>::value().p()).name as *const i8
}

pub unsafe fn get_typename_16<T: Copy>() -> *const i8
where
    T: Buffer_5,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_5>::value().p()).name as *const i8
}

pub unsafe fn get_typename_17<T: Copy>() -> *const i8
where
    T: Buffer_25,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_25>::value().p()).name as *const i8
}

pub unsafe fn get_typename_18<T: Copy>() -> *const i8
where
    T: Buffer_17,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_17>::value().p()).name as *const i8
}

pub unsafe fn get_typename_19<T: Copy>() -> *const i8
where
    T: Buffer_16,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_16>::value().p()).name as *const i8
}

pub unsafe fn get_typename_20<T: Copy>() -> *const i8
where
    T: Buffer_4,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_4>::value().p()).name as *const i8
}

pub unsafe fn get_typename_21<T: Copy>() -> *const i8
where
    T: Buffer_21,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_21>::value().p()).name as *const i8
}

pub unsafe fn get_typename_22<T: Copy>() -> *const i8
where
    T: Buffer_8,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_8>::value().p()).name as *const i8
}

pub unsafe fn get_typename_23<T: Copy>() -> *const i8
where
    T: Buffer_6,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_6>::value().p()).name as *const i8
}

pub unsafe fn get_typename_24<T: Copy>() -> *const i8
where
    T: Buffer_7,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_7>::value().p()).name as *const i8
}

pub unsafe fn get_typename_g_ced<T: Copy>() -> *const i8
where
    T: Buffer,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer>::value().p()).name as *const i8
}

pub unsafe fn get_typename_25<T: Copy>() -> *const i8
where
    T: Buffer_32,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_32>::value().p()).name as *const i8
}

pub unsafe fn get_typename_26<T: Copy>() -> *const i8
where
    T: Buffer_20,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_20>::value().p()).name as *const i8
}

pub unsafe fn get_typename_g_ced_with_custom_weak_callback<T: Copy>() -> *const i8
where
    T: Buffer_28,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_28>::value().p()).name as *const i8
}

pub unsafe fn get_typename_27<T: Copy>() -> *const i8
where
    T: Buffer_30,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_30>::value().p()).name as *const i8
}

pub unsafe fn get_typename_28<T: Copy>() -> *const i8
where
    T: Buffer_3,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_3>::value().p()).name as *const i8
}

pub unsafe fn get_typename_29<T: Copy>() -> *const i8
where
    T: Buffer_24,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_24>::value().p()).name as *const i8
}

pub unsafe fn get_typename_30<T: Copy>() -> *const i8
where
    T: Buffer_12,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_12>::value().p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn get_typename_in_construction_with_young_ref<const N: i32>() -> *const i8
where
    InConstructionWithYoungRef<N>: Buffer_35,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<InConstructionWithYoungRef<N> as Buffer_35>::value().p()).name as *const i8
}

pub unsafe fn get_typename_31<T: Copy>() -> *const i8
where
    T: Buffer_13,
{
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*<T as Buffer_13>::value().p()).name as *const i8
}

pub unsafe fn get_typename_cpp_gc_managed_wrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_CPP_GC_MANAGED_WRAPPER.p()).name as *const i8
}

pub unsafe fn get_typename_embedder_data_slot_wrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_EMBEDDER_DATA_SLOT_WRAPPER.p()).name as *const i8
}

pub unsafe fn get_typename_v8_console() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER_V8_CONSOLE.p()).name as *const i8
}

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER_G_CED_BUFFER: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedBuffer") });

pub static GET_TYPENAME_BUFFER_EMBEDDER_DATA_SLOT_WRAPPER: rt::Const<NameBuffer<37, 38>> =
    rt::Const::new(NameBuffer::<37, 38> { name: rt::chars(b"v8::internal::EmbedderDataSlotWrapper") });

pub static GET_TYPENAME_BUFFER_COMMAND_LINE_API_SCOPE_DATA: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIScope::Data") });

pub static GET_TYPENAME_BUFFER_V8_CONSOLE: rt::Const<NameBuffer<23, 24>> =
    rt::Const::new(NameBuffer::<23, 24> { name: rt::chars(b"v8_inspector::V8Console") });

pub static GET_TYPENAME_BUFFER_EXTERNAL_STRING_RESOURCE_WRAPPER: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"v8::internal::ExternalStringResourceWrapper") });

pub static GET_TYPENAME_BUFFER_COMMAND_LINE_API_DATA: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIData") });

pub static GET_TYPENAME_BUFFER_CHANNEL_WRAPPER: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"v8_inspector::(anonymous namespace)::ChannelWrapper") });

pub static GET_TYPENAME_BUFFER_CPP_GC_MANAGED_WRAPPER: rt::Const<NameBuffer<33, 34>> =
    rt::Const::new(NameBuffer::<33, 34> { name: rt::chars(b"v8::internal::CppGCManagedWrapper") });

pub trait Buffer_6: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>>;
}

pub trait Buffer_11: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>>;
}

pub trait Buffer_15: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>>;
}

pub trait Buffer_28: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<66, 67>>;
}

pub trait Buffer_5: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>>;
}

pub trait Buffer_27: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<31, 32>>;
}

pub trait Buffer_20: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<63, 64>>;
}

pub trait Buffer_23: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<25, 26>>;
}

pub trait Buffer_16: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>>;
}

pub trait Buffer_13: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>>;
}

pub trait Buffer_29: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<84, 85>>;
}

pub trait Buffer_30: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<80, 81>>;
}

pub trait Buffer_14: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>>;
}

pub trait Buffer_35: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<122, 123>>;
}

pub trait Buffer: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>>;
}

pub trait Buffer_3: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>>;
}

pub trait Buffer_4: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>>;
}

pub trait Buffer_9: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>>;
}

pub trait Buffer_24: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<79, 80>>;
}

pub trait Buffer_8: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>>;
}

pub trait Buffer_25: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<73, 74>>;
}

pub trait Buffer_21: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<43, 44>>;
}

pub trait Buffer_32: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<116, 117>>;
}

pub trait Buffer_10: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>>;
}

pub trait Buffer_18: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<72, 73>>;
}

pub trait Buffer_34: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<45, 46>>;
}

pub trait Buffer_31: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<61, 62>>;
}

pub trait Buffer_7: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>>;
}

pub trait Buffer_17: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>>;
}

pub trait Buffer_22: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<28, 29>>;
}

pub trait Buffer_2: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>>;
}

pub trait Buffer_33: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<69, 70>>;
}

pub trait Buffer_12: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>>;
}

pub trait Buffer_19: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<64, 65>>;
}

pub trait Buffer_26: Sized {
    unsafe fn value() -> &'static rt::Const<NameBuffer<59, 60>>;
}

#[cfg(feature = "unittests")]
impl Buffer_6 for GCed<1> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for GCedVtable<1> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for heap_unittest::GCed<1> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for sweeper_unittest::GCed<1> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for GCedVtable<8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_3 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for sweeper_unittest::GCed<8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_3 }
}

#[cfg(feature = "unittests")]
impl Buffer_6 for SubData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_SUB_DATA }
}

impl Buffer_6 for GCedBuffer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<47, 48>> { &GET_TYPENAME_BUFFER_G_CED_BUFFER }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for BaseWithVirtualDestructor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> { &GET_TYPENAME_BUFFER_BASE_WITH_VIRTUAL_DESTRUCTOR }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for Cloner {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> { &GET_TYPENAME_BUFFER_CLONER }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for EphemeronHolderWithMixins {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> { &GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_WITH_MIXINS }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for GCedWithMultipleComposite {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for MixinInstanceWithoutTrace {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> { &GET_TYPENAME_BUFFER_MIXIN_INSTANCE_WITHOUT_TRACE }
}

#[cfg(feature = "unittests")]
impl Buffer_11 for GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<65, 66>> {
        &GET_TYPENAME_BUFFER_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF
    }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for CompactableHolder<1, 1> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for CompactableHolder<3, 3> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_3 }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for GCedMixinApplication {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_G_CED_MIXIN_APPLICATION }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for GCedWithInlinedArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_G_CED_WITH_INLINED_ARRAY }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for MutatingPrefinalizer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_MUTATING_PREFINALIZER }
}

#[cfg(feature = "unittests")]
impl Buffer_15 for GCedWithTracedReference {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<60, 61>> { &GET_TYPENAME_BUFFER_G_CED_WITH_TRACED_REFERENCE }
}

#[cfg(feature = "unittests")]
impl Buffer_28 for GCedWithCustomWeakCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<66, 67>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CUSTOM_WEAK_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_28 for minor_gc_unittest::GCedWithCustomWeakCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<66, 67>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CUSTOM_WEAK_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for CustomGCedFinal1 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL1 }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for CustomGCedFinal2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_CUSTOM_G_CED_FINAL2 }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for DynamicallySized {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for GCedWithCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for marking_verifier_unittest::GCedWithCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for marker_unittest::GCedWithCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for NonTraceableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_NON_TRACEABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_5 for WeakTableBacking {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<56, 57>> { &GET_TYPENAME_BUFFER_WEAK_TABLE_BACKING }
}

#[cfg(feature = "cppgc_benchmarks")]
impl Buffer_27 for TreeNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<31, 32>> { &GET_TYPENAME_BUFFER_TREE_NODE }
}

#[cfg(feature = "unittests")]
impl Buffer_27 for unified_heap_snapshot_unittest::CompactableHolder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<31, 32>> { &GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER }
}

#[cfg(feature = "unittests")]
impl Buffer_20 for GCedWithConstWeakMember {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<63, 64>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CONST_WEAK_MEMBER }
}

#[cfg(feature = "unittests")]
impl Buffer_20 for LargeObjectGCDuringCtor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<63, 64>> { &GET_TYPENAME_BUFFER_LARGE_OBJECT_GC_DURING_CTOR }
}

#[cfg(feature = "unittests")]
impl Buffer_20 for ObjectWithEphemeronPair {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<63, 64>> { &GET_TYPENAME_BUFFER_OBJECT_WITH_EPHEMERON_PAIR }
}

#[cfg(feature = "cctest")]
impl Buffer_23 for TestGarbagedCollectedData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<25, 26>> { &GET_TYPENAME_BUFFER_TEST_GARBAGED_COLLECTED_DATA }
}

#[cfg(feature = "unittests")]
impl Buffer_23 for MovableSampledGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<25, 26>> { &GET_TYPENAME_BUFFER_MOVABLE_SAMPLED_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_16 for DefaultCompactableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>> { &GET_TYPENAME_BUFFER_DEFAULT_COMPACTABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_16 for DynamicallySizedObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>> { &GET_TYPENAME_BUFFER_DYNAMICALLY_SIZED_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_16 for LargeDoubleWordAligned {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>> { &GET_TYPENAME_BUFFER_LARGE_DOUBLE_WORD_ALIGNED }
}

#[cfg(feature = "unittests")]
impl Buffer_16 for NonFinalizable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>> { &GET_TYPENAME_BUFFER_LARGE_NON_FINALIZABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_16 for ParentWithMixinPointer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<62, 63>> { &GET_TYPENAME_BUFFER_PARENT_WITH_MIXIN_POINTER }
}

#[cfg(feature = "unittests")]
impl Buffer_13 for LinkedNode {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_LINKED_NODE }
}

#[cfg(feature = "unittests")]
impl Buffer_13 for PointsBack {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_POINTS_BACK }
}

#[cfg(feature = "unittests")]
impl Buffer_13 for SuperClass {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_SUPER_CLASS }
}

#[cfg(feature = "cppgc_benchmarks")]
impl Buffer_13 for TinyObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_TINY_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_13 for GCedWithJSRef {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_G_CED_WITH_JS_REF }
}

impl Buffer_13 for CommandLineAPIScopeData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<50, 51>> { &GET_TYPENAME_BUFFER_COMMAND_LINE_API_SCOPE_DATA }
}

#[cfg(feature = "unittests")]
impl Buffer_29 for Cloner {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<84, 85>> { &GET_TYPENAME_BUFFER_CLONER_3 }
}

#[cfg(feature = "unittests")]
impl Buffer_29 for GCedWithMultipleCompositeUninitializedVtable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<84, 85>> {
        &GET_TYPENAME_BUFFER_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE
    }
}

#[cfg(feature = "unittests")]
impl Buffer_30 for GCedWithInConstructionCallbackWithMember {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<80, 81>> {
        &GET_TYPENAME_BUFFER_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER
    }
}

#[cfg(feature = "unittests")]
impl Buffer_30 for InConstructionObjectReferringToGlobalHandle {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<80, 81>> {
        &GET_TYPENAME_BUFFER_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE
    }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for CallbackInCtor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_CALLBACK_IN_CTOR }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for GCInDestructor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_GC_IN_DESTRUCTOR }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for GCedWithMixins {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXINS }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for OtherBasicType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_OTHER_BASIC_TYPE }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for SimpleGCedVtable<16> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_SIMPLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_14 for SimpleGCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<54, 55>> { &GET_TYPENAME_BUFFER_SMALL_SIMPLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_35 for InConstructionWithYoungRef<{ GCType::Major as i32 }> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<122, 123>> {
        &GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF_2
    }
}

#[cfg(feature = "unittests")]
impl Buffer_35 for InConstructionWithYoungRef<{ GCType::Minor as i32 }> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<122, 123>> {
        &GET_TYPENAME_BUFFER_IN_CONSTRUCTION_WITH_YOUNG_REF
    }
}

#[cfg(feature = "unittests")]
impl Buffer for visitor_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for testing_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for marking_verifier_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for marker_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for liveness_broker_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for ephemeron_pair_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for cross_thread_persistent_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for allocation_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for member_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for marking_visitor_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for prefinalizer_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for garbage_collected_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for write_barrier_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for concurrent_marking_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for heap_registry_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for persistent_family_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer for object_size_trait_unittest::GCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<44, 45>> { &GET_TYPENAME_BUFFER_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for marking_visitor_unittest::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for ephemeron_pair_unittest::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for concurrent_marking_unittest::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for prefinalizer_unittest::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "cppgc_benchmarks")]
impl Buffer_3 for trace_perf::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for object_size_trait_unittest::GCedWithMixin {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for SampledObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_SAMPLED_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_3 for TraceableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<53, 54>> { &GET_TYPENAME_BUFFER_TRACEABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for DestructionCounter {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_DESTRUCTION_COUNTER }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for GCedWithDestructor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_G_CED_WITH_DESTRUCTOR }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for HeapAllocatedArray {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_HEAP_ALLOCATED_ARRAY }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for LargeSampledObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_LARGE_SAMPLED_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for NonFinalizable<32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_NORMAL_NON_FINALIZABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for NotCompactableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_NOT_COMPACTABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for SimpleGCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_LARGE_SIMPLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for ExternalDataWithJSRef {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_EXTERNAL_DATA_WITH_JS_REF }
}

#[cfg(feature = "unittests")]
impl Buffer_4 for ResettingPreFinalizer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<58, 59>> { &GET_TYPENAME_BUFFER_RESETTING_PRE_FINALIZER }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for CompactableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_COMPACTABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for compactor_unittest::CompactableGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_COMPACTABLE_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for EphemeronHolder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_EPHEMERON_HOLDER }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for Finalizable<32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_NORMAL_FINALIZABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for GCedWithMembers {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_G_CED_WITH_MEMBERS }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for KeyWithCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_KEY_WITH_CALLBACK }
}

#[cfg(feature = "unittests")]
impl Buffer_9 for WeakTableHolder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<55, 56>> { &GET_TYPENAME_BUFFER_WEAK_TABLE_HOLDER }
}

#[cfg(feature = "unittests")]
impl Buffer_24 for GCedWithMixinWithInConstructionCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<79, 80>> {
        &GET_TYPENAME_BUFFER_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK
    }
}

#[cfg(feature = "unittests")]
impl Buffer_24 for LargeObjectCheckingPayloadForZeroMemory {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<79, 80>> {
        &GET_TYPENAME_BUFFER_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY
    }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for GCedVtable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_G_CED_11 }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for sweeper_unittest::GCed<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_G_CED_11 }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for heap_unittest::GCed<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_G_CED_11 }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for SimpleObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_SIMPLE_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for TraceCounter {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_TRACE_COUNTER }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for BaseWithoutName {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_BASE_WITHOUT_NAME }
}

#[cfg(feature = "unittests")]
impl Buffer_8 for GCedWithHeapRef {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<52, 53>> { &GET_TYPENAME_BUFFER_G_CED_WITH_HEAP_REF }
}

#[cfg(feature = "unittests")]
impl Buffer_25 for CustomGCedWithDoubleWordAlignment {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<73, 74>> {
        &GET_TYPENAME_BUFFER_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT
    }
}

#[cfg(feature = "unittests")]
impl Buffer_25 for EphemeronHolderForKeyWithCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<73, 74>> {
        &GET_TYPENAME_BUFFER_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK
    }
}

#[cfg(feature = "unittests")]
impl Buffer_21 for Foo {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<43, 44>> { &GET_TYPENAME_BUFFER_FOO }
}

impl Buffer_21 for ExternalStringResourceWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<43, 44>> {
        &GET_TYPENAME_BUFFER_EXTERNAL_STRING_RESOURCE_WRAPPER
    }
}

impl Buffer_21 for CommandLineAPIData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<43, 44>> { &GET_TYPENAME_BUFFER_COMMAND_LINE_API_DATA }
}

#[cfg(feature = "unittests")]
impl Buffer_32 for GCedHolder<NotConcurrentlyTraceable> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<116, 117>> {
        &GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER
    }
}

#[cfg(feature = "unittests")]
impl Buffer_32 for minor_gc_unittest::GCedWithInlinedArray<SimpleGCedVtable<64>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<116, 117>> {
        &GET_TYPENAME_BUFFER_SMALL_G_CED_WITH_INLINED_ARRAY
    }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for BasicType {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_BASIC_TYPE }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for heap_unittest::GCed<128> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_G_CED_6 }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for sweeper_unittest::GCed<128> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_G_CED_6 }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for GCedVtable<128> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_G_CED_6 }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for sweeper_unittest::GCed<240> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_G_CED_7 }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for sweeper_unittest::GCed<256> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_G_CED_8 }
}

#[cfg(feature = "unittests")]
impl Buffer_10 for ExternalData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<49, 50>> { &GET_TYPENAME_BUFFER_EXTERNAL_DATA }
}

#[cfg(feature = "unittests")]
impl Buffer_18 for ChildOfBaseWithVirtualDestructor {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<72, 73>> {
        &GET_TYPENAME_BUFFER_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR
    }
}

#[cfg(feature = "unittests")]
impl Buffer_18 for GCedExpectSweepingOnOwningThread {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<72, 73>> {
        &GET_TYPENAME_BUFFER_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD
    }
}

#[cfg(feature = "unittests")]
impl Buffer_18 for GCedWithPostConstructionCallback {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<72, 73>> {
        &GET_TYPENAME_BUFFER_G_CED_WITH_POST_CONSTRUCTION_CALLBACK
    }
}

#[cfg(feature = "unittests")]
impl Buffer_34 for Child {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<45, 46>> { &GET_TYPENAME_BUFFER_CHILD }
}

#[cfg(feature = "unittests")]
impl Buffer_34 for persistent_family_unittest::Child {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<45, 46>> { &GET_TYPENAME_BUFFER_CHILD }
}

#[cfg(feature = "unittests")]
impl Buffer_31 for CompactableHolder<10, 10> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<61, 62>> { &GET_TYPENAME_BUFFER_COMPACTABLE_HOLDER_4 }
}

#[cfg(feature = "unittests")]
impl Buffer_31 for ConcurrentlyTraceable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<61, 62>> { &GET_TYPENAME_BUFFER_CONCURRENTLY_TRACEABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for sweeper_unittest::GCed<32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_4 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for GCedVtable<32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_4 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for heap_unittest::GCed<32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_4 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for GCedVtable<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_5 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for heap_unittest::GCed<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_5 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for sweeper_unittest::GCed<64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_G_CED_5 }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for SubClass {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_SUB_CLASS }
}

#[cfg(feature = "unittests")]
impl Buffer_7 for WrappedData {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<48, 49>> { &GET_TYPENAME_BUFFER_WRAPPED_DATA }
}

#[cfg(feature = "unittests")]
impl Buffer_17 for CustomPadding {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>> { &GET_TYPENAME_BUFFER_CUSTOM_PADDING }
}

#[cfg(feature = "unittests")]
impl Buffer_17 for DoubleWordAligned {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>> { &GET_TYPENAME_BUFFER_DOUBLE_WORD_ALIGNED }
}

#[cfg(feature = "unittests")]
impl Buffer_17 for ExpectAtomicPause {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>> { &GET_TYPENAME_BUFFER_EXPECT_ATOMIC_PAUSE }
}

#[cfg(feature = "unittests")]
impl Buffer_17 for GCedWithComposite {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>> { &GET_TYPENAME_BUFFER_G_CED_WITH_COMPOSITE }
}

#[cfg(feature = "unittests")]
impl Buffer_17 for GCedWithFinalizer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<57, 58>> { &GET_TYPENAME_BUFFER_G_CED_WITH_FINALIZER }
}

#[cfg(feature = "cctest")]
impl Buffer_22 for test_api::GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<28, 29>> {
        &name_trait::GET_TYPENAME_BUFFER_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF
    }
}

#[cfg(feature = "unittests")]
impl Buffer_22 for EphemeronValue {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<28, 29>> { &GET_TYPENAME_BUFFER_EPHEMERON_VALUE }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for CustomGCed1 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_CUSTOM_G_CED1 }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for CustomGCed2 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_CUSTOM_G_CED2 }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for DerivedGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_DERIVED_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for persistent_family_unittest::DerivedGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_DERIVED_G_CED }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for GCed<65536> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_G_CED_10 }
}

#[cfg(feature = "cppgc_benchmarks")]
impl Buffer_2 for LargeObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_LARGE_OBJECT }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for OtherNoName {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_OTHER_NO_NAME }
}

#[cfg(feature = "unittests")]
impl Buffer_2 for RegularGCed {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_REGULAR_G_CED }
}

impl Buffer_2 for ChannelWrapper {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<51, 52>> { &GET_TYPENAME_BUFFER_CHANNEL_WRAPPER }
}

#[cfg(feature = "unittests")]
impl Buffer_33 for Cloner {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<69, 70>> { &GET_TYPENAME_BUFFER_CLONER_2 }
}

#[cfg(feature = "unittests")]
impl Buffer_33 for ResetReferenceInDestructorObject {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<69, 70>> {
        &GET_TYPENAME_BUFFER_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT
    }
}

#[cfg(feature = "unittests")]
impl Buffer_12 for Holder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_HOLDER }
}

#[cfg(feature = "cppgc_benchmarks")]
impl Buffer_12 for trace_perf::Holder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_HOLDER }
}

#[cfg(feature = "unittests")]
impl Buffer_12 for sweeper_unittest::Holder {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_HOLDER }
}

#[cfg(feature = "unittests")]
impl Buffer_12 for NoName {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_NO_NAME }
}

#[cfg(feature = "unittests")]
impl Buffer_12 for Wrappable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_WRAPPABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_12 for young_unified_heap_unittest::Wrappable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<46, 47>> { &GET_TYPENAME_BUFFER_WRAPPABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_19 for AlignedCustomPadding {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<64, 65>> { &GET_TYPENAME_BUFFER_ALIGNED_CUSTOM_PADDING }
}

#[cfg(feature = "unittests")]
impl Buffer_19 for GCedWithCallbackAndChild {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<64, 65>> { &GET_TYPENAME_BUFFER_G_CED_WITH_CALLBACK_AND_CHILD }
}

#[cfg(feature = "unittests")]
impl Buffer_19 for NotConcurrentlyTraceable {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<64, 65>> { &GET_TYPENAME_BUFFER_NOT_CONCURRENTLY_TRACEABLE }
}

#[cfg(feature = "unittests")]
impl Buffer_26 for AllocatingFinalizer {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<59, 60>> { &GET_TYPENAME_BUFFER_ALLOCATING_FINALIZER }
}

#[cfg(feature = "unittests")]
impl Buffer_26 for Finalizable<131072> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<NameBuffer<59, 60>> { &GET_TYPENAME_BUFFER_LARGE_FINALIZABLE }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectName {
    pub value: *const i8,
    pub name_was_hidden: bool,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapObjectNameForUnnamedObject {
    UseClassNameIfSupported,
    UseHiddenName,
}

impl HeapObjectNameForUnnamedObject {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn heap_object_name_for_unnamed_object(number: u8) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitBase {
    pub _empty: u8,
}

/// Trait that specifies how the garbage collector retrieves the name for a
/// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type NameTrait10 = NameTrait<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type NameTrait1 = NameTrait<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type NameTrait3 = NameTrait<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type NameTraitLarge = NameTrait<minor_gc_unittest::GCedWithInlinedArray<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type NameTraitSmall = NameTrait<minor_gc_unittest::GCedWithInlinedArray<SimpleGCedVtable<64>>>;

impl<T: Copy> NameTrait<T> {
    #[inline]
    pub unsafe fn get_name_void(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for(obj as *const NameProvider, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_2(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_27,
    {
        Self::get_name_for_void_void(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_22,
    {
        Self::get_name_for_void_void_2(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_4(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_23,
    {
        Self::get_name_for_void_void_3(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_19,
    {
        Self::get_name_for_void_void_4(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_26,
    {
        Self::get_name_for_void_void_5(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_7(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_11,
    {
        Self::get_name_for_void_void_6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_8(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_10,
    {
        Self::get_name_for_void_void_7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_14,
    {
        Self::get_name_for_void_void_8(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_10(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_34,
    {
        Self::get_name_for_void_void_9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_11(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_18,
    {
        Self::get_name_for_void_void_10(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_12(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_33,
    {
        Self::get_name_for_void_void_11(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_13(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_29,
    {
        Self::get_name_for_void_void_12(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_14(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_9,
    {
        Self::get_name_for_void_void_13(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_15(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_31,
    {
        Self::get_name_for_void_void_14(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_16(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_15,
    {
        Self::get_name_for_void_void_15(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_17(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_2,
    {
        Self::get_name_for_void_void_16(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_18(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_5,
    {
        Self::get_name_for_void_void_17(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_19(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_25,
    {
        Self::get_name_for_void_void_18(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_20(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_17,
    {
        Self::get_name_for_void_void_19(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_21(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_16,
    {
        Self::get_name_for_void_void_20(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_22(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_4,
    {
        Self::get_name_for_void_void_21(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_23(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_21,
    {
        Self::get_name_for_void_void_22(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_24(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_8,
    {
        Self::get_name_for_void_void_23(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_25(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_6,
    {
        Self::get_name_for_void_void_24(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_26(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_7,
    {
        Self::get_name_for_void_void_25(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer,
    {
        Self::get_name_for_void(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_27(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_32,
    {
        Self::get_name_for_void_void_26(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_28(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_20,
    {
        Self::get_name_for_void_void_27(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_29(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_28,
    {
        Self::get_name_for_void_void_28(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_30(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_30,
    {
        Self::get_name_for_void_void_29(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_31(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_3,
    {
        Self::get_name_for_void_void_30(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_32(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_24,
    {
        Self::get_name_for_void_void_31(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_33(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_12,
    {
        Self::get_name_for_void_void_32(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_void_35(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_13,
    {
        Self::get_name_for_void_void_34(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_for(
        name_provider: *const NameProvider,
        p2: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProviderVtable)).get_human_readable_name)(name_provider),
            name_was_hidden: false,
        }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_27,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_2::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_2(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_22,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_3::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_3(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_23,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_4::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_4(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_19,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_5::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_5(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_26,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_6::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_11,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_7::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_10,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_8::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_8(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_14,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_9::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_34,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_child::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_10(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_18,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_10::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_11(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_33,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_11::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_12(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_29,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_12::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_13(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_9,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_13::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_14(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_31,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_14::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_15(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_15,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_15::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_16(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_2,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_17(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_5,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_16::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_18(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_25,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_17::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_19(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_17,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_18::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_20(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_16,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_19::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_21(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_4,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_20::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_22(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_21,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_21::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_23(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_8,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_22::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_24(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_6,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_23::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_25(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_7,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_24::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_26(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_32,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_25::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_27(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_20,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_26::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_28(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_28,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_g_ced_with_custom_weak_callback::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_29(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_30,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_27::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_30(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_3,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_28::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_31(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_24,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_29::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_32(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_12,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_30::<T>(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_34(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        T: Buffer_13,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_31::<T>(), name_was_hidden: false }
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32> NameTrait<InConstructionWithYoungRef<N>> {
    #[inline]
    pub unsafe fn get_name_void_34(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        InConstructionWithYoungRef<N>: Buffer_35,
    {
        Self::get_name_for_void_void_33(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn get_name_for_void_void_33(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName
    where
        InConstructionWithYoungRef<N>: Buffer_35,
    {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_in_construction_with_young_ref::<N>(), name_was_hidden: false }
    }
}

impl NameTrait<GCedBuffer> {
    pub unsafe fn get_name_plain_g_ced_buffer(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_25(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn get_name_cpp_gc_managed_wrapper(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_cpp_gc_managed_wrapper(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_cpp_gc_managed_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_cpp_gc_managed_wrapper(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_cpp_gc_managed_wrapper(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_cpp_gc_managed_wrapper(), name_was_hidden: false }
    }
}

impl NameTrait<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn get_name_embedder_data_slot_wrapper(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_embedder_data_slot_wrapper(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_embedder_data_slot_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_embedder_data_slot_wrapper(
            p0,
            HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1),
        )
    }

    #[inline]
    pub unsafe fn get_name_for_void_embedder_data_slot_wrapper(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_embedder_data_slot_wrapper(), name_was_hidden: false }
    }
}

impl NameTrait<ExternalStringResourceWrapper> {
    pub unsafe fn get_name_plain_external_string_resource_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_23(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<MicrotaskQueue> {
    pub unsafe fn get_name_plain_microtask_queue(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<WasmMemoryMapDescriptor> {
    pub unsafe fn get_name_plain_wasm_memory_map_descriptor(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<ChannelWrapper> {
    pub unsafe fn get_name_plain_channel_wrapper(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TaskInfo> {
    pub unsafe fn get_name_plain_task_info(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CommandLineAPIData> {
    pub unsafe fn get_name_plain_command_line_api_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_23(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<CommandLineAPIScopeData> {
    pub unsafe fn get_name_plain_command_line_api_scope_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<V8Console> {
    #[inline]
    pub unsafe fn get_name_v8_console(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_v8_console(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_v8_console(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_v8_console(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_v8_console(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename_v8_console(), name_was_hidden: false }
    }
}
