// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::finalizer_trait::FinalizerTrait;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameTrait};
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::Visitor;
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::include::cppgc::internal::name_trait::{
    NameTrait_CompactableHolder_1, NameTrait_CompactableHolder_10, NameTrait_CompactableHolder_3,
    NameTrait_GCedWithInlinedArray_Large, NameTrait_GCedWithInlinedArray_Small,
};
#[cfg(feature = "unittests")]
use crate::include::cppgc::trace_trait::{
    TraceTraitBase_CompactableHolder_1, TraceTraitBase_CompactableHolder_10, TraceTraitBase_CompactableHolder_3,
    TraceTraitBase_GCedWithInlinedArray_Large, TraceTraitBase_GCedWithInlinedArray_Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding_16, CallbackInCtor,
    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    CustomPadding_16, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
    SampledObject,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableBacking,
    WeakTableHolder,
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
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, GCedWithMixin, KeyWithCallback,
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
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCed, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, NestedInConstructionWithYoungRef_0,
    SimpleGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, TraceCounter,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::ParentWithMixinPointer;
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

pub const kMaxGCInfoIndex: u16 = 1 << 14;

pub static kMaxGCInfoIndex_: rt::Const<u16> = rt::Const::new(kMaxGCInfoIndex);

pub const kMinGCInfoIndex: u16 = 1;

pub static kMinGCInfoIndex_: rt::Const<u16> = rt::Const::new(kMinGCInfoIndex);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfo {
    pub finalize: Option<unsafe fn(*mut rt::c_void)>,
    pub trace: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub name: Option<unsafe fn(*const rt::c_void, HeapObjectNameForUnnamedObject) -> HeapObjectName>,
    pub padding: usize,
}

pub static __start_gc_info_section: rt::InSection<[GCInfo; 0]> = rt::InSection::new(gc_info_section.p(), 0);

pub static __stop_gc_info_section: rt::InSection<[GCInfo; 0]> = rt::InSection::new(gc_info_section.p(), 212);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTableSection {
    pub _empty: u8,
}

impl GCInfoTableSection {
    #[inline(always)]
    pub unsafe fn Index(info: *const GCInfo) -> u16 {
        rt::ptr_diff(info, __start_gc_info_section.p() as *const GCInfo).wrapping_add(1) as u16
    }

    #[inline(always)]
    pub unsafe fn GCInfoFromIndex(index: u16) -> *const GCInfo {
        (__start_gc_info_section.p() as *const GCInfo).offset((index as i32).wrapping_sub(1) as isize)
    }
}

/// Trait determines how the garbage collector treats objects wrt. to traversing,
/// finalization, and naming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type GCInfoTrait_CompactableHolder_10 = GCInfoTrait<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type GCInfoTrait_CompactableHolder_1 = GCInfoTrait<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type GCInfoTrait_CompactableHolder_3 = GCInfoTrait<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type GCInfoTrait_GCedWithInlinedArray_Large = GCInfoTrait<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type GCInfoTrait_GCedWithInlinedArray_Small = GCInfoTrait<GCedWithInlinedArray<SimpleGCed<64>>>;

impl GCInfoTrait<GCedBuffer> {
    #[inline(always)]
    pub unsafe fn internal_Index_38b03() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedBuffer_gc_info.p()) }
}

impl GCInfoTrait<CppGCManagedWrapper> {
    #[inline(always)]
    pub unsafe fn internal_Index_1cb0a() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_CppGCManagedWrapper_gc_info.p())
    }
}

impl GCInfoTrait<EmbedderDataSlotWrapper> {
    #[inline(always)]
    pub unsafe fn internal_Index_9ee0b() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_EmbedderDataSlotWrapper_gc_info.p())
    }
}

impl GCInfoTrait<ExternalStringResourceWrapper> {
    #[inline(always)]
    pub unsafe fn internal_Index_f7b63() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ExternalStringResourceWrapper_gc_info.p())
    }
}

impl GCInfoTrait<MicrotaskQueue> {
    #[inline(always)]
    pub unsafe fn internal_Index_eedf0() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MicrotaskQueue_gc_info.p()) }
}

impl GCInfoTrait<WasmMemoryMapDescriptor> {
    #[inline(always)]
    pub unsafe fn internal_Index_bfc24() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_WasmMemoryMapDescriptor_gc_info.p())
    }
}

impl GCInfoTrait<ChannelWrapper> {
    #[inline(always)]
    pub unsafe fn internal_Index_3b9ab() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ChannelWrapper_gc_info.p()) }
}

impl GCInfoTrait<TaskInfo> {
    #[inline(always)]
    pub unsafe fn internal_Index_1dc1f() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TaskInfo_gc_info.p()) }
}

impl GCInfoTrait<V8Console_CommandLineAPIData> {
    #[inline(always)]
    pub unsafe fn internal_Index_b7cde() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_CommandLineAPIData_gc_info.p())
    }
}

impl GCInfoTrait<V8Console_CommandLineAPIScope_Data> {
    #[inline(always)]
    pub unsafe fn internal_Index_54018() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Data_gc_info.p()) }
}

impl GCInfoTrait<V8Console> {
    #[inline(always)]
    pub unsafe fn internal_Index_e17b4() -> u16 { GCInfoTableSection::Index(GCInfoTrait_V8Console_gc_info.p()) }
}

pub static GCInfoTrait_GCedBuffer_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 179);

pub static GCInfoTrait_CppGCManagedWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 195);

pub static GCInfoTrait_EmbedderDataSlotWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 197);

pub static GCInfoTrait_ExternalStringResourceWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 202);

pub static GCInfoTrait_MicrotaskQueue_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 204);

pub static GCInfoTrait_WasmMemoryMapDescriptor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 206);

pub static GCInfoTrait_ChannelWrapper_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 207);

pub static GCInfoTrait_TaskInfo_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 208);

pub static GCInfoTrait_CommandLineAPIData_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 209);

pub static GCInfoTrait_Data_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 210);

pub static GCInfoTrait_V8Console_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 211);

// All of the section `gc_info_section`.
pub static gc_info_section: rt::Const<[GCInfo; 212]> = rt::Const::new([
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait::<ManagedGlobalWrappable>::internal_Finalize_void_ptr_f5f53), trace: Some(TraceTraitBase::<ManagedGlobalWrappable>::internal_Trace_Visitor_ptr_void_ptr_05fd7), name: Some(NameTrait::<ManagedGlobalWrappable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_508ef), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait::<ManagedWrappableValue>::internal_Finalize_void_ptr_2b601), trace: Some(TraceTraitBase::<ManagedWrappableValue>::internal_Trace_Visitor_ptr_void_ptr_823db), name: Some(NameTrait::<ManagedWrappableValue>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5398c), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TreeNode>::internal_Trace_Visitor_ptr_void_ptr_2f074), name: Some(NameTrait::<TreeNode>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9bf04), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCppHeapExternalJSRef>::internal_Trace_Visitor_ptr_void_ptr_94ba4), name: Some(NameTrait::<GCedWithCppHeapExternalJSRef>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f41e7), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject>::internal_Trace_Visitor_ptr_void_ptr_b0a82), name: Some(NameTrait::<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4cf7e), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "samples")] GCInfo { finalize: Some(FinalizerTrait::<Rope>::internal_Finalize_void_ptr_2e09a), trace: Some(TraceTraitBase::<Rope>::internal_Trace_Visitor_ptr_void_ptr_21c94), name: Some(NameTrait::<Rope>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8570b), padding: 0 }, #[cfg(not(feature = "samples"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TestGarbagedCollectedData>::internal_Trace_Visitor_ptr_void_ptr_eb04e), name: Some(NameTrait::<TestGarbagedCollectedData>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c5430), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: Some(FinalizerTrait::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_Finalize_void_ptr_b8f57), trace: Some(TraceTraitBase::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_Trace_Visitor_ptr_void_ptr_88d93), name: Some(NameTrait::<TestArrayBuffer_DetachCallback_Wrapped_Wrapper>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_15af2), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MovableSampledGCed>::internal_Trace_Visitor_ptr_void_ptr_18598), name: Some(NameTrait::<MovableSampledGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d4d08), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MovableSampledHolder>::internal_Trace_Visitor_ptr_void_ptr_deed0), name: Some(NameTrait::<MovableSampledHolder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8dc69), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<AlignedCustomPadding_16>::internal_Trace_Visitor_ptr_void_ptr_a0c0b), name: Some(NameTrait::<AlignedCustomPadding_16>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_20f31), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<AllocatingFinalizer>::internal_Finalize_void_ptr_0c5cd), trace: Some(TraceTraitBase::<AllocatingFinalizer>::internal_Trace_Visitor_ptr_void_ptr_1d956), name: Some(NameTrait::<AllocatingFinalizer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_927d9), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<BaseWithVirtualDestructor>::internal_Finalize_void_ptr_1f170), trace: Some(TraceTraitBase::<BaseWithVirtualDestructor>::internal_Trace_Visitor_ptr_void_ptr_709a6), name: Some(NameTrait::<BaseWithVirtualDestructor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_000d7), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<BasicType>::internal_Trace_Visitor_ptr_void_ptr_3678f), name: Some(NameTrait::<BasicType>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ae3f0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CallbackInCtor>::internal_Trace_Visitor_ptr_void_ptr_76d70), name: Some(NameTrait::<CallbackInCtor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_48ce2), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::internal_Trace_Visitor_ptr_void_ptr_b59a2), name: Some(NameTrait::<CheckGCedWithMixinInConstructionBeforeInitializerList>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9060d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CheckObjectInConstructionBeforeInitializerList>::internal_Trace_Visitor_ptr_void_ptr_bf69b), name: Some(NameTrait::<CheckObjectInConstructionBeforeInitializerList>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_24c28), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<Child>::internal_Trace_Visitor_ptr_void_ptr_8c2cf), name: Some(NameTrait::<Child>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e9c79), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::internal_Trace_Visitor_ptr_void_ptr_8d830), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bcfe6), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ChildOfBaseWithVirtualDestructor>::internal_Finalize_void_ptr_aca5c), trace: Some(TraceTraitBase::<ChildOfBaseWithVirtualDestructor>::internal_Trace_Visitor_ptr_void_ptr_135d0), name: Some(NameTrait::<ChildOfBaseWithVirtualDestructor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c4336), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ClassWithName>::internal_Finalize_void_ptr_fb915), trace: Some(TraceTraitBase::<ClassWithName>::internal_Trace_Visitor_ptr_void_ptr_b6c17), name: Some(NameTrait::<ClassWithName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cb615), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::internal_Finalize_void_ptr_dc997), trace: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_bef44), name: Some(NameTrait::<Cloner>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ace25), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::internal_Finalize_void_ptr_daaa2), trace: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_4d70d), name: Some(NameTrait::<Cloner>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_605b1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::internal_Finalize_void_ptr_fd57d), trace: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_ca581), name: Some(NameTrait::<Cloner>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_61e2b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Cloner>::internal_Finalize_void_ptr_0b7b8), trace: Some(TraceTraitBase::<Cloner>::internal_Trace_Visitor_ptr_void_ptr_d2b97), name: Some(NameTrait::<Cloner>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5d755), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_43f08), name: Some(NameTrait::<CompactableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_665e1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::internal_Finalize_void_ptr_5b866), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_33ae6), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_355cb), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_10::internal_Trace_Visitor_ptr_void_ptr_c4a85), name: Some(NameTrait_CompactableHolder_10::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_083f4), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_1::internal_Trace_Visitor_ptr_void_ptr_0decb), name: Some(NameTrait_CompactableHolder_1::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2e744), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_3::internal_Trace_Visitor_ptr_void_ptr_34c30), name: Some(NameTrait_CompactableHolder_3::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e3bc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ConcurrentlyTraceable>::internal_Trace_Visitor_ptr_void_ptr_af596), name: Some(NameTrait::<ConcurrentlyTraceable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45967), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCed1>::internal_Finalize_void_ptr_5c8ea), trace: Some(TraceTraitBase::<CustomGCed1>::internal_Trace_Visitor_ptr_void_ptr_ca181), name: Some(NameTrait::<CustomGCed1>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1eed0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCed2>::internal_Finalize_void_ptr_bd145), trace: Some(TraceTraitBase::<CustomGCed2>::internal_Trace_Visitor_ptr_void_ptr_b0279), name: Some(NameTrait::<CustomGCed2>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7d3e0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCedFinal1>::internal_Finalize_void_ptr_cab23), trace: Some(TraceTraitBase::<CustomGCedFinal1>::internal_Trace_Visitor_ptr_void_ptr_a2e3b), name: Some(NameTrait::<CustomGCedFinal1>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_90b87), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<CustomGCedFinal2>::internal_Finalize_void_ptr_545e1), trace: Some(TraceTraitBase::<CustomGCedFinal2>::internal_Trace_Visitor_ptr_void_ptr_64573), name: Some(NameTrait::<CustomGCedFinal2>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0eb00), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CustomGCedWithDoubleWordAlignment>::internal_Trace_Visitor_ptr_void_ptr_20a94), name: Some(NameTrait::<CustomGCedWithDoubleWordAlignment>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c8a40), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<CustomPadding_16>::internal_Trace_Visitor_ptr_void_ptr_89688), name: Some(NameTrait::<CustomPadding_16>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dedb0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DefaultCompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_7472e), name: Some(NameTrait::<DefaultCompactableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d2c22), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DerivedGCed>::internal_Trace_Visitor_ptr_void_ptr_4cbd9), name: Some(NameTrait::<DerivedGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7459f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::internal_Trace_Visitor_ptr_void_ptr_4a1b7), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b44fb), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<DestructionCounter>::internal_Finalize_void_ptr_8f0d8), trace: Some(TraceTraitBase::<DestructionCounter>::internal_Trace_Visitor_ptr_void_ptr_239f2), name: Some(NameTrait::<DestructionCounter>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bcaad), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DoubleWordAligned>::internal_Trace_Visitor_ptr_void_ptr_4fc7c), name: Some(NameTrait::<DoubleWordAligned>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_de861), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DynamicallySized>::internal_Trace_Visitor_ptr_void_ptr_d6cc8), name: Some(NameTrait::<DynamicallySized>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_61e36), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<DynamicallySizedObject>::internal_Trace_Visitor_ptr_void_ptr_74489), name: Some(NameTrait::<DynamicallySizedObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8a5ca), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolder>::internal_Trace_Visitor_ptr_void_ptr_6dfc6), name: Some(NameTrait::<EphemeronHolder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_636fc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolderForKeyWithCallback>::internal_Trace_Visitor_ptr_void_ptr_44597), name: Some(NameTrait::<EphemeronHolderForKeyWithCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d2203), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronHolderWithMixins>::internal_Trace_Visitor_ptr_void_ptr_dac00), name: Some(NameTrait::<EphemeronHolderWithMixins>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_069ff), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ExpectAtomicPause>::internal_Finalize_void_ptr_32d22), trace: Some(TraceTraitBase::<ExpectAtomicPause>::internal_Trace_Visitor_ptr_void_ptr_5864a), name: Some(NameTrait::<ExpectAtomicPause>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_636ae), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Finalizable<131072>>::internal_Finalize_void_ptr_5696f), trace: Some(TraceTraitBase::<Finalizable<131072>>::internal_Trace_Visitor_ptr_void_ptr_474ec), name: Some(NameTrait::<Finalizable<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f0c08), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Finalizable<32>>::internal_Finalize_void_ptr_9ef26), trace: Some(TraceTraitBase::<Finalizable<32>>::internal_Trace_Visitor_ptr_void_ptr_cdaa7), name: Some(NameTrait::<Finalizable<32>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4000b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Foo>::internal_Finalize_void_ptr_c771e), trace: Some(TraceTraitBase::<Foo>::internal_Trace_Visitor_ptr_void_ptr_dd68c), name: Some(NameTrait::<Foo>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_665b9), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCInDestructor>::internal_Finalize_void_ptr_0132e), trace: Some(TraceTraitBase::<GCInDestructor>::internal_Trace_Visitor_ptr_void_ptr_d511d), name: Some(NameTrait::<GCInDestructor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c00f7), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<128>>::internal_Trace_Visitor_ptr_void_ptr_32878), name: Some(NameTrait::<GCed<128>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d6e32), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::internal_Trace_Visitor_ptr_void_ptr_12f31), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ad170), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::internal_Finalize_void_ptr_0a4b6), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::internal_Trace_Visitor_ptr_void_ptr_8a5c8), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f1414), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_69b66), name: Some(NameTrait::<GCed<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dc0a2), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_6322c), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d095b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::internal_Finalize_void_ptr_97e27), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_55a1d), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_33172), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_c8310), name: Some(NameTrait::<GCed<1>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e41e1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_9fb05), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_87a25), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_d74be), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45346), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_Finalize_void_ptr_2221d), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_Trace_Visitor_ptr_void_ptr_10f28), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_55ec3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_Finalize_void_ptr_dd3be), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_Trace_Visitor_ptr_void_ptr_1a03a), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_aaf58), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_Finalize_void_ptr_9a316), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_Trace_Visitor_ptr_void_ptr_5dad6), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f7a12), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<32>>::internal_Trace_Visitor_ptr_void_ptr_2063a), name: Some(NameTrait::<GCed<32>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0234c), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::internal_Trace_Visitor_ptr_void_ptr_97401), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4152e), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::internal_Finalize_void_ptr_aead0), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::internal_Trace_Visitor_ptr_void_ptr_00a60), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66594), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::internal_Trace_Visitor_ptr_void_ptr_0f45c), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_97f65), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCed<64>>::internal_Trace_Visitor_ptr_void_ptr_29344), name: Some(NameTrait::<GCed<64>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d9859), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::internal_Finalize_void_ptr_9bb01), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::internal_Trace_Visitor_ptr_void_ptr_cf703), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d5861), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>>::internal_Trace_Visitor_ptr_void_ptr_7431b), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cc68d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_Trace_Visitor_ptr_void_ptr_a12bf), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2608f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::internal_Finalize_void_ptr_dad9b), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::internal_Trace_Visitor_ptr_void_ptr_a5d3c), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b762a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_89b1a), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c8be3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_52ce0), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_17e64), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_4289e), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5989c), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_5c175), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ada4d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_c9776), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_51cab), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_86d73), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e239d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_7997c), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_85790), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_9ec59), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_001b9), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_6f30a), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1b7ec), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_75377), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_49284), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_293e2), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_84dc1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_49cf4), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a9fa1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_4d4e4), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_baa10), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_6e074), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2a048), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_020bf), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8dda3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_7801d), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_82f53), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_Finalize_void_ptr_d68a1), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_9934c), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_64de4), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedExpectSweepingOnOwningThread>::internal_Finalize_void_ptr_c20ec), trace: Some(TraceTraitBase::<GCedExpectSweepingOnOwningThread>::internal_Trace_Visitor_ptr_void_ptr_5e667), name: Some(NameTrait::<GCedExpectSweepingOnOwningThread>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0ea0d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::internal_Trace_Visitor_ptr_void_ptr_29595), name: Some(NameTrait::<GCedHolder<ConcurrentlyTraceable>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_31e5e), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>::internal_Trace_Visitor_ptr_void_ptr_07ce2), name: Some(NameTrait::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2bc29), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<GCedWithCallback>>::internal_Trace_Visitor_ptr_void_ptr_f3059), name: Some(NameTrait::<GCedHolder<GCedWithCallback>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1850b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<Mixin>>::internal_Trace_Visitor_ptr_void_ptr_2dad4), name: Some(NameTrait::<GCedHolder<Mixin>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e270f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::internal_Trace_Visitor_ptr_void_ptr_2fcf5), name: Some(NameTrait::<GCedHolder<NotConcurrentlyTraceable>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_98ee0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedMixinApplication>::internal_Trace_Visitor_ptr_void_ptr_774f9), name: Some(NameTrait::<GCedMixinApplication>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_77b77), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::internal_Trace_Visitor_ptr_void_ptr_62901), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6239f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCallback>::internal_Trace_Visitor_ptr_void_ptr_d3576), name: Some(NameTrait::<GCedWithCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ed0bb), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback>::internal_Trace_Visitor_ptr_void_ptr_cfa21), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_31994), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCallbackAndChild>::internal_Trace_Visitor_ptr_void_ptr_54e15), name: Some(NameTrait::<GCedWithCallbackAndChild>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0423b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithComposite>::internal_Trace_Visitor_ptr_void_ptr_1520b), name: Some(NameTrait::<GCedWithComposite>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ca172), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithCompositeWithVtable>::internal_Finalize_void_ptr_3bfbd), trace: Some(TraceTraitBase::<GCedWithCompositeWithVtable>::internal_Trace_Visitor_ptr_void_ptr_6931a), name: Some(NameTrait::<GCedWithCompositeWithVtable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d0895), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithConstWeakMember>::internal_Trace_Visitor_ptr_void_ptr_1beca), name: Some(NameTrait::<GCedWithConstWeakMember>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fe3f3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithCustomWeakCallback>::internal_Trace_Visitor_ptr_void_ptr_85f04), name: Some(NameTrait::<GCedWithCustomWeakCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ad014), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback>::internal_Trace_Visitor_ptr_void_ptr_93133), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_455b1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithDestructor>::internal_Finalize_void_ptr_c83b1), trace: Some(TraceTraitBase::<GCedWithDestructor>::internal_Trace_Visitor_ptr_void_ptr_6a597), name: Some(NameTrait::<GCedWithDestructor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b771d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithFinalizer>::internal_Finalize_void_ptr_f50f0), trace: Some(TraceTraitBase::<GCedWithFinalizer>::internal_Trace_Visitor_ptr_void_ptr_0b029), name: Some(NameTrait::<GCedWithFinalizer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a0a74), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithInConstructionCallback>::internal_Trace_Visitor_ptr_void_ptr_863d8), name: Some(NameTrait::<GCedWithInConstructionCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dd974), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithInConstructionCallbackWithMember>::internal_Finalize_void_ptr_3083e), trace: Some(TraceTraitBase::<GCedWithInConstructionCallbackWithMember>::internal_Trace_Visitor_ptr_void_ptr_12510), name: Some(NameTrait::<GCedWithInConstructionCallbackWithMember>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ef59e), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInlinedArray_Large::internal_Trace_Visitor_ptr_void_ptr_825cd), name: Some(NameTrait_GCedWithInlinedArray_Large::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ac6bc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInlinedArray_Small::internal_Trace_Visitor_ptr_void_ptr_f81a2), name: Some(NameTrait_GCedWithInlinedArray_Small::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e60a3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray>::internal_Trace_Visitor_ptr_void_ptr_0666e), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCedWithInlinedArray>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5bcb6), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithMembers>::internal_Finalize_void_ptr_bc4e3), trace: Some(TraceTraitBase::<GCedWithMembers>::internal_Trace_Visitor_ptr_void_ptr_f6947), name: Some(NameTrait::<GCedWithMembers>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_96d12), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_7f8b1), name: Some(NameTrait::<GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e0ebf), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_c26fe), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d9a07), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_f4edb), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e3729), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_d228d), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_579e4), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_209ea), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4d904), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_683f8), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ef2cc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::benchmarks::cpp::cppgc::trace_perf::GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_7f840), name: Some(NameTrait::<crate::test_::benchmarks::cpp::cppgc::trace_perf::GCedWithMixin>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6c731), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixinWithInConstructionCallback>::internal_Trace_Visitor_ptr_void_ptr_605f0), name: Some(NameTrait::<GCedWithMixinWithInConstructionCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_15e1f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixinWithPostConstructionCallback>::internal_Trace_Visitor_ptr_void_ptr_f2d6f), name: Some(NameTrait::<GCedWithMixinWithPostConstructionCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bc208), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMixins>::internal_Trace_Visitor_ptr_void_ptr_0f91c), name: Some(NameTrait::<GCedWithMixins>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_325bc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleComposite>::internal_Trace_Visitor_ptr_void_ptr_d417b), name: Some(NameTrait::<GCedWithMultipleComposite>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a5685), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithMultipleCompositeUninitializedVtable>::internal_Finalize_void_ptr_dbd3f), trace: Some(TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::internal_Trace_Visitor_ptr_void_ptr_da6d5), name: Some(NameTrait::<GCedWithMultipleCompositeUninitializedVtable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7cb86), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::internal_Trace_Visitor_ptr_void_ptr_304db), name: Some(NameTrait::<GCedWithMultipleMember<CompressedPointer>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45cce), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::internal_Trace_Visitor_ptr_void_ptr_d391e), name: Some(NameTrait::<GCedWithMultipleMember<RawPointer>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bf3f1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithPostConstructionCallback>::internal_Trace_Visitor_ptr_void_ptr_f7bc4), name: Some(NameTrait::<GCedWithPostConstructionCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_421f1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<HeapAllocatedArray>::internal_Trace_Visitor_ptr_void_ptr_4cac4), name: Some(NameTrait::<HeapAllocatedArray>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e9f7e), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<Holder_GCedWithCallbackAndChild>::internal_Trace_Visitor_ptr_void_ptr_37db4), name: Some(NameTrait::<Holder_GCedWithCallbackAndChild>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2619f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<Holder>::internal_Trace_Visitor_ptr_void_ptr_c806f), name: Some(NameTrait::<Holder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a056a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::benchmarks::cpp::cppgc::trace_perf::Holder>::internal_Trace_Visitor_ptr_void_ptr_b9b99), name: Some(NameTrait::<crate::test_::benchmarks::cpp::cppgc::trace_perf::Holder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6d1a4), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::internal_Finalize_void_ptr_4e1ce), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::internal_Trace_Visitor_ptr_void_ptr_5df9d), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_16865), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionWithYoungRef<1>>::internal_Trace_Visitor_ptr_void_ptr_25c4f), name: Some(NameTrait::<InConstructionWithYoungRef<1>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b6baa), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionWithYoungRef<0>>::internal_Trace_Visitor_ptr_void_ptr_46714), name: Some(NameTrait::<InConstructionWithYoungRef<0>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7b7a6), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<KeyWithCallback>::internal_Trace_Visitor_ptr_void_ptr_1c4ec), name: Some(NameTrait::<KeyWithCallback>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fee8f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeDoubleWordAligned>::internal_Trace_Visitor_ptr_void_ptr_51a03), name: Some(NameTrait::<LargeDoubleWordAligned>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_506b8), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeObject>::internal_Trace_Visitor_ptr_void_ptr_0a344), name: Some(NameTrait::<LargeObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0b713), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<LargeObjectCheckingPayloadForZeroMemory>::internal_Finalize_void_ptr_98a94), trace: Some(TraceTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::internal_Trace_Visitor_ptr_void_ptr_09d25), name: Some(NameTrait::<LargeObjectCheckingPayloadForZeroMemory>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6b1cd), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeObjectGCDuringCtor>::internal_Trace_Visitor_ptr_void_ptr_6ffbd), name: Some(NameTrait::<LargeObjectGCDuringCtor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_57e63), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LargeSampledObject>::internal_Trace_Visitor_ptr_void_ptr_d7658), name: Some(NameTrait::<LargeSampledObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7e4ad), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<LinkedNode>::internal_Trace_Visitor_ptr_void_ptr_7daf1), name: Some(NameTrait::<LinkedNode>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_10822), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MixinInstanceWithoutTrace>::internal_Trace_Visitor_ptr_void_ptr_24f01), name: Some(NameTrait::<MixinInstanceWithoutTrace>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_772e5), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<MutatingPrefinalizer>::internal_Trace_Visitor_ptr_void_ptr_b9684), name: Some(NameTrait::<MutatingPrefinalizer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66167), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NestedInConstructionWithYoungRef_0>::internal_Trace_Visitor_ptr_void_ptr_c9be6), name: Some(NameTrait::<NestedInConstructionWithYoungRef_0>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b5a79), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NoName>::internal_Trace_Visitor_ptr_void_ptr_43b96), name: Some(NameTrait::<NoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66028), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NonFinalizable<131072>>::internal_Trace_Visitor_ptr_void_ptr_657c8), name: Some(NameTrait::<NonFinalizable<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8e398), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NonFinalizable<32>>::internal_Trace_Visitor_ptr_void_ptr_97a10), name: Some(NameTrait::<NonFinalizable<32>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8bd18), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NonTraceableGCed>::internal_Trace_Visitor_ptr_void_ptr_b70ff), name: Some(NameTrait::<NonTraceableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5679d), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NotCompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_91edd), name: Some(NameTrait::<NotCompactableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_50ff5), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<NotConcurrentlyTraceable>::internal_Trace_Visitor_ptr_void_ptr_724bc), name: Some(NameTrait::<NotConcurrentlyTraceable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_abde6), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ObjectWithEphemeronPair>::internal_Trace_Visitor_ptr_void_ptr_f4470), name: Some(NameTrait::<ObjectWithEphemeronPair>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_60162), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<OtherBasicType>::internal_Trace_Visitor_ptr_void_ptr_afaba), name: Some(NameTrait::<OtherBasicType>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f115), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<OtherNoName>::internal_Trace_Visitor_ptr_void_ptr_94481), name: Some(NameTrait::<OtherNoName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04dbd), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ParentWithMixinPointer>::internal_Trace_Visitor_ptr_void_ptr_fc99b), name: Some(NameTrait::<ParentWithMixinPointer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_3e265), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<PointsBack>::internal_Finalize_void_ptr_fbd57), trace: Some(TraceTraitBase::<PointsBack>::internal_Trace_Visitor_ptr_void_ptr_56d62), name: Some(NameTrait::<PointsBack>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4fbac), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<RegularGCed>::internal_Trace_Visitor_ptr_void_ptr_2988b), name: Some(NameTrait::<RegularGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2da7c), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<SampledObject>::internal_Trace_Visitor_ptr_void_ptr_dbfcb), name: Some(NameTrait::<SampledObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_37e00), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SimpleGCed<131072>>::internal_Finalize_void_ptr_cc94d), trace: Some(TraceTraitBase::<SimpleGCed<131072>>::internal_Trace_Visitor_ptr_void_ptr_e5d4e), name: Some(NameTrait::<SimpleGCed<131072>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a9d28), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SimpleGCed<16>>::internal_Finalize_void_ptr_6e87c), trace: Some(TraceTraitBase::<SimpleGCed<16>>::internal_Trace_Visitor_ptr_void_ptr_a3288), name: Some(NameTrait::<SimpleGCed<16>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_890fd), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SimpleGCed<64>>::internal_Finalize_void_ptr_7a353), trace: Some(TraceTraitBase::<SimpleGCed<64>>::internal_Trace_Visitor_ptr_void_ptr_1ac63), name: Some(NameTrait::<SimpleGCed<64>>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8c502), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<SimpleObject>::internal_Trace_Visitor_ptr_void_ptr_51320), name: Some(NameTrait::<SimpleObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7eca0), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SubClass>::internal_Finalize_void_ptr_6711c), trace: Some(TraceTraitBase::<SubClass>::internal_Trace_Visitor_ptr_void_ptr_e65de), name: Some(NameTrait::<SubClass>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4804a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SubData>::internal_Finalize_void_ptr_723a5), trace: Some(TraceTraitBase::<SubData>::internal_Trace_Visitor_ptr_void_ptr_6a73e), name: Some(NameTrait::<SubData>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_444c6), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<SuperClass>::internal_Finalize_void_ptr_23066), trace: Some(TraceTraitBase::<SuperClass>::internal_Trace_Visitor_ptr_void_ptr_e1484), name: Some(NameTrait::<SuperClass>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bbeb2), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TinyObject>::internal_Trace_Visitor_ptr_void_ptr_f134b), name: Some(NameTrait::<TinyObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_39742), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TraceCounter>::internal_Trace_Visitor_ptr_void_ptr_e66e1), name: Some(NameTrait::<TraceCounter>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fafd8), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<TraceableGCed>::internal_Trace_Visitor_ptr_void_ptr_c8ecc), name: Some(NameTrait::<TraceableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_12ab1), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WeakTableBacking>::internal_Trace_Visitor_ptr_void_ptr_f4972), name: Some(NameTrait::<WeakTableBacking>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9c06f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WeakTableHolder>::internal_Trace_Visitor_ptr_void_ptr_23054), name: Some(NameTrait::<WeakTableHolder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f6c5), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedInherited>::internal_Trace_Visitor_ptr_void_ptr_57568), name: Some(NameTrait::<GCedInherited>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4551a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ConsoleImpl>::internal_Finalize_void_ptr_e3b3f), trace: Some(TraceTraitBase::<ConsoleImpl>::internal_Trace_Visitor_ptr_void_ptr_a76c0), name: Some(NameTrait::<ConsoleImpl>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d013b), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "shell")] GCInfo { finalize: Some(FinalizerTrait::<D8Console>::internal_Finalize_void_ptr_0daa4), trace: Some(TraceTraitBase::<D8Console>::internal_Trace_Visitor_ptr_void_ptr_61f71), name: Some(NameTrait::<D8Console>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f41b9), padding: 0 }, #[cfg(not(feature = "shell"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<BaseWithoutName>::internal_Trace_Visitor_ptr_void_ptr_1d6d5), name: Some(NameTrait::<BaseWithoutName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a1cb8), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ExternalData>::internal_Trace_Visitor_ptr_void_ptr_a826f), name: Some(NameTrait::<ExternalData>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c354c), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ExternalDataWithJSRef>::internal_Trace_Visitor_ptr_void_ptr_2b65f), name: Some(NameTrait::<ExternalDataWithJSRef>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_19dcb), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_Finalize_void_ptr_68f63), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_23b33), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c26aa), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_Finalize_void_ptr_615c8), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_Trace_Visitor_ptr_void_ptr_68f8d), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fad04), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedBuffer>::internal_Trace_Visitor_ptr_void_ptr_b474e), name: Some(NameTrait::<GCedBuffer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c1033), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::internal_Trace_Visitor_ptr_void_ptr_a0634), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e067), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithDynamicName>::internal_Finalize_void_ptr_33997), trace: Some(TraceTraitBase::<GCedWithDynamicName>::internal_Trace_Visitor_ptr_void_ptr_f5ed1), name: Some(NameTrait::<GCedWithDynamicName>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04bf5), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithHeapRef>::internal_Trace_Visitor_ptr_void_ptr_5377f), name: Some(NameTrait::<GCedWithHeapRef>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_362f3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithJSRef>::internal_Trace_Visitor_ptr_void_ptr_ff690), name: Some(NameTrait::<GCedWithJSRef>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5ba36), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<GCedWithTracedReference>::internal_Trace_Visitor_ptr_void_ptr_0dc57), name: Some(NameTrait::<GCedWithTracedReference>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7c83a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<InConstructionObjectReferringToGlobalHandle>::internal_Trace_Visitor_ptr_void_ptr_d4cfc), name: Some(NameTrait::<InConstructionObjectReferringToGlobalHandle>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_07911), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<ResetReferenceInDestructorObject>::internal_Finalize_void_ptr_6c638), trace: Some(TraceTraitBase::<ResetReferenceInDestructorObject>::internal_Trace_Visitor_ptr_void_ptr_c624d), name: Some(NameTrait::<ResetReferenceInDestructorObject>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f293), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<ResettingPreFinalizer>::internal_Trace_Visitor_ptr_void_ptr_56c21), name: Some(NameTrait::<ResettingPreFinalizer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_621f3), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<Wrappable>::internal_Finalize_void_ptr_1ef73), trace: Some(TraceTraitBase::<Wrappable>::internal_Trace_Visitor_ptr_void_ptr_3f4ea), name: Some(NameTrait::<Wrappable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_18467), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_Finalize_void_ptr_faab7), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_Trace_Visitor_ptr_void_ptr_a0303), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1b976), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<WrappedContext>::internal_Finalize_void_ptr_05b40), trace: Some(TraceTraitBase::<WrappedContext>::internal_Trace_Visitor_ptr_void_ptr_c66ec), name: Some(NameTrait::<WrappedContext>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_edaf5), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WrappedData>::internal_Trace_Visitor_ptr_void_ptr_23966), name: Some(NameTrait::<WrappedData>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_11f42), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<WrappedWithConservativeGCInCtor>::internal_Trace_Visitor_ptr_void_ptr_e4391), name: Some(NameTrait::<WrappedWithConservativeGCInCtor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b91f7), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_Finalize_void_ptr_e1cf9), trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_Trace_Visitor_ptr_void_ptr_18523), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_50ebc), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder>::internal_Trace_Visitor_ptr_void_ptr_7ff45), name: Some(NameTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_78975), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<CppGCManagedWrapper>::internal_Finalize_void_ptr_2e1b8), trace: Some(TraceTraitBase::<CppGCManagedWrapper>::internal_Trace_Visitor_ptr_void_ptr_2667c), name: Some(NameTrait::<CppGCManagedWrapper>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c0e3c), padding: 0 },
    #[cfg(feature = "testing")] GCInfo { finalize: Some(FinalizerTrait::<DevToolsSession>::internal_Finalize_void_ptr_9c402), trace: Some(TraceTraitBase::<DevToolsSession>::internal_Trace_Visitor_ptr_void_ptr_a65ec), name: Some(NameTrait::<DevToolsSession>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fbd7b), padding: 0 }, #[cfg(not(feature = "testing"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<EmbedderDataSlotWrapper>::internal_Trace_Visitor_ptr_void_ptr_7046c), name: Some(NameTrait::<EmbedderDataSlotWrapper>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_52d56), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronContainer>::internal_Trace_Visitor_ptr_void_ptr_1aea7), name: Some(NameTrait::<EphemeronContainer>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_3cffa), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronContainerBacking>::internal_Trace_Visitor_ptr_void_ptr_07675), name: Some(NameTrait::<EphemeronContainerBacking>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a6d68), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronKey>::internal_Trace_Visitor_ptr_void_ptr_c897a), name: Some(NameTrait::<EphemeronKey>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_282e9), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase::<EphemeronValue>::internal_Trace_Visitor_ptr_void_ptr_23f5e), name: Some(NameTrait::<EphemeronValue>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e967f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<ExternalStringResourceWrapper>::internal_Finalize_void_ptr_b4072), trace: Some(TraceTraitBase::<ExternalStringResourceWrapper>::internal_Trace_Visitor_ptr_void_ptr_4c21e), name: Some(NameTrait::<ExternalStringResourceWrapper>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4d714), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<GCedWithWeakMember>::internal_Finalize_void_ptr_1fb40), trace: Some(TraceTraitBase::<GCedWithWeakMember>::internal_Trace_Visitor_ptr_void_ptr_0b6e2), name: Some(NameTrait::<GCedWithWeakMember>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6909f), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<MicrotaskQueue>::internal_Finalize_void_ptr_bf9b2), trace: Some(TraceTraitBase::<MicrotaskQueue>::internal_Trace_Visitor_ptr_void_ptr_30430), name: Some(NameTrait::<MicrotaskQueue>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_779f5), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait::<DummyWrappable>::internal_Finalize_void_ptr_f9280), trace: Some(TraceTraitBase::<DummyWrappable>::internal_Trace_Visitor_ptr_void_ptr_462e4), name: Some(NameTrait::<DummyWrappable>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5d46a), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait::<WasmMemoryMapDescriptor>::internal_Finalize_void_ptr_487e1), trace: Some(TraceTraitBase::<WasmMemoryMapDescriptor>::internal_Trace_Visitor_ptr_void_ptr_13707), name: Some(NameTrait::<WasmMemoryMapDescriptor>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7a637), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<ChannelWrapper>::internal_Finalize_void_ptr_d4d3d), trace: Some(TraceTraitBase::<ChannelWrapper>::internal_Trace_Visitor_ptr_void_ptr_f72eb), name: Some(NameTrait::<ChannelWrapper>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_986b1), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<TaskInfo>::internal_Finalize_void_ptr_28c27), trace: Some(TraceTraitBase::<TaskInfo>::internal_Trace_Visitor_ptr_void_ptr_92347), name: Some(NameTrait::<TaskInfo>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ddd53), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<V8Console_CommandLineAPIData>::internal_Trace_Visitor_ptr_void_ptr_a41a1), name: Some(NameTrait::<V8Console_CommandLineAPIData>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b968e), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase::<V8Console_CommandLineAPIScope_Data>::internal_Trace_Visitor_ptr_void_ptr_595cf), name: Some(NameTrait::<V8Console_CommandLineAPIScope_Data>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c338b), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait::<V8Console>::internal_Finalize_void_ptr_f3b89), trace: Some(TraceTraitBase::<V8Console>::internal_Trace_Visitor_ptr_void_ptr_3141f), name: Some(NameTrait::<V8Console>::internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e266), padding: 0 },
]);
