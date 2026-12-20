// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_inspector::{ManagedChannel, ManagedChannelVtable};
use crate::include::v8_microtask_queue::{MicrotaskQueue, MicrotaskQueueVtable};
use crate::samples::cppgc::hello_world::Rope;
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::d8::d8_console::D8Console;
use crate::src::execution::microtask_queue;
use crate::src::inspector::v8_console::{CommandLineAPIData, CommandLineAPIScopeData, TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, ephemeron_pair_unittest,
    heap_statistics_collector_unittest, liveness_broker_unittest, marker_unittest, marking_verifier_unittest,
    marking_visitor_unittest, member_unittest, prefinalizer_unittest, sweeper_unittest, testing_unittest,
    visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableBacking,
    WeakTableHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause, Foo, GCedWithFinalizer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithInConstructionCallback;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, InlinedObject,
    InlinedObjectInner, NestedInConstructionWithYoungRef, SimpleGCedBase, SimpleGCedVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, GCed, Parent, TraceCounter,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedBase, GCedWithMixin, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedWithCompositeWithVtable, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronKey, EphemeronValue, ExternalDataWithJSRef, GCedWithDynamicName,
    GCedWithJSRef, GCedWithWeakMember, WrappedContext,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{GCedWithHeapRef, Wrappable, WrappedData};

/// *
/// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
/// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    /// *
    /// Adjusted base pointer, i.e., the pointer to the class inheriting directly
    /// from GarbageCollected, of the object that is being traced.
    pub base_object_payload: *const rt::c_void,
    /// *
    /// Callback for tracing the object.
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitFromInnerAddressImpl {
    pub _empty: u8,
}

/// *
/// Trait specifying how the garbage collector processes an object of type T.
///
/// Advanced users may override handling by creating a specialization for their
/// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type TraceTraitBaseCompactableHolder10 = TraceTraitBase<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseCompactableHolder1 = TraceTraitBase<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseCompactableHolder3 = TraceTraitBase<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseLargeGCedWithInlinedArray = TraceTraitBase<GCedWithInlinedArray<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseSmallGCedWithInlinedArray = TraceTraitBase<GCedWithInlinedArray<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseInlinedObjectInner = TraceTraitBase<InlinedObjectInner<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseLargeInlinedObject = TraceTraitBase<InlinedObject<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseInlinedObjectInner_2 = TraceTraitBase<InlinedObjectInner<SimpleGCedVtable<64>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitBaseSmallInlinedObject = TraceTraitBase<InlinedObject<SimpleGCedVtable<64>>>;

impl<T: Copy> TraceTraitBase<T> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        <TraceTraitImpl<T> as GetTraceDescriptor>::get_trace_descriptor(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_void(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImplTrue::<T>::get_trace_descriptor(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void)
    where
        T: concurrent_marking_unittest::Trace,
    {
        <T as concurrent_marking_unittest::Trace>::trace(self_ as *const T, visitor);
    }
}

impl TraceTraitBase<MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const MicrotaskQueueVtable)).trace)(self_ as *const MicrotaskQueue, visitor);
    }
}

impl TraceTraitBase<GCedBuffer> {
    #[inline]
    pub unsafe fn trace_g_ced_buffer(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn trace_cpp_gc_managed_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn trace_embedder_data_slot_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn trace_external_string_resource_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: *mut Visitor, self_: *const rt::c_void) {
        microtask_queue::MicrotaskQueue::trace(self_ as *const microtask_queue::MicrotaskQueue, visitor);
    }
}

impl TraceTraitBase<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn trace_wasm_memory_map_descriptor(visitor: *mut Visitor, self_: *const rt::c_void) {
        WasmMemoryMapDescriptor::trace(self_ as *const WasmMemoryMapDescriptor, visitor);
    }
}

impl TraceTraitBase<ChannelWrapper> {
    #[inline]
    pub unsafe fn trace_channel_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedChannel::trace(self_ as *const ManagedChannel, visitor);
    }
}

impl TraceTraitBase<TaskInfo> {
    #[inline]
    pub unsafe fn trace_task_info(visitor: *mut Visitor, self_: *const rt::c_void) {
        TaskInfo::trace(self_ as *const TaskInfo, visitor);
    }
}

impl TraceTraitBase<CommandLineAPIData> {
    #[inline]
    pub unsafe fn trace_command_line_api_data(visitor: *mut Visitor, self_: *const rt::c_void) {
        CommandLineAPIData::trace(self_ as *const CommandLineAPIData, visitor);
    }
}

impl TraceTraitBase<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn trace_command_line_api_scope_data(visitor: *mut Visitor, self_: *const rt::c_void) {
        CommandLineAPIScopeData::trace(self_ as *const CommandLineAPIScopeData, visitor);
    }
}

impl TraceTraitBase<V8Console> {
    #[inline]
    pub unsafe fn trace_v8_console(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console::trace(self_ as *const V8Console, visitor);
    }
}

impl TraceTraitBase<ManagedChannel> {
    #[inline]
    pub unsafe fn trace_managed_channel(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const ManagedChannelVtable)).trace)(self_ as *const ManagedChannel, visitor);
    }
}

pub trait GetTraceDescriptor_2: Sized {
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor;
}

impl<T: Copy> GetTraceDescriptor_2 for TraceTraitBase<T>
where
    TraceTraitImpl<T>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitBase::<T>::get_trace_descriptor(self_)
    }
}

pub trait Trace: Sized {
    unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void);
}

#[cfg(feature = "unittests")]
impl<T: Copy> Trace for TraceTraitBase<T>
where
    T: concurrent_marking_unittest::Trace,
{
    #[inline(always)]
    unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void) { TraceTraitBase::<T>::trace(visitor, self_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type TraceTraitImpl10 = TraceTraitImpl<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl1 = TraceTraitImpl<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImpl3 = TraceTraitImpl<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImplLarge = TraceTraitImpl<GCedWithInlinedArray<SimpleGCedVtable<131072>>>;

#[cfg(feature = "unittests")]
pub type TraceTraitImplSmall = TraceTraitImpl<GCedWithInlinedArray<SimpleGCedVtable<64>>>;

impl TraceTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::trace_microtask_queue),
        }
    }
}

impl TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<microtask_queue::MicrotaskQueue>::trace_microtask_queue),
        }
    }
}

impl TraceTraitImpl<V8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_v8_console(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<V8Console>::trace_v8_console) }
    }
}

impl TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_command_line_api_scope_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_command_line_api_scope_data),
        }
    }
}

impl TraceTraitImpl<ManagedChannel> {
    #[inline]
    pub unsafe fn get_trace_descriptor_managed_channel(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ManagedChannel>::trace_managed_channel),
        }
    }
}

pub trait GetTraceDescriptor: Sized {
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor;
}

#[cfg(feature = "cppgc_benchmarks")]
impl GetTraceDescriptor for TraceTraitImpl<TreeNode> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<TreeNode>::get_trace_descriptor_tree_node(self_)
    }
}

#[cfg(feature = "cctest")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithCppHeapExternalJSRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithCppHeapExternalJSRef>::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(self_)
    }
}

#[cfg(feature = "samples")]
impl GetTraceDescriptor for TraceTraitImpl<Rope> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Rope>::get_trace_descriptor_rope(self_)
    }
}

#[cfg(feature = "cctest")]
impl GetTraceDescriptor for TraceTraitImpl<TestGarbagedCollectedData> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<TestGarbagedCollectedData>::get_trace_descriptor_test_garbaged_collected_data(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCed>::get_trace_descriptor_g_ced_const(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMembers> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members_const(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<MovableSampledGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<MovableSampledGCed>::get_trace_descriptor_movable_sampled_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<MovableSampledHolder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<MovableSampledHolder>::get_trace_descriptor_movable_sampled_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Child> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Child>::get_trace_descriptor_child(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Cloner> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_persistent(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<CompactableGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<CompactableGCed>::get_trace_descriptor_compactable_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl10 {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl10::get_trace_descriptor_compactable_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl1 {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl1::get_trace_descriptor_compactable_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl3 {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl3::get_trace_descriptor_compactable_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ConcurrentlyTraceable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ConcurrentlyTraceable>::get_trace_descriptor_concurrently_traceable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<DerivedGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<DerivedGCed>::get_trace_descriptor_derived_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<member_unittest::DerivedGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<member_unittest::DerivedGCed>::get_trace_descriptor_derived_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<DestructionCounter> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<DestructionCounter>::get_trace_descriptor_destruction_counter(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<DynamicallySizedObject> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<DynamicallySizedObject>::get_trace_descriptor_dynamically_sized_object(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronHolder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronHolder>::get_trace_descriptor_ephemeron_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronHolderForKeyWithCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronHolderForKeyWithCallback>::get_trace_descriptor_ephemeron_holder_for_key_with_callback(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronHolderWithMixins> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronHolderWithMixins>::get_trace_descriptor_ephemeron_holder_with_mixins(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ExpectAtomicPause> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ExpectAtomicPause>::get_trace_descriptor_expect_atomic_pause(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Foo> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Foo>::get_trace_descriptor_foo(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<liveness_broker_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<liveness_broker_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ephemeron_pair_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ephemeron_pair_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<marker_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<marker_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<member_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<member_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<concurrent_marking_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<concurrent_marking_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<prefinalizer_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<prefinalizer_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<marking_visitor_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<marking_visitor_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<marking_verifier_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<marking_verifier_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<testing_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<testing_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<visitor_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<visitor_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<cross_thread_persistent_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<cross_thread_persistent_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<write_barrier_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<write_barrier_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedVtable<131072>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedVtable<131072>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<heap_statistics_collector_unittest::GCed<1>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<heap_statistics_collector_unittest::GCed<1>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<sweeper_unittest::GCed<1>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<sweeper_unittest::GCed<1>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<sweeper_unittest::GCed<240>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<sweeper_unittest::GCed<240>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<sweeper_unittest::GCed<256>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<sweeper_unittest::GCed<256>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedVtable<8>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedVtable<8>>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedHolder<ConcurrentlyTraceable>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedHolder<ConcurrentlyTraceable>>::get_trace_descriptor_concurrently_traceable_g_ced_holder(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedHolder<concurrent_marking_unittest::GCed>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedHolder<concurrent_marking_unittest::GCed>>::get_trace_descriptor_g_ced_g_ced_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedHolder<GCedWithCallback>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedHolder<GCedWithCallback>>::get_trace_descriptor_g_ced_with_callback_g_ced_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedHolder<Mixin>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedHolder<Mixin>>::get_trace_descriptor_mixin(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedHolder<NotConcurrentlyTraceable>>::get_trace_descriptor_not_concurrently_traceable_g_ced_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<marker_unittest::GCedWithCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<marker_unittest::GCedWithCallback>::get_trace_descriptor_g_ced_with_callback(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithCallback>::get_trace_descriptor_g_ced_with_callback(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithCallbackAndChild> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithCallbackAndChild>::get_trace_descriptor_g_ced_with_callback_and_child(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithCompositeWithVtable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithCompositeWithVtable>::get_trace_descriptor_g_ced_with_composite_with_vtable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithConstWeakMember> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithConstWeakMember>::get_trace_descriptor_g_ced_with_const_weak_member(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithCustomWeakCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithCustomWeakCallback>::get_trace_descriptor_g_ced_with_custom_weak_callback(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithFinalizer> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithFinalizer>::get_trace_descriptor_g_ced_with_finalizer(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithInConstructionCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithInConstructionCallback>::get_trace_descriptor_g_ced_with_in_construction_callback(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImplLarge {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImplLarge::get_trace_descriptor_large_g_ced_with_inlined_array(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImplSmall {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImplSmall::get_trace_descriptor_small_g_ced_with_inlined_array(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMixin> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMixin>::get_trace_descriptor_g_ced_with_mixin(self_)
    }
}

#[cfg(feature = "cppgc_benchmarks")]
impl GetTraceDescriptor for TraceTraitImpl<trace_perf::GCedWithMixin> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<trace_perf::GCedWithMixin>::get_trace_descriptor_g_ced_with_mixin(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMixins> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMixins>::get_trace_descriptor_g_ced_with_mixins(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMultipleComposite> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMultipleComposite>::get_trace_descriptor_g_ced_with_multiple_composite(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMultipleCompositeUninitializedVtable>::get_trace_descriptor_g_ced_with_multiple_composite_uninitialized_vtable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMultipleMember<CompressedPointer>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMultipleMember<CompressedPointer>>::get_trace_descriptor_g_ced_with_multiple_member(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithMultipleMember<RawPointer>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithMultipleMember<RawPointer>>::get_trace_descriptor_g_ced_with_multiple_member(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Holder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Holder>::get_trace_descriptor_holder(self_)
    }
}

#[cfg(feature = "cppgc_benchmarks")]
impl GetTraceDescriptor for TraceTraitImpl<trace_perf::Holder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<trace_perf::Holder>::get_trace_descriptor_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<marking_verifier_unittest::Holder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<marking_verifier_unittest::Holder>::get_trace_descriptor_g_ced_with_callback_and_child_holder(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Major as i32 }>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::get_trace_descriptor_in_construction_with_young_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::get_trace_descriptor_in_construction_with_young_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<KeyWithCallback> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<KeyWithCallback>::get_trace_descriptor_key_with_callback(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<LargeSampledObject> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<LargeSampledObject>::get_trace_descriptor_large_sampled_object(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<LinkedNode> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<LinkedNode>::get_trace_descriptor_linked_node(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<MixinInstanceWithoutTrace> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<MixinInstanceWithoutTrace>::get_trace_descriptor_mixin_instance_without_trace(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<MutatingPrefinalizer> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<MutatingPrefinalizer>::get_trace_descriptor_mutating_prefinalizer(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<NestedInConstructionWithYoungRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<NestedInConstructionWithYoungRef>::get_trace_descriptor_nested_in_construction_with_young_ref(
            self_,
        )
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<NonTraceableGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<NonTraceableGCed>::get_trace_descriptor_non_traceable_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<NotConcurrentlyTraceable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<NotConcurrentlyTraceable>::get_trace_descriptor_not_concurrently_traceable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ObjectWithEphemeronPair> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ObjectWithEphemeronPair>::get_trace_descriptor_object_with_ephemeron_pair(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Parent> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Parent>::get_trace_descriptor_parent(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<PointsBack> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<PointsBack>::get_trace_descriptor_points_back(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SimpleGCedVtable<131072>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SimpleGCedVtable<131072>>::get_trace_descriptor_large_simple_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SimpleGCedVtable<16>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SimpleGCedVtable<16>>::get_trace_descriptor_simple_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SimpleGCedVtable<64>> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SimpleGCedVtable<64>>::get_trace_descriptor_small_simple_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SimpleGCedBase> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SimpleGCedBase>::get_trace_descriptor_simple_g_ced_base(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SimpleObject> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SimpleObject>::get_trace_descriptor_simple_object(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SubClass> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SubClass>::get_trace_descriptor_sub_class(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SubData> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SubData>::get_trace_descriptor_sub_data(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<SuperClass> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<SuperClass>::get_trace_descriptor_super_class(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<TraceCounter> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<TraceCounter>::get_trace_descriptor_trace_counter(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<TraceableGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<TraceableGCed>::get_trace_descriptor_traceable_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<WeakTableBacking> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<WeakTableBacking>::get_trace_descriptor_weak_table_backing(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<WeakTableHolder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<WeakTableHolder>::get_trace_descriptor_weak_table_holder(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedBase> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedBase>::get_trace_descriptor_g_ced_base(self_)
    }
}

#[cfg(feature = "shell")]
impl GetTraceDescriptor for TraceTraitImpl<D8Console> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<D8Console>::get_trace_descriptor_d8_console(self_)
    }
}

impl GetTraceDescriptor for TraceTraitImpl<MicrotaskQueue> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<MicrotaskQueue>::get_trace_descriptor_microtask_queue(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<BaseWithoutName> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<BaseWithoutName>::get_trace_descriptor_base_without_name(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ExternalDataWithJSRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ExternalDataWithJSRef>::get_trace_descriptor_external_data_with_js_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<unified_heap_snapshot_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<unified_heap_snapshot_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<unified_heap_unittest::GCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<unified_heap_unittest::GCed>::get_trace_descriptor_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithDynamicName> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithDynamicName>::get_trace_descriptor_g_ced_with_dynamic_name(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithHeapRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithHeapRef>::get_trace_descriptor_g_ced_with_heap_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithJSRef> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithJSRef>::get_trace_descriptor_g_ced_with_js_ref(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<ResettingPreFinalizer> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ResettingPreFinalizer>::get_trace_descriptor_resetting_pre_finalizer(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<Wrappable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<Wrappable>::get_trace_descriptor_wrappable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<young_unified_heap_unittest::Wrappable> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<young_unified_heap_unittest::Wrappable>::get_trace_descriptor_wrappable(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<WrappedContext> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<WrappedContext>::get_trace_descriptor_wrapped_context(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<WrappedData> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<WrappedData>::get_trace_descriptor_wrapped_data(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<unified_heap_snapshot_unittest::CompactableGCed>::get_trace_descriptor_compactable_g_ced(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<unified_heap_snapshot_unittest::CompactableHolder>::get_trace_descriptor_compactable_holder(
            self_,
        )
    }
}

#[cfg(feature = "testing")]
impl GetTraceDescriptor for TraceTraitImpl<DevToolsSession> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<DevToolsSession>::get_trace_descriptor_dev_tools_session(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronContainer> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronContainer>::get_trace_descriptor_ephemeron_container(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronKey> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronKey>::get_trace_descriptor_ephemeron_key(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<EphemeronValue> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<EphemeronValue>::get_trace_descriptor_ephemeron_value(self_)
    }
}

#[cfg(feature = "unittests")]
impl GetTraceDescriptor for TraceTraitImpl<GCedWithWeakMember> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<GCedWithWeakMember>::get_trace_descriptor_g_ced_with_weak_member(self_)
    }
}

impl GetTraceDescriptor for TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<microtask_queue::MicrotaskQueue>::get_trace_descriptor_microtask_queue(self_)
    }
}

impl GetTraceDescriptor for TraceTraitImpl<V8Console> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<V8Console>::get_trace_descriptor_v8_console(self_)
    }
}

impl GetTraceDescriptor for TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<CommandLineAPIScopeData>::get_trace_descriptor_command_line_api_scope_data(self_)
    }
}

impl GetTraceDescriptor for TraceTraitImpl<ManagedChannel> {
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl::<ManagedChannel>::get_trace_descriptor_managed_channel(self_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImplTrue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TraceTraitImplTrue<T> {
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::get_trace_descriptor(self_)
    }
}
