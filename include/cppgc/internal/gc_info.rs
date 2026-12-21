// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, NameTrait};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::Visitor;
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{CommandLineAPIData, CommandLineAPIScopeData, TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::include::cppgc::internal::gc_info;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::include::cppgc::internal::gc_info::GC_INFO_MANAGED_WRAPPABLE_VALUE;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::internal::gc_info::{
    GC_INFO_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF, GC_INFO_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER,
    GC_INFO_TEST_GARBAGED_COLLECTED_DATA,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::GCedWithCppHeapExternalJSRef;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::internal::gc_info::{
    GC_INFO_HOLDER, GC_INFO_LARGE_OBJECT, GC_INFO_TINY_OBJECT, GC_INFO_TREE_NODE,
};
#[cfg(feature = "samples")]
use crate::samples::copies::include::cppgc::internal::gc_info::GC_INFO;
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::gc_info::{
    GC_INFO_ALIGNED_CUSTOM_PADDING, GC_INFO_ALLOCATING_FINALIZER, GC_INFO_BASE_WITHOUT_NAME,
    GC_INFO_BASE_WITH_VIRTUAL_DESTRUCTOR, GC_INFO_BASIC_TYPE, GC_INFO_CALLBACK_IN_CTOR,
    GC_INFO_CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST,
    GC_INFO_CHECK_OBJECT_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST, GC_INFO_CHILD, GC_INFO_CHILD_2,
    GC_INFO_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR, GC_INFO_CLASS_WITH_NAME, GC_INFO_CLONER, GC_INFO_COMPACTABLE_G_CED,
    GC_INFO_COMPACTABLE_G_CED_2, GC_INFO_COMPACTABLE_G_CED_3, GC_INFO_COMPACTABLE_HOLDER, GC_INFO_COMPACTABLE_HOLDER_2,
    GC_INFO_COMPACTABLE_HOLDER_3, GC_INFO_COMPACTABLE_HOLDER_4, GC_INFO_CONCURRENTLY_TRACEABLE,
    GC_INFO_CONCURRENTLY_TRACEABLE_G_CED_HOLDER, GC_INFO_CONSOLE_IMPL, GC_INFO_CUSTOM_G_CED1, GC_INFO_CUSTOM_G_CED2,
    GC_INFO_CUSTOM_G_CED_FINAL1, GC_INFO_CUSTOM_G_CED_FINAL2, GC_INFO_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT,
    GC_INFO_CUSTOM_PADDING, GC_INFO_DEFAULT_COMPACTABLE_G_CED, GC_INFO_DERIVED_G_CED, GC_INFO_DERIVED_G_CED_2,
    GC_INFO_DESTRUCTION_COUNTER, GC_INFO_DOUBLE_WORD_ALIGNED, GC_INFO_DUMMY_WRAPPABLE, GC_INFO_DYNAMICALLY_SIZED,
    GC_INFO_DYNAMICALLY_SIZED_OBJECT, GC_INFO_EPHEMERON_CONTAINER, GC_INFO_EPHEMERON_CONTAINER_BACKING,
    GC_INFO_EPHEMERON_HOLDER, GC_INFO_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK, GC_INFO_EPHEMERON_HOLDER_WITH_MIXINS,
    GC_INFO_EPHEMERON_KEY, GC_INFO_EPHEMERON_VALUE, GC_INFO_EXPECT_ATOMIC_PAUSE, GC_INFO_EXTERNAL_DATA,
    GC_INFO_EXTERNAL_DATA_WITH_JS_REF, GC_INFO_FOO, GC_INFO_GC_IN_DESTRUCTOR, GC_INFO_G_CED, GC_INFO_G_CED_10,
    GC_INFO_G_CED_11, GC_INFO_G_CED_12, GC_INFO_G_CED_13, GC_INFO_G_CED_14, GC_INFO_G_CED_15, GC_INFO_G_CED_16,
    GC_INFO_G_CED_17, GC_INFO_G_CED_18, GC_INFO_G_CED_19, GC_INFO_G_CED_2, GC_INFO_G_CED_20, GC_INFO_G_CED_21,
    GC_INFO_G_CED_22, GC_INFO_G_CED_23, GC_INFO_G_CED_24, GC_INFO_G_CED_25, GC_INFO_G_CED_26, GC_INFO_G_CED_27,
    GC_INFO_G_CED_28, GC_INFO_G_CED_29, GC_INFO_G_CED_3, GC_INFO_G_CED_30, GC_INFO_G_CED_31, GC_INFO_G_CED_32,
    GC_INFO_G_CED_33, GC_INFO_G_CED_34, GC_INFO_G_CED_35, GC_INFO_G_CED_36, GC_INFO_G_CED_37, GC_INFO_G_CED_38,
    GC_INFO_G_CED_39, GC_INFO_G_CED_4, GC_INFO_G_CED_40, GC_INFO_G_CED_5, GC_INFO_G_CED_6, GC_INFO_G_CED_7,
    GC_INFO_G_CED_8, GC_INFO_G_CED_9, GC_INFO_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD, GC_INFO_G_CED_G_CED_HOLDER,
    GC_INFO_G_CED_INHERITED, GC_INFO_G_CED_MIXIN_APPLICATION, GC_INFO_G_CED_WITH_CALLBACK,
    GC_INFO_G_CED_WITH_CALLBACK_2, GC_INFO_G_CED_WITH_CALLBACK_3, GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD,
    GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD_HOLDER, GC_INFO_G_CED_WITH_CALLBACK_G_CED_HOLDER,
    GC_INFO_G_CED_WITH_COMPOSITE, GC_INFO_G_CED_WITH_COMPOSITE_WITH_VTABLE, GC_INFO_G_CED_WITH_CONST_WEAK_MEMBER,
    GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK, GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK_2, GC_INFO_G_CED_WITH_DESTRUCTOR,
    GC_INFO_G_CED_WITH_DYNAMIC_NAME, GC_INFO_G_CED_WITH_FINALIZER, GC_INFO_G_CED_WITH_HEAP_REF,
    GC_INFO_G_CED_WITH_INLINED_ARRAY, GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK,
    GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER, GC_INFO_G_CED_WITH_JS_REF, GC_INFO_G_CED_WITH_MEMBERS,
    GC_INFO_G_CED_WITH_MIXIN, GC_INFO_G_CED_WITH_MIXINS, GC_INFO_G_CED_WITH_MIXIN_2, GC_INFO_G_CED_WITH_MIXIN_3,
    GC_INFO_G_CED_WITH_MIXIN_4, GC_INFO_G_CED_WITH_MIXIN_5, GC_INFO_G_CED_WITH_MIXIN_6,
    GC_INFO_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK, GC_INFO_G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK,
    GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE, GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE,
    GC_INFO_G_CED_WITH_MULTIPLE_MEMBER, GC_INFO_G_CED_WITH_MULTIPLE_MEMBER_2,
    GC_INFO_G_CED_WITH_POST_CONSTRUCTION_CALLBACK, GC_INFO_G_CED_WITH_TRACED_REFERENCE, GC_INFO_G_CED_WITH_WEAK_MEMBER,
    GC_INFO_HEAP_ALLOCATED_ARRAY, GC_INFO_HOLDER_2, GC_INFO_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE,
    GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF, GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF_2, GC_INFO_KEY_WITH_CALLBACK,
    GC_INFO_LARGE_DOUBLE_WORD_ALIGNED, GC_INFO_LARGE_FINALIZABLE, GC_INFO_LARGE_G_CED_WITH_INLINED_ARRAY,
    GC_INFO_LARGE_NON_FINALIZABLE, GC_INFO_LARGE_NORMAL_OBJECT, GC_INFO_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY,
    GC_INFO_LARGE_OBJECT_GC_DURING_CTOR, GC_INFO_LARGE_SAMPLED_OBJECT, GC_INFO_LARGE_SIMPLE_G_CED, GC_INFO_LINKED_NODE,
    GC_INFO_MIXIN, GC_INFO_MIXIN_INSTANCE_WITHOUT_TRACE, GC_INFO_MOVABLE_SAMPLED_G_CED, GC_INFO_MOVABLE_SAMPLED_HOLDER,
    GC_INFO_MUTATING_PREFINALIZER, GC_INFO_NESTED_IN_CONSTRUCTION_WITH_YOUNG_REF, GC_INFO_NON_TRACEABLE_G_CED,
    GC_INFO_NORMAL_FINALIZABLE, GC_INFO_NORMAL_NON_FINALIZABLE, GC_INFO_NOT_COMPACTABLE_G_CED,
    GC_INFO_NOT_CONCURRENTLY_TRACEABLE, GC_INFO_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER, GC_INFO_NO_NAME,
    GC_INFO_OBJECT_WITH_EPHEMERON_PAIR, GC_INFO_OTHER_BASIC_TYPE, GC_INFO_OTHER_NO_NAME,
    GC_INFO_PARENT_WITH_MIXIN_POINTER, GC_INFO_POINTS_BACK, GC_INFO_REGULAR_G_CED, GC_INFO_RESETTING_PRE_FINALIZER,
    GC_INFO_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT, GC_INFO_SAMPLED_OBJECT, GC_INFO_SIMPLE_G_CED, GC_INFO_SIMPLE_OBJECT,
    GC_INFO_SMALL_G_CED_WITH_INLINED_ARRAY, GC_INFO_SMALL_SIMPLE_G_CED, GC_INFO_SUB_CLASS, GC_INFO_SUB_DATA,
    GC_INFO_SUPER_CLASS, GC_INFO_TRACEABLE_G_CED, GC_INFO_TRACE_COUNTER, GC_INFO_WEAK_TABLE_BACKING,
    GC_INFO_WEAK_TABLE_HOLDER, GC_INFO_WRAPPABLE, GC_INFO_WRAPPABLE_2, GC_INFO_WRAPPED_CONTEXT, GC_INFO_WRAPPED_DATA,
    GC_INFO_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    allocation_unittest, compactor_unittest, concurrent_marking_unittest, cross_thread_persistent_unittest,
    ephemeron_pair_unittest, garbage_collected_unittest, heap_registry_unittest, heap_statistics_collector_unittest,
    heap_unittest, liveness_broker_unittest, marker_unittest, marking_verifier_unittest, marking_visitor_unittest,
    member_unittest, minor_gc_unittest, object_size_trait_unittest, persistent_family_unittest, prefinalizer_unittest,
    sweeper_unittest, testing_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding, CallbackInCtor, CustomPadding, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeNormalObject, LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed,
    MovableSampledHolder, SampledObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, GCedWithMixin, Mixin, NotConcurrentlyTraceable,
    WeakTableBacking, WeakTableHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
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
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{GCedWithCallbackAndChild, Holder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithInlinedArray, InConstructionWithYoungRef, Large, NestedInConstructionWithYoungRef, SimpleGCed,
    Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, DestructionCounter, TraceCounter};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithCustomWeakCallback,
    GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
    MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{Child, ParentWithMixinPointer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue, ExternalData,
    ExternalDataWithJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference, GCedWithWeakMember,
    WrappedContext,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData, WrappedWithConservativeGCInCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::finalizer_trait::FinalizerTrait;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

pub const MAX_GC_INFO_INDEX: u16 = 1 << 14;

pub static MAX_GC_INFO_INDEX_STATIC: rt::Const<u16> = rt::Const::new(MAX_GC_INFO_INDEX);

pub const MIN_GC_INFO_INDEX: u16 = 1;

pub static MIN_GC_INFO_INDEX_STATIC: rt::Const<u16> = rt::Const::new(MIN_GC_INFO_INDEX);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfo {
    pub finalize: Option<unsafe fn(*mut rt::c_void)>,
    pub trace: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub name: Option<unsafe fn(*const rt::c_void, u8) -> HeapObjectName>,
    pub padding: usize,
}

#[cfg(not(feature = "libv8.so"))]
pub static START_GC_INFO_SECTION: rt::InSection<[GCInfo; 0]> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 0);

#[cfg(not(feature = "libv8.so"))]
pub static STOP_GC_INFO_SECTION: rt::InSection<[GCInfo; 0]> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 212);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTableSection {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl GCInfoTableSection {
    #[inline(always)]
    pub unsafe fn index(info: Ptr<GCInfo>) -> u16 {
        rt::ptr_diff(info, START_GC_INFO_SECTION.p().cast::<GCInfo>()).wrapping_add(1) as u16
    }

    #[inline(always)]
    pub unsafe fn gc_info_from_index(index: u16) -> Ptr<GCInfo> {
        START_GC_INFO_SECTION.p().cast::<GCInfo>().offset((index as i32 - 1) as isize)
    }
}

/// Trait determines how the garbage collector treats objects wrt. to traversing,
/// finalization, and naming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> GCInfoTrait<T> {
    #[inline(always)]
    pub unsafe fn index() -> u16
    where
        Self: GcInfo,
    {
        GCInfoTableSection::index(<Self as GcInfo>::value().p())
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait GcInfo: Sized {
    unsafe fn value() -> &'static rt::InSection<GCInfo>;
}

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_G_CED_BUFFER: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 179);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_CPP_GC_MANAGED_WRAPPER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 195);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_EMBEDDER_DATA_SLOT_WRAPPER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 197);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_EXTERNAL_STRING_RESOURCE_WRAPPER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 202);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_MICROTASK_QUEUE: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 204);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_WASM_MEMORY_MAP_DESCRIPTOR: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 206);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_CHANNEL_WRAPPER: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 207);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_TASK_INFO: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 208);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_COMMAND_LINE_API_DATA: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 209);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_COMMAND_LINE_API_SCOPE_DATA: rt::InSection<GCInfo> =
    rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 210);

#[cfg(not(feature = "libv8.so"))]
pub static GC_INFO_V8_CONSOLE: rt::InSection<GCInfo> = rt::InSection::new(GC_INFO_MANAGED_GLOBAL_WRAPPABLE.p(), 211);

#[cfg(not(feature = "libv8.so"))]
// All of the section `gc_info_section`.
pub static GC_INFO_MANAGED_GLOBAL_WRAPPABLE: rt::Const<[GCInfo; 212]> = rt::Const::new([
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait::<ManagedGlobalWrappable>::finalize_plain_managed_global_wrappable), trace: Some(TraceTraitBase::<ManagedGlobalWrappable>::trace_plain_managed_global_wrappable), name: Some(NameTrait::<ManagedGlobalWrappable>::get_name_plain_managed_global_wrappable), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait::<ManagedWrappableValue>::finalize_plain_managed_wrappable_value), trace: Some(TraceTraitBase::<ManagedWrappableValue>::trace_plain_managed_wrappable_value), name: Some(NameTrait::<ManagedWrappableValue>::get_name_plain_managed_wrappable_value), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TreeNode>::trace_plain_tree_node), name: Some(NameTrait::<TreeNode>::get_name_plain_tree_node), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::trace_plain_g_ced_with_cpp_heap_external_js_ref), name: Some(NameTrait::<GCedWithCppHeapExternalJSRef>::get_name_plain_g_ced_with_cpp_heap_external_js_ref), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeNormalObject>::trace_plain_large_normal_object), name: Some(NameTrait::<LargeNormalObject>::get_name_plain_large_normal_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "samples")] GCInfo { finalize: Some(FinalizerTrait::<Rope>::finalize_plain_rope), trace: Some(TraceTraitBase::<Rope>::trace_plain_rope), name: Some(NameTrait::<Rope>::get_name_plain_rope), padding: 0 }, #[cfg(not(feature = "samples"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TestGarbagedCollectedData>::trace_plain_test_garbaged_collected_data), name: Some(NameTrait::<TestGarbagedCollectedData>::get_name_plain_test_garbaged_collected_data), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: Some(FinalizerTrait::<TestArrayBufferDetachCallbackWrappedWrapper>::finalize_plain_test_array_buffer_detach_callback_wrapped_wrapper), trace: Some(TraceTraitBase::<TestArrayBufferDetachCallbackWrappedWrapper>::trace_plain_test_array_buffer_detach_callback_wrapped_wrapper), name: Some(NameTrait::<TestArrayBufferDetachCallbackWrappedWrapper>::get_name_plain_test_array_buffer_detach_callback_wrapped_wrapper), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MovableSampledGCed>::trace_plain_movable_sampled_g_ced), name: Some(NameTrait::<MovableSampledGCed>::get_name_plain_movable_sampled_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MovableSampledHolder>::trace_plain_movable_sampled_holder), name: Some(NameTrait::<MovableSampledHolder>::get_name_plain_movable_sampled_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<AlignedCustomPadding>::trace_plain_aligned_custom_padding), name: Some(NameTrait::<AlignedCustomPadding>::get_name_plain_aligned_custom_padding), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<AllocatingFinalizer>::finalize_plain_allocating_finalizer), trace: Some(TraceTraitBase::<AllocatingFinalizer>::trace_plain_allocating_finalizer), name: Some(NameTrait::<AllocatingFinalizer>::get_name_plain_allocating_finalizer), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<BaseWithVirtualDestructor>::finalize_plain_base_with_virtual_destructor), trace: Some(TraceTraitBase::<BaseWithVirtualDestructor>::trace_plain_base_with_virtual_destructor), name: Some(NameTrait::<BaseWithVirtualDestructor>::get_name_plain_base_with_virtual_destructor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<BasicType>::trace_plain_basic_type), name: Some(NameTrait::<BasicType>::get_name_plain_basic_type), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CallbackInCtor>::trace_plain_callback_in_ctor), name: Some(NameTrait::<CallbackInCtor>::get_name_plain_callback_in_ctor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::trace_plain_check_g_ced_with_mixin_in_construction_before_initializer_list), name: Some(NameTrait::<CheckGCedWithMixinInConstructionBeforeInitializerList>::get_name_plain_check_g_ced_with_mixin_in_construction_before_initializer_list), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CheckObjectInConstructionBeforeInitializerList>::trace_plain_check_object_in_construction_before_initializer_list), name: Some(NameTrait::<CheckObjectInConstructionBeforeInitializerList>::get_name_plain_check_object_in_construction_before_initializer_list), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<Child>::trace_plain_child), name: Some(NameTrait::<Child>::get_name_plain_child), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<persistent_family_unittest::Child>::trace_plain_child), name: Some(NameTrait::<persistent_family_unittest::Child>::get_name_plain_child), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ChildOfBaseWithVirtualDestructor>::finalize_plain_child_of_base_with_virtual_destructor), trace: Some(TraceTraitBase::<ChildOfBaseWithVirtualDestructor>::trace_plain_child_of_base_with_virtual_destructor), name: Some(NameTrait::<ChildOfBaseWithVirtualDestructor>::get_name_plain_child_of_base_with_virtual_destructor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ClassWithName>::finalize_plain_class_with_name), trace: Some(TraceTraitBase::<ClassWithName>::trace_plain_class_with_name), name: Some(NameTrait::<ClassWithName>::get_name_plain_class_with_name), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::finalize_plain_cloner_persistent), trace: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_persistent), name: Some(NameTrait::<Cloner>::get_name_plain_cloner_persistent), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::finalize_plain_cloner_weak_persistent), trace: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_weak_persistent), name: Some(NameTrait::<Cloner>::get_name_plain_cloner_weak_persistent), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::finalize_plain_cloner_cross_thread_persistent), trace: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_cross_thread_persistent), name: Some(NameTrait::<Cloner>::get_name_plain_cloner_cross_thread_persistent), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::finalize_plain_cloner_weak_cross_thread_persistent), trace: Some(TraceTraitBase::<Cloner>::trace_plain_cloner_weak_cross_thread_persistent), name: Some(NameTrait::<Cloner>::get_name_plain_cloner_weak_cross_thread_persistent), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CompactableGCed>::trace_plain_compactable_g_ced), name: Some(NameTrait::<CompactableGCed>::get_name_plain_compactable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<compactor_unittest::CompactableGCed>::finalize_plain_compactable_g_ced), trace: Some(TraceTraitBase::<compactor_unittest::CompactableGCed>::trace_plain_compactable_g_ced), name: Some(NameTrait::<compactor_unittest::CompactableGCed>::get_name_plain_compactable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CompactableHolder<10, 10>>::trace_plain_compactable_holder), name: Some(NameTrait::<CompactableHolder<10, 10>>::get_name_plain_compactable_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CompactableHolder<1, 1>>::trace_plain_compactable_holder), name: Some(NameTrait::<CompactableHolder<1, 1>>::get_name_plain_compactable_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CompactableHolder<3, 3>>::trace_plain_compactable_holder), name: Some(NameTrait::<CompactableHolder<3, 3>>::get_name_plain_compactable_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ConcurrentlyTraceable>::trace_plain_concurrently_traceable), name: Some(NameTrait::<ConcurrentlyTraceable>::get_name_plain_concurrently_traceable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCed1>::finalize_plain_custom_g_ced1), trace: Some(TraceTraitBase::<CustomGCed1>::trace_plain_custom_g_ced1), name: Some(NameTrait::<CustomGCed1>::get_name_plain_custom_g_ced1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCed2>::finalize_plain_custom_g_ced2), trace: Some(TraceTraitBase::<CustomGCed2>::trace_plain_custom_g_ced2), name: Some(NameTrait::<CustomGCed2>::get_name_plain_custom_g_ced2), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCedFinal1>::finalize_plain_custom_g_ced_final1), trace: Some(TraceTraitBase::<CustomGCedFinal1>::trace_plain_custom_g_ced_final1), name: Some(NameTrait::<CustomGCedFinal1>::get_name_plain_custom_g_ced_final1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCedFinal2>::finalize_plain_custom_g_ced_final2), trace: Some(TraceTraitBase::<CustomGCedFinal2>::trace_plain_custom_g_ced_final2), name: Some(NameTrait::<CustomGCedFinal2>::get_name_plain_custom_g_ced_final2), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CustomGCedWithDoubleWordAlignment>::trace_plain_custom_g_ced_with_double_word_alignment), name: Some(NameTrait::<CustomGCedWithDoubleWordAlignment>::get_name_plain_custom_g_ced_with_double_word_alignment), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CustomPadding>::trace_plain_custom_padding), name: Some(NameTrait::<CustomPadding>::get_name_plain_custom_padding), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DefaultCompactableGCed>::trace_plain_default_compactable_g_ced), name: Some(NameTrait::<DefaultCompactableGCed>::get_name_plain_default_compactable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DerivedGCed>::trace_plain_derived_g_ced), name: Some(NameTrait::<DerivedGCed>::get_name_plain_derived_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<member_unittest::DerivedGCed>::trace_plain_derived_g_ced), name: Some(NameTrait::<member_unittest::DerivedGCed>::get_name_plain_derived_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<DestructionCounter>::finalize_plain_destruction_counter), trace: Some(TraceTraitBase::<DestructionCounter>::trace_plain_destruction_counter), name: Some(NameTrait::<DestructionCounter>::get_name_plain_destruction_counter), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DoubleWordAligned>::trace_plain_double_word_aligned), name: Some(NameTrait::<DoubleWordAligned>::get_name_plain_double_word_aligned), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DynamicallySized>::trace_plain_dynamically_sized), name: Some(NameTrait::<DynamicallySized>::get_name_plain_dynamically_sized), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DynamicallySizedObject>::trace_plain_dynamically_sized_object), name: Some(NameTrait::<DynamicallySizedObject>::get_name_plain_dynamically_sized_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolder>::trace_plain_ephemeron_holder), name: Some(NameTrait::<EphemeronHolder>::get_name_plain_ephemeron_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolderForKeyWithCallback>::trace_plain_ephemeron_holder_for_key_with_callback), name: Some(NameTrait::<EphemeronHolderForKeyWithCallback>::get_name_plain_ephemeron_holder_for_key_with_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolderWithMixins>::trace_plain_ephemeron_holder_with_mixins), name: Some(NameTrait::<EphemeronHolderWithMixins>::get_name_plain_ephemeron_holder_with_mixins), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ExpectAtomicPause>::finalize_plain_expect_atomic_pause), trace: Some(TraceTraitBase::<ExpectAtomicPause>::trace_plain_expect_atomic_pause), name: Some(NameTrait::<ExpectAtomicPause>::get_name_plain_expect_atomic_pause), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<LargeFinalizable>::finalize_plain_large_finalizable), trace: Some(TraceTraitBase::<LargeFinalizable>::trace_plain_large_finalizable), name: Some(NameTrait::<LargeFinalizable>::get_name_plain_large_finalizable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<NormalFinalizable>::finalize_plain_normal_finalizable), trace: Some(TraceTraitBase::<NormalFinalizable>::trace_plain_normal_finalizable), name: Some(NameTrait::<NormalFinalizable>::get_name_plain_normal_finalizable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Foo>::finalize_plain_foo), trace: Some(TraceTraitBase::<Foo>::trace_plain_foo), name: Some(NameTrait::<Foo>::get_name_plain_foo), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCInDestructor>::finalize_plain_gc_in_destructor), trace: Some(TraceTraitBase::<GCInDestructor>::trace_plain_gc_in_destructor), name: Some(NameTrait::<GCInDestructor>::get_name_plain_gc_in_destructor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<128>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<128>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_unittest::GCed<128>>::trace_plain_g_ced), name: Some(NameTrait::<heap_unittest::GCed<128>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<128>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<128>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<128>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<131072>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<131072>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_unittest::GCed<131072>>::trace_plain_g_ced), name: Some(NameTrait::<heap_unittest::GCed<131072>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<131072>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<131072>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<131072>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<1>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<1>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_statistics_collector_unittest::GCed<1>>::trace_plain_g_ced), name: Some(NameTrait::<heap_statistics_collector_unittest::GCed<1>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_unittest::GCed<1>>::trace_plain_g_ced), name: Some(NameTrait::<heap_unittest::GCed<1>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<1>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<1>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<1>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<240>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<240>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<240>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<256>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<256>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<256>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<32>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<32>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_unittest::GCed<32>>::trace_plain_g_ced), name: Some(NameTrait::<heap_unittest::GCed<32>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<32>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<32>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<32>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_unittest::GCed<64>>::trace_plain_g_ced), name: Some(NameTrait::<heap_unittest::GCed<64>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<64>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<64>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<64>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<64>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<64>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_statistics_collector_unittest::GCed<65536>>::trace_plain_g_ced), name: Some(NameTrait::<heap_statistics_collector_unittest::GCed<65536>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<8>>::trace_plain_g_ced), name: Some(NameTrait::<GCed<8>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::GCed<8>>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<sweeper_unittest::GCed<8>>::trace_plain_g_ced), name: Some(NameTrait::<sweeper_unittest::GCed<8>>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<concurrent_marking_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<concurrent_marking_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<heap_registry_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<heap_registry_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<liveness_broker_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<liveness_broker_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<prefinalizer_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<prefinalizer_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ephemeron_pair_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<ephemeron_pair_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<testing_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<testing_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<persistent_family_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<persistent_family_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marking_visitor_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<marking_visitor_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<visitor_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<visitor_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<write_barrier_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<write_barrier_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marker_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<marker_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<member_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<member_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marking_verifier_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<marking_verifier_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<allocation_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<allocation_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<garbage_collected_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<garbage_collected_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<object_size_trait_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<object_size_trait_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<cross_thread_persistent_unittest::GCed>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<cross_thread_persistent_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<cross_thread_persistent_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedExpectSweepingOnOwningThread>::finalize_plain_g_ced_expect_sweeping_on_owning_thread), trace: Some(TraceTraitBase::<GCedExpectSweepingOnOwningThread>::trace_plain_g_ced_expect_sweeping_on_owning_thread), name: Some(NameTrait::<GCedExpectSweepingOnOwningThread>::get_name_plain_g_ced_expect_sweeping_on_owning_thread), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::trace_plain_concurrently_traceable_g_ced_holder), name: Some(NameTrait::<GCedHolder<ConcurrentlyTraceable>>::get_name_plain_concurrently_traceable_g_ced_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<concurrent_marking_unittest::GCed>>::trace_plain_g_ced_g_ced_holder), name: Some(NameTrait::<GCedHolder<concurrent_marking_unittest::GCed>>::get_name_plain_g_ced_g_ced_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<GCedWithCallback>>::trace_plain_g_ced_with_callback_g_ced_holder), name: Some(NameTrait::<GCedHolder<GCedWithCallback>>::get_name_plain_g_ced_with_callback_g_ced_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<Mixin>>::trace_plain_mixin), name: Some(NameTrait::<GCedHolder<Mixin>>::get_name_plain_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::trace_plain_not_concurrently_traceable_g_ced_holder), name: Some(NameTrait::<GCedHolder<NotConcurrentlyTraceable>>::get_name_plain_not_concurrently_traceable_g_ced_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedMixinApplication>::trace_plain_g_ced_mixin_application), name: Some(NameTrait::<GCedMixinApplication>::get_name_plain_g_ced_mixin_application), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marker_unittest::GCedWithCallback>::trace_plain_g_ced_with_callback), name: Some(NameTrait::<marker_unittest::GCedWithCallback>::get_name_plain_g_ced_with_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCallback>::trace_plain_g_ced_with_callback), name: Some(NameTrait::<GCedWithCallback>::get_name_plain_g_ced_with_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marking_verifier_unittest::GCedWithCallback>::trace_plain_g_ced_with_callback), name: Some(NameTrait::<marking_verifier_unittest::GCedWithCallback>::get_name_plain_g_ced_with_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCallbackAndChild>::trace_plain_g_ced_with_callback_and_child), name: Some(NameTrait::<GCedWithCallbackAndChild>::get_name_plain_g_ced_with_callback_and_child), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithComposite>::trace_plain_g_ced_with_composite), name: Some(NameTrait::<GCedWithComposite>::get_name_plain_g_ced_with_composite), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithCompositeWithVtable>::finalize_plain_g_ced_with_composite_with_vtable), trace: Some(TraceTraitBase::<GCedWithCompositeWithVtable>::trace_plain_g_ced_with_composite_with_vtable), name: Some(NameTrait::<GCedWithCompositeWithVtable>::get_name_plain_g_ced_with_composite_with_vtable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithConstWeakMember>::trace_plain_g_ced_with_const_weak_member), name: Some(NameTrait::<GCedWithConstWeakMember>::get_name_plain_g_ced_with_const_weak_member), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCustomWeakCallback>::trace_plain_g_ced_with_custom_weak_callback), name: Some(NameTrait::<GCedWithCustomWeakCallback>::get_name_plain_g_ced_with_custom_weak_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<minor_gc_unittest::GCedWithCustomWeakCallback>::trace_plain_g_ced_with_custom_weak_callback), name: Some(NameTrait::<minor_gc_unittest::GCedWithCustomWeakCallback>::get_name_plain_g_ced_with_custom_weak_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithDestructor>::finalize_plain_g_ced_with_destructor), trace: Some(TraceTraitBase::<GCedWithDestructor>::trace_plain_g_ced_with_destructor), name: Some(NameTrait::<GCedWithDestructor>::get_name_plain_g_ced_with_destructor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithFinalizer>::finalize_plain_g_ced_with_finalizer), trace: Some(TraceTraitBase::<GCedWithFinalizer>::trace_plain_g_ced_with_finalizer), name: Some(NameTrait::<GCedWithFinalizer>::get_name_plain_g_ced_with_finalizer), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithInConstructionCallback>::trace_plain_g_ced_with_in_construction_callback), name: Some(NameTrait::<GCedWithInConstructionCallback>::get_name_plain_g_ced_with_in_construction_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithInConstructionCallbackWithMember>::finalize_plain_g_ced_with_in_construction_callback_with_member), trace: Some(TraceTraitBase::<GCedWithInConstructionCallbackWithMember>::trace_plain_g_ced_with_in_construction_callback_with_member), name: Some(NameTrait::<GCedWithInConstructionCallbackWithMember>::get_name_plain_g_ced_with_in_construction_callback_with_member), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithInlinedArray<Large>>::trace_plain_large_g_ced_with_inlined_array), name: Some(NameTrait::<GCedWithInlinedArray<Large>>::get_name_plain_large_g_ced_with_inlined_array), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithInlinedArray<Small>>::trace_plain_small_g_ced_with_inlined_array), name: Some(NameTrait::<GCedWithInlinedArray<Small>>::get_name_plain_small_g_ced_with_inlined_array), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<write_barrier_unittest::GCedWithInlinedArray>::trace_plain_g_ced_with_inlined_array), name: Some(NameTrait::<write_barrier_unittest::GCedWithInlinedArray>::get_name_plain_g_ced_with_inlined_array), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithMembers>::finalize_plain_g_ced_with_members), trace: Some(TraceTraitBase::<GCedWithMembers>::trace_plain_g_ced_with_members), name: Some(NameTrait::<GCedWithMembers>::get_name_plain_g_ced_with_members), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<garbage_collected_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<garbage_collected_unittest::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<trace_perf::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<trace_perf::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<prefinalizer_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<prefinalizer_unittest::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ephemeron_pair_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<ephemeron_pair_unittest::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marking_visitor_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<marking_visitor_unittest::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<object_size_trait_unittest::GCedWithMixin>::trace_plain_g_ced_with_mixin), name: Some(NameTrait::<object_size_trait_unittest::GCedWithMixin>::get_name_plain_g_ced_with_mixin), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixinWithInConstructionCallback>::trace_plain_g_ced_with_mixin_with_in_construction_callback), name: Some(NameTrait::<GCedWithMixinWithInConstructionCallback>::get_name_plain_g_ced_with_mixin_with_in_construction_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixinWithPostConstructionCallback>::trace_plain_g_ced_with_mixin_with_post_construction_callback), name: Some(NameTrait::<GCedWithMixinWithPostConstructionCallback>::get_name_plain_g_ced_with_mixin_with_post_construction_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixins>::trace_plain_g_ced_with_mixins), name: Some(NameTrait::<GCedWithMixins>::get_name_plain_g_ced_with_mixins), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleComposite>::trace_plain_g_ced_with_multiple_composite), name: Some(NameTrait::<GCedWithMultipleComposite>::get_name_plain_g_ced_with_multiple_composite), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithMultipleCompositeUninitializedVtable>::finalize_plain_g_ced_with_multiple_composite_uninitialized_vtable), trace: Some(TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::trace_plain_g_ced_with_multiple_composite_uninitialized_vtable), name: Some(NameTrait::<GCedWithMultipleCompositeUninitializedVtable>::get_name_plain_g_ced_with_multiple_composite_uninitialized_vtable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::trace_plain_g_ced_with_multiple_member), name: Some(NameTrait::<GCedWithMultipleMember<CompressedPointer>>::get_name_plain_g_ced_with_multiple_member), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::trace_plain_g_ced_with_multiple_member), name: Some(NameTrait::<GCedWithMultipleMember<RawPointer>>::get_name_plain_g_ced_with_multiple_member), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithPostConstructionCallback>::trace_plain_g_ced_with_post_construction_callback), name: Some(NameTrait::<GCedWithPostConstructionCallback>::get_name_plain_g_ced_with_post_construction_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<HeapAllocatedArray>::trace_plain_heap_allocated_array), name: Some(NameTrait::<HeapAllocatedArray>::get_name_plain_heap_allocated_array), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<Holder>::trace_plain_g_ced_with_callback_and_child_holder), name: Some(NameTrait::<Holder>::get_name_plain_g_ced_with_callback_and_child_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<trace_perf::Holder>::trace_plain_holder), name: Some(NameTrait::<trace_perf::Holder>::get_name_plain_holder), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<marker_unittest::Holder>::trace_plain_holder), name: Some(NameTrait::<marker_unittest::Holder>::get_name_plain_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<sweeper_unittest::Holder>::finalize_plain_holder), trace: Some(TraceTraitBase::<sweeper_unittest::Holder>::trace_plain_holder), name: Some(NameTrait::<sweeper_unittest::Holder>::get_name_plain_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::trace_plain_in_construction_with_young_ref_major), name: Some(NameTrait::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::get_name_plain_in_construction_with_young_ref_major), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::trace_plain_in_construction_with_young_ref_minor), name: Some(NameTrait::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::get_name_plain_in_construction_with_young_ref_minor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<KeyWithCallback>::trace_plain_key_with_callback), name: Some(NameTrait::<KeyWithCallback>::get_name_plain_key_with_callback), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeDoubleWordAligned>::trace_plain_large_double_word_aligned), name: Some(NameTrait::<LargeDoubleWordAligned>::get_name_plain_large_double_word_aligned), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeObject>::trace_plain_large_object), name: Some(NameTrait::<LargeObject>::get_name_plain_large_object), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<LargeObjectCheckingPayloadForZeroMemory>::finalize_plain_large_object_checking_payload_for_zero_memory), trace: Some(TraceTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::trace_plain_large_object_checking_payload_for_zero_memory), name: Some(NameTrait::<LargeObjectCheckingPayloadForZeroMemory>::get_name_plain_large_object_checking_payload_for_zero_memory), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeObjectGCDuringCtor>::trace_plain_large_object_gc_during_ctor), name: Some(NameTrait::<LargeObjectGCDuringCtor>::get_name_plain_large_object_gc_during_ctor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeSampledObject>::trace_plain_large_sampled_object), name: Some(NameTrait::<LargeSampledObject>::get_name_plain_large_sampled_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LinkedNode>::trace_plain_linked_node), name: Some(NameTrait::<LinkedNode>::get_name_plain_linked_node), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MixinInstanceWithoutTrace>::trace_plain_mixin_instance_without_trace), name: Some(NameTrait::<MixinInstanceWithoutTrace>::get_name_plain_mixin_instance_without_trace), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MutatingPrefinalizer>::trace_plain_mutating_prefinalizer), name: Some(NameTrait::<MutatingPrefinalizer>::get_name_plain_mutating_prefinalizer), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NestedInConstructionWithYoungRef>::trace_plain_nested_in_construction_with_young_ref), name: Some(NameTrait::<NestedInConstructionWithYoungRef>::get_name_plain_nested_in_construction_with_young_ref), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NoName>::trace_plain_no_name), name: Some(NameTrait::<NoName>::get_name_plain_no_name), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeNonFinalizable>::trace_plain_large_non_finalizable), name: Some(NameTrait::<LargeNonFinalizable>::get_name_plain_large_non_finalizable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NormalNonFinalizable>::trace_plain_normal_non_finalizable), name: Some(NameTrait::<NormalNonFinalizable>::get_name_plain_normal_non_finalizable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NonTraceableGCed>::trace_plain_non_traceable_g_ced), name: Some(NameTrait::<NonTraceableGCed>::get_name_plain_non_traceable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NotCompactableGCed>::trace_plain_not_compactable_g_ced), name: Some(NameTrait::<NotCompactableGCed>::get_name_plain_not_compactable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NotConcurrentlyTraceable>::trace_plain_not_concurrently_traceable), name: Some(NameTrait::<NotConcurrentlyTraceable>::get_name_plain_not_concurrently_traceable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ObjectWithEphemeronPair>::trace_plain_object_with_ephemeron_pair), name: Some(NameTrait::<ObjectWithEphemeronPair>::get_name_plain_object_with_ephemeron_pair), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<OtherBasicType>::trace_plain_other_basic_type), name: Some(NameTrait::<OtherBasicType>::get_name_plain_other_basic_type), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<OtherNoName>::trace_plain_other_no_name), name: Some(NameTrait::<OtherNoName>::get_name_plain_other_no_name), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ParentWithMixinPointer>::trace_plain_parent_with_mixin_pointer), name: Some(NameTrait::<ParentWithMixinPointer>::get_name_plain_parent_with_mixin_pointer), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<PointsBack>::finalize_plain_points_back), trace: Some(TraceTraitBase::<PointsBack>::trace_plain_points_back), name: Some(NameTrait::<PointsBack>::get_name_plain_points_back), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<RegularGCed>::trace_plain_regular_g_ced), name: Some(NameTrait::<RegularGCed>::get_name_plain_regular_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<SampledObject>::trace_plain_sampled_object), name: Some(NameTrait::<SampledObject>::get_name_plain_sampled_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Large>::finalize_plain_large), trace: Some(TraceTraitBase::<Large>::trace_plain_large_simple_g_ced), name: Some(NameTrait::<Large>::get_name_plain_large_simple_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SimpleGCed<16>>::finalize_plain_simple_g_ced), trace: Some(TraceTraitBase::<SimpleGCed<16>>::trace_plain_simple_g_ced), name: Some(NameTrait::<SimpleGCed<16>>::get_name_plain_simple_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Small>::finalize_plain_small), trace: Some(TraceTraitBase::<Small>::trace_plain_small_simple_g_ced), name: Some(NameTrait::<Small>::get_name_plain_small_simple_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<SimpleObject>::trace_plain_simple_object), name: Some(NameTrait::<SimpleObject>::get_name_plain_simple_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SubClass>::finalize_plain_sub_class), trace: Some(TraceTraitBase::<SubClass>::trace_plain_sub_class), name: Some(NameTrait::<SubClass>::get_name_plain_sub_class), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SubData>::finalize_plain_sub_data), trace: Some(TraceTraitBase::<SubData>::trace_plain_sub_data), name: Some(NameTrait::<SubData>::get_name_plain_sub_data), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SuperClass>::finalize_plain_super_class), trace: Some(TraceTraitBase::<SuperClass>::trace_plain_super_class), name: Some(NameTrait::<SuperClass>::get_name_plain_super_class), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TinyObject>::trace_plain_tiny_object), name: Some(NameTrait::<TinyObject>::get_name_plain_tiny_object), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TraceCounter>::trace_plain_trace_counter), name: Some(NameTrait::<TraceCounter>::get_name_plain_trace_counter), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TraceableGCed>::trace_plain_traceable_g_ced), name: Some(NameTrait::<TraceableGCed>::get_name_plain_traceable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WeakTableBacking>::trace_plain_weak_table_backing), name: Some(NameTrait::<WeakTableBacking>::get_name_plain_weak_table_backing), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WeakTableHolder>::trace_plain_weak_table_holder), name: Some(NameTrait::<WeakTableHolder>::get_name_plain_weak_table_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedInherited>::trace_plain_g_ced_inherited), name: Some(NameTrait::<GCedInherited>::get_name_plain_g_ced_inherited), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ConsoleImpl>::finalize_plain_console_impl), trace: Some(TraceTraitBase::<ConsoleImpl>::trace_plain_console_impl), name: Some(NameTrait::<ConsoleImpl>::get_name_plain_console_impl), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "shell")] GCInfo { finalize: Some(FinalizerTrait::<D8Console>::finalize_plain_d8_console), trace: Some(TraceTraitBase::<D8Console>::trace_plain_d8_console), name: Some(NameTrait::<D8Console>::get_name_plain_d8_console), padding: 0 }, #[cfg(not(feature = "shell"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<BaseWithoutName>::trace_plain_base_without_name), name: Some(NameTrait::<BaseWithoutName>::get_name_plain_base_without_name), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ExternalData>::trace_plain_external_data), name: Some(NameTrait::<ExternalData>::get_name_plain_external_data), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ExternalDataWithJSRef>::trace_plain_external_data_with_js_ref), name: Some(NameTrait::<ExternalDataWithJSRef>::get_name_plain_external_data_with_js_ref), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<unified_heap_snapshot_unittest::GCed>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<unified_heap_snapshot_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<unified_heap_unittest::GCed>::finalize_plain_g_ced), trace: Some(TraceTraitBase::<unified_heap_unittest::GCed>::trace_plain_g_ced), name: Some(NameTrait::<unified_heap_unittest::GCed>::get_name_plain_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedBuffer>::trace_plain_g_ced_buffer), name: Some(NameTrait::<GCedBuffer>::get_name_plain_g_ced_buffer), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::trace_plain_g_ced_with_cpp_heap_external_js_ref), name: Some(NameTrait::<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::get_name_plain_g_ced_with_cpp_heap_external_js_ref), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithDynamicName>::finalize_plain_g_ced_with_dynamic_name), trace: Some(TraceTraitBase::<GCedWithDynamicName>::trace_plain_g_ced_with_dynamic_name), name: Some(NameTrait::<GCedWithDynamicName>::get_name_plain_g_ced_with_dynamic_name), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithHeapRef>::trace_plain_g_ced_with_heap_ref), name: Some(NameTrait::<GCedWithHeapRef>::get_name_plain_g_ced_with_heap_ref), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithJSRef>::trace_plain_g_ced_with_js_ref), name: Some(NameTrait::<GCedWithJSRef>::get_name_plain_g_ced_with_js_ref), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithTracedReference>::trace_plain_g_ced_with_traced_reference), name: Some(NameTrait::<GCedWithTracedReference>::get_name_plain_g_ced_with_traced_reference), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionObjectReferringToGlobalHandle>::trace_plain_in_construction_object_referring_to_global_handle), name: Some(NameTrait::<InConstructionObjectReferringToGlobalHandle>::get_name_plain_in_construction_object_referring_to_global_handle), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ResetReferenceInDestructorObject>::finalize_plain_reset_reference_in_destructor_object), trace: Some(TraceTraitBase::<ResetReferenceInDestructorObject>::trace_plain_reset_reference_in_destructor_object), name: Some(NameTrait::<ResetReferenceInDestructorObject>::get_name_plain_reset_reference_in_destructor_object), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ResettingPreFinalizer>::trace_plain_resetting_pre_finalizer), name: Some(NameTrait::<ResettingPreFinalizer>::get_name_plain_resetting_pre_finalizer), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Wrappable>::finalize_plain_wrappable), trace: Some(TraceTraitBase::<Wrappable>::trace_plain_wrappable), name: Some(NameTrait::<Wrappable>::get_name_plain_wrappable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<young_unified_heap_unittest::Wrappable>::finalize_plain_wrappable), trace: Some(TraceTraitBase::<young_unified_heap_unittest::Wrappable>::trace_plain_wrappable), name: Some(NameTrait::<young_unified_heap_unittest::Wrappable>::get_name_plain_wrappable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<WrappedContext>::finalize_plain_wrapped_context), trace: Some(TraceTraitBase::<WrappedContext>::trace_plain_wrapped_context), name: Some(NameTrait::<WrappedContext>::get_name_plain_wrapped_context), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WrappedData>::trace_plain_wrapped_data), name: Some(NameTrait::<WrappedData>::get_name_plain_wrapped_data), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WrappedWithConservativeGCInCtor>::trace_plain_wrapped_with_conservative_gc_in_ctor), name: Some(NameTrait::<WrappedWithConservativeGCInCtor>::get_name_plain_wrapped_with_conservative_gc_in_ctor), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<unified_heap_snapshot_unittest::CompactableGCed>::finalize_plain_compactable_g_ced), trace: Some(TraceTraitBase::<unified_heap_snapshot_unittest::CompactableGCed>::trace_plain_compactable_g_ced), name: Some(NameTrait::<unified_heap_snapshot_unittest::CompactableGCed>::get_name_plain_compactable_g_ced), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<unified_heap_snapshot_unittest::CompactableHolder>::trace_plain_compactable_holder), name: Some(NameTrait::<unified_heap_snapshot_unittest::CompactableHolder>::get_name_plain_compactable_holder), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<CppGCManagedWrapper>::finalize_plain_cpp_gc_managed_wrapper), trace: Some(TraceTraitBase::<CppGCManagedWrapper>::trace_plain_cpp_gc_managed_wrapper), name: Some(NameTrait::<CppGCManagedWrapper>::get_name_plain_cpp_gc_managed_wrapper), padding: 0 },
    #[cfg(feature = "testing")] GCInfo { finalize: Some(FinalizerTrait::<DevToolsSession>::finalize_plain_dev_tools_session), trace: Some(TraceTraitBase::<DevToolsSession>::trace_plain_dev_tools_session), name: Some(NameTrait::<DevToolsSession>::get_name_plain_dev_tools_session), padding: 0 }, #[cfg(not(feature = "testing"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<EmbedderDataSlotWrapper>::trace_plain_embedder_data_slot_wrapper), name: Some(NameTrait::<EmbedderDataSlotWrapper>::get_name_plain_embedder_data_slot_wrapper), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronContainer>::trace_plain_ephemeron_container), name: Some(NameTrait::<EphemeronContainer>::get_name_plain_ephemeron_container), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronContainerBacking>::trace_plain_ephemeron_container_backing), name: Some(NameTrait::<EphemeronContainerBacking>::get_name_plain_ephemeron_container_backing), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronKey>::trace_plain_ephemeron_key), name: Some(NameTrait::<EphemeronKey>::get_name_plain_ephemeron_key), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronValue>::trace_plain_ephemeron_value), name: Some(NameTrait::<EphemeronValue>::get_name_plain_ephemeron_value), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<ExternalStringResourceWrapper>::finalize_plain_external_string_resource_wrapper), trace: Some(TraceTraitBase::<ExternalStringResourceWrapper>::trace_plain_external_string_resource_wrapper), name: Some(NameTrait::<ExternalStringResourceWrapper>::get_name_plain_external_string_resource_wrapper), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithWeakMember>::finalize_plain_g_ced_with_weak_member), trace: Some(TraceTraitBase::<GCedWithWeakMember>::trace_plain_g_ced_with_weak_member), name: Some(NameTrait::<GCedWithWeakMember>::get_name_plain_g_ced_with_weak_member), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<MicrotaskQueue>::finalize_plain_microtask_queue), trace: Some(TraceTraitBase::<MicrotaskQueue>::trace_plain_microtask_queue), name: Some(NameTrait::<MicrotaskQueue>::get_name_plain_microtask_queue), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<DummyWrappable>::finalize_plain_dummy_wrappable), trace: Some(TraceTraitBase::<DummyWrappable>::trace_plain_dummy_wrappable), name: Some(NameTrait::<DummyWrappable>::get_name_plain_dummy_wrappable), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<WasmMemoryMapDescriptor>::finalize_plain_wasm_memory_map_descriptor), trace: Some(TraceTraitBase::<WasmMemoryMapDescriptor>::trace_plain_wasm_memory_map_descriptor), name: Some(NameTrait::<WasmMemoryMapDescriptor>::get_name_plain_wasm_memory_map_descriptor), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<ChannelWrapper>::finalize_plain_channel_wrapper), trace: Some(TraceTraitBase::<ChannelWrapper>::trace_plain_channel_wrapper), name: Some(NameTrait::<ChannelWrapper>::get_name_plain_channel_wrapper), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<TaskInfo>::finalize_plain_task_info), trace: Some(TraceTraitBase::<TaskInfo>::trace_plain_task_info), name: Some(NameTrait::<TaskInfo>::get_name_plain_task_info), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<CommandLineAPIData>::trace_plain_command_line_api_data), name: Some(NameTrait::<CommandLineAPIData>::get_name_plain_command_line_api_data), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_plain_command_line_api_scope_data), name: Some(NameTrait::<CommandLineAPIScopeData>::get_name_plain_command_line_api_scope_data), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<V8Console>::finalize_plain_v8_console), trace: Some(TraceTraitBase::<V8Console>::trace_plain_v8_console), name: Some(NameTrait::<V8Console>::get_name_plain_v8_console), padding: 0 },
]);

#[cfg(feature = "benchmarks")]
rt::forward!(GCInfoTrait<ManagedGlobalWrappable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &gc_info::GC_INFO_MANAGED_GLOBAL_WRAPPABLE);
#[cfg(feature = "benchmarks")]
rt::forward!(GCInfoTrait<ManagedWrappableValue> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MANAGED_WRAPPABLE_VALUE);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(GCInfoTrait<TreeNode> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TREE_NODE);
#[cfg(feature = "cctest")]
rt::forward!(GCInfoTrait<GCedWithCppHeapExternalJSRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeNormalObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_NORMAL_OBJECT);
#[cfg(feature = "samples")]
rt::forward!(GCInfoTrait<Rope> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO);
#[cfg(feature = "cctest")]
rt::forward!(GCInfoTrait<TestGarbagedCollectedData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TEST_GARBAGED_COLLECTED_DATA);
#[cfg(feature = "cctest")]
rt::forward!(GCInfoTrait<TestArrayBufferDetachCallbackWrappedWrapper> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<MovableSampledGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MOVABLE_SAMPLED_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<MovableSampledHolder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MOVABLE_SAMPLED_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<AlignedCustomPadding> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_ALIGNED_CUSTOM_PADDING);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<AllocatingFinalizer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_ALLOCATING_FINALIZER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<BaseWithVirtualDestructor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_BASE_WITH_VIRTUAL_DESTRUCTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<BasicType> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_BASIC_TYPE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CallbackInCtor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CALLBACK_IN_CTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHECK_G_CED_WITH_MIXIN_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CheckObjectInConstructionBeforeInitializerList> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHECK_OBJECT_IN_CONSTRUCTION_BEFORE_INITIALIZER_LIST);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<persistent_family_unittest::Child> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHILD);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Child> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHILD_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ChildOfBaseWithVirtualDestructor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHILD_OF_BASE_WITH_VIRTUAL_DESTRUCTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ClassWithName> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CLASS_WITH_NAME);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Cloner> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CLONER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CompactableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<compactor_unittest::CompactableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_G_CED_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CompactableHolder<10, 10>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CompactableHolder<1, 1>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_HOLDER_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CompactableHolder<3, 3>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_HOLDER_3);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ConcurrentlyTraceable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CONCURRENTLY_TRACEABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomGCed1> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_G_CED1);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomGCed2> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_G_CED2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomGCedFinal1> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_G_CED_FINAL1);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomGCedFinal2> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_G_CED_FINAL2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomGCedWithDoubleWordAlignment> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_G_CED_WITH_DOUBLE_WORD_ALIGNMENT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<CustomPadding> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CUSTOM_PADDING);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DefaultCompactableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DEFAULT_COMPACTABLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DerivedGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DERIVED_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<member_unittest::DerivedGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DERIVED_G_CED_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DestructionCounter> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DESTRUCTION_COUNTER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DoubleWordAligned> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DOUBLE_WORD_ALIGNED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DynamicallySized> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DYNAMICALLY_SIZED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DynamicallySizedObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DYNAMICALLY_SIZED_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronHolder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronHolderForKeyWithCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_HOLDER_FOR_KEY_WITH_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronHolderWithMixins> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_HOLDER_WITH_MIXINS);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ExpectAtomicPause> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EXPECT_ATOMIC_PAUSE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeFinalizable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_FINALIZABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NormalFinalizable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NORMAL_FINALIZABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Foo> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_FOO);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCInDestructor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_GC_IN_DESTRUCTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<128>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<128>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_unittest::GCed<128>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_3);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<131072>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_4);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_unittest::GCed<131072>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_5);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<131072>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_6);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_statistics_collector_unittest::GCed<1>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_7);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<1>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_8);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_unittest::GCed<1>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_9);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<1>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_10);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<240>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_11);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<256>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_12);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_unittest::GCed<32>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_13);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<32>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_14);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<32>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_15);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<64>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_16);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<64>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_17);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_unittest::GCed<64>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_18);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_statistics_collector_unittest::GCed<65536>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_19);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::GCed<8>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_20);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCed<8>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_21);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<cross_thread_persistent_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_22);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<liveness_broker_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_23);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<concurrent_marking_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_24);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<garbage_collected_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_25);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ephemeron_pair_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_26);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<persistent_family_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_27);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marking_verifier_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_28);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<prefinalizer_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_29);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<object_size_trait_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_30);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<visitor_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_31);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marker_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_32);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<member_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_33);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marking_visitor_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_34);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<allocation_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_35);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<write_barrier_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_36);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<heap_registry_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_37);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<testing_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_38);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedExpectSweepingOnOwningThread> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_EXPECT_SWEEPING_ON_OWNING_THREAD);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedHolder<ConcurrentlyTraceable>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CONCURRENTLY_TRACEABLE_G_CED_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedHolder<concurrent_marking_unittest::GCed>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_G_CED_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedHolder<GCedWithCallback>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK_G_CED_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedHolder<Mixin>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MIXIN);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedHolder<NotConcurrentlyTraceable>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NOT_CONCURRENTLY_TRACEABLE_G_CED_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedMixinApplication> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_MIXIN_APPLICATION);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marker_unittest::GCedWithCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marking_verifier_unittest::GCedWithCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK_3);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithCallbackAndChild> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithComposite> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_COMPOSITE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithCompositeWithVtable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_COMPOSITE_WITH_VTABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithConstWeakMember> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CONST_WEAK_MEMBER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<minor_gc_unittest::GCedWithCustomWeakCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithCustomWeakCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CUSTOM_WEAK_CALLBACK_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithDestructor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_DESTRUCTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithFinalizer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_FINALIZER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithInConstructionCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithInConstructionCallbackWithMember> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_IN_CONSTRUCTION_CALLBACK_WITH_MEMBER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithInlinedArray<Large>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_G_CED_WITH_INLINED_ARRAY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithInlinedArray<Small>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SMALL_G_CED_WITH_INLINED_ARRAY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<write_barrier_unittest::GCedWithInlinedArray> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_INLINED_ARRAY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMembers> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MEMBERS);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ephemeron_pair_unittest::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(GCInfoTrait<trace_perf::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::internal::gc_info::GC_INFO_G_CED_WITH_MIXIN);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<garbage_collected_unittest::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_3);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marking_visitor_unittest::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_4);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<object_size_trait_unittest::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_5);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<prefinalizer_unittest::GCedWithMixin> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_6);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMixinWithInConstructionCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_WITH_IN_CONSTRUCTION_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMixinWithPostConstructionCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXIN_WITH_POST_CONSTRUCTION_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMixins> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MIXINS);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMultipleComposite> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMultipleCompositeUninitializedVtable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MULTIPLE_COMPOSITE_UNINITIALIZED_VTABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMultipleMember<CompressedPointer>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MULTIPLE_MEMBER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithMultipleMember<RawPointer>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_MULTIPLE_MEMBER_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithPostConstructionCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_POST_CONSTRUCTION_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<HeapAllocatedArray> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_HEAP_ALLOCATED_ARRAY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Holder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_CALLBACK_AND_CHILD_HOLDER);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(GCInfoTrait<trace_perf::Holder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<sweeper_unittest::Holder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &crate::test_::unittests::copies::include::cppgc::internal::gc_info::GC_INFO_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<marker_unittest::Holder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_HOLDER_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<InConstructionWithYoungRef<{ GCType::Major as i32 }>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_IN_CONSTRUCTION_WITH_YOUNG_REF_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<KeyWithCallback> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_KEY_WITH_CALLBACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeDoubleWordAligned> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_DOUBLE_WORD_ALIGNED);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(GCInfoTrait<LargeObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeObjectCheckingPayloadForZeroMemory> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_OBJECT_CHECKING_PAYLOAD_FOR_ZERO_MEMORY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeObjectGCDuringCtor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_OBJECT_GC_DURING_CTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeSampledObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_SAMPLED_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LinkedNode> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LINKED_NODE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<MixinInstanceWithoutTrace> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MIXIN_INSTANCE_WITHOUT_TRACE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<MutatingPrefinalizer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MUTATING_PREFINALIZER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NestedInConstructionWithYoungRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NESTED_IN_CONSTRUCTION_WITH_YOUNG_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NoName> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NO_NAME);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<LargeNonFinalizable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_NON_FINALIZABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NormalNonFinalizable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NORMAL_NON_FINALIZABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NonTraceableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NON_TRACEABLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NotCompactableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NOT_COMPACTABLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<NotConcurrentlyTraceable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_NOT_CONCURRENTLY_TRACEABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ObjectWithEphemeronPair> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_OBJECT_WITH_EPHEMERON_PAIR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<OtherBasicType> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_OTHER_BASIC_TYPE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<OtherNoName> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_OTHER_NO_NAME);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ParentWithMixinPointer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_PARENT_WITH_MIXIN_POINTER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<PointsBack> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_POINTS_BACK);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<RegularGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_REGULAR_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SampledObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SAMPLED_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Large> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_LARGE_SIMPLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SimpleGCed<16>> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SIMPLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Small> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SMALL_SIMPLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SimpleObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SIMPLE_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SubClass> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SUB_CLASS);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SubData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SUB_DATA);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<SuperClass> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_SUPER_CLASS);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(GCInfoTrait<TinyObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TINY_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<TraceCounter> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TRACE_COUNTER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<TraceableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TRACEABLE_G_CED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<WeakTableBacking> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WEAK_TABLE_BACKING);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<WeakTableHolder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WEAK_TABLE_HOLDER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedInherited> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_INHERITED);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ConsoleImpl> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CONSOLE_IMPL);
#[cfg(feature = "shell")]
rt::forward!(GCInfoTrait<D8Console> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &crate::src::d8::copies::include::cppgc::internal::gc_info::GC_INFO);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<BaseWithoutName> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_BASE_WITHOUT_NAME);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ExternalData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EXTERNAL_DATA);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ExternalDataWithJSRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EXTERNAL_DATA_WITH_JS_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<unified_heap_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_39);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<unified_heap_snapshot_unittest::GCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_40);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<GCedBuffer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_BUFFER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &crate::test_::unittests::copies::include::cppgc::internal::gc_info::GC_INFO_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithDynamicName> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_DYNAMIC_NAME);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithHeapRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_HEAP_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithJSRef> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_JS_REF);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithTracedReference> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_TRACED_REFERENCE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<InConstructionObjectReferringToGlobalHandle> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_IN_CONSTRUCTION_OBJECT_REFERRING_TO_GLOBAL_HANDLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ResetReferenceInDestructorObject> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_RESET_REFERENCE_IN_DESTRUCTOR_OBJECT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<ResettingPreFinalizer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_RESETTING_PRE_FINALIZER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<Wrappable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WRAPPABLE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<young_unified_heap_unittest::Wrappable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WRAPPABLE_2);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<WrappedContext> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WRAPPED_CONTEXT);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<WrappedData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WRAPPED_DATA);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<WrappedWithConservativeGCInCtor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WRAPPED_WITH_CONSERVATIVE_GC_IN_CTOR);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<unified_heap_snapshot_unittest::CompactableGCed> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_G_CED_3);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<unified_heap_snapshot_unittest::CompactableHolder> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMPACTABLE_HOLDER_4);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<CppGCManagedWrapper> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CPP_GC_MANAGED_WRAPPER);
#[cfg(feature = "testing")]
rt::forward!(GCInfoTrait<DevToolsSession> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &crate::test_::common::copies::include::cppgc::internal::gc_info::GC_INFO);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<EmbedderDataSlotWrapper> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EMBEDDER_DATA_SLOT_WRAPPER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronContainer> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_CONTAINER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronContainerBacking> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_CONTAINER_BACKING);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronKey> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_KEY);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<EphemeronValue> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EPHEMERON_VALUE);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<ExternalStringResourceWrapper> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_EXTERNAL_STRING_RESOURCE_WRAPPER);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<GCedWithWeakMember> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_G_CED_WITH_WEAK_MEMBER);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<MicrotaskQueue> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_MICROTASK_QUEUE);
#[cfg(feature = "unittests")]
rt::forward!(GCInfoTrait<DummyWrappable> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_DUMMY_WRAPPABLE);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<WasmMemoryMapDescriptor> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_WASM_MEMORY_MAP_DESCRIPTOR);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<ChannelWrapper> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_CHANNEL_WRAPPER);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<TaskInfo> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_TASK_INFO);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<CommandLineAPIData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMMAND_LINE_API_DATA);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<CommandLineAPIScopeData> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_COMMAND_LINE_API_SCOPE_DATA);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(GCInfoTrait<V8Console> as GcInfo: value() -> &'static rt::InSection<GCInfo> = &GC_INFO_V8_CONSOLE);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/include/cppgc/internal/gc_info.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
