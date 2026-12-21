// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::visitor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_inspector::ManagedChannel;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue;
use crate::src::inspector::v8_console::{CommandLineAPIData, CommandLineAPIScopeData, TaskInfo, V8Console};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::GCedWithCppHeapExternalJSRef;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, ephemeron_pair_unittest, heap_page_unittest,
    heap_statistics_collector_unittest, liveness_broker_unittest, marker_unittest, marking_verifier_unittest,
    marking_visitor_unittest, member_unittest, persistent_family_unittest, prefinalizer_unittest, sweeper_unittest,
    testing_unittest, visitor_unittest, write_barrier_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTable, WeakTableBacking,
    WeakTableHolder,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause, Foo, GCedWithFinalizer};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{GCedWithDestructor, GCedWithInConstructionCallback};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, InlinedObject,
    InlinedObjectInner, Large, NestedInConstructionWithYoungRef, SimpleGCed, SimpleGCedBase, Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, Parent, TraceCounter,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedBase, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember, MixinInstanceWithoutTrace,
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
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

#[cfg(not(feature = "libv8.so"))]
/// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
/// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    /// Adjusted base pointer, i.e., the pointer to the class inheriting directly
    /// from GarbageCollected, of the object that is being traced.
    pub base_object_payload: Ptr<rt::c_void>,
    /// Callback for tracing the object.
    pub callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitFromInnerAddressImpl {
    pub _empty: u8,
}

/// Trait specifying how the garbage collector processes an object of type T.
///
/// Advanced users may override handling by creating a specialization for their
/// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> TraceTraitBase<T> {
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        <TraceTraitImpl<T> as GetTraceDescriptor>::get_trace_descriptor(self_)
    }

    #[inline]
    pub unsafe fn get_trace_descriptor_2(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitImplTrue::<T>::get_trace_descriptor(self_)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_visitor<U: Copy>(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        U: Trace,
    {
        self_.cast::<U>().cast::<U>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_visitor_2(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        T: DynTrace,
    {
        self_.cast::<T>().dyn_trace(visitor);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace_visitor_4(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithDestructor>().trace(visitor);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace_visitor_5(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCed>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl TraceTraitBase<GCedWithMembers> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<GCedWithMembers>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32, const M: usize> TraceTraitBase<CompactableHolder<N, M>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<CompactableHolder<N, M>>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> TraceTraitBase<GCedHolder<T>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        self_.cast::<GCedHolder<T>>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> TraceTraitBase<GCedWithInlinedArray<SimpleGCed<N>>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        self_.cast::<GCedWithInlinedArray<SimpleGCed<N>>>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> TraceTraitBase<GCedWithMultipleMember<T>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        GCedWithMultipleMember<T>: TraceWithVisitor,
    {
        <GCedWithMultipleMember<T> as TraceWithVisitor>::trace(&self_.cast::<GCedWithMultipleMember<T>>(), visitor);
    }
}

#[cfg(feature = "unittests")]
impl<const N: i32> TraceTraitBase<InConstructionWithYoungRef<N>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<InConstructionWithYoungRef<N>>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> TraceTraitBase<InlinedObjectInner<SimpleGCed<N>>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        self_.cast::<InlinedObjectInner<SimpleGCed<N>>>().trace(visitor);
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> TraceTraitBase<InlinedObject<SimpleGCed<N>>> {
    #[inline]
    pub unsafe fn trace_visitor_3(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>)
    where
        TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
    {
        self_.cast::<InlinedObject<SimpleGCed<N>>>().trace(visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<MicrotaskQueue> {
    pub unsafe fn trace_plain_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<GCedBuffer> {
    pub unsafe fn trace_plain_g_ced_buffer(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<CppGCManagedWrapper> {
    pub unsafe fn trace_plain_cpp_gc_managed_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<EmbedderDataSlotWrapper> {
    pub unsafe fn trace_plain_embedder_data_slot_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ExternalStringResourceWrapper> {
    pub unsafe fn trace_plain_external_string_resource_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<microtask_queue::MicrotaskQueue>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_plain_microtask_queue(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_microtask_queue(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn trace_wasm_memory_map_descriptor(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<WasmMemoryMapDescriptor>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_plain_wasm_memory_map_descriptor(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_wasm_memory_map_descriptor(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ChannelWrapper> {
    pub unsafe fn trace_plain_channel_wrapper(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<ManagedChannel>(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<TaskInfo> {
    pub unsafe fn trace_plain_task_info(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<TaskInfo>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CommandLineAPIData> {
    #[inline]
    pub unsafe fn trace_command_line_api_data(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<CommandLineAPIData>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_plain_command_line_api_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_command_line_api_data(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn trace_command_line_api_scope_data(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<CommandLineAPIScopeData>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_plain_command_line_api_scope_data(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_command_line_api_scope_data(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<V8Console> {
    #[inline]
    pub unsafe fn trace_v8_console(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<V8Console>().trace(visitor);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trace_plain_v8_console(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_v8_console(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ManagedChannel> {
    pub unsafe fn trace_plain_managed_channel(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor_2(Ptr::new(p0), Ptr::new(p1))
    }
}

pub trait GetTraceDescriptor: Sized {
    unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor;
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> visitor::GetTraceDescriptor for TraceTraitBase<T>
where
    TraceTraitImpl<T>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitBase::<T>::get_trace_descriptor(self_)
    }
}

pub trait Trace: Sized {
    unsafe fn trace(&self, p1: Ptr<Visitor>);
}

pub trait DynTrace: Sized {
    unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>);
}

pub trait TraceWithVisitor: Sized {
    unsafe fn trace(&self, visitor: Ptr<Visitor>);
}

#[cfg(feature = "unittests")]
rt::forward!(TraceTraitBase<Composite> as visitor::Trace: trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) = Self::trace_composite);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitBase<CompositeWithVtable> as visitor::Trace: trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) = Self::trace_composite_with_vtable);

#[cfg(feature = "unittests")]
impl<const N: usize> visitor::Trace for TraceTraitBase<InlinedObjectInner<SimpleGCed<N>>>
where
    TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        TraceTraitBase::<InlinedObjectInner<SimpleGCed<N>>>::trace_visitor_3(visitor, self_)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize> visitor::Trace for TraceTraitBase<InlinedObject<SimpleGCed<N>>>
where
    TraceTraitImpl<SimpleGCed<N>>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        TraceTraitBase::<InlinedObject<SimpleGCed<N>>>::trace_visitor_3(visitor, self_)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TraceTraitBase<write_barrier_unittest::InlinedObject> as visitor::Trace: trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) = Self::trace_inlined_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitBase<WeakTable> as visitor::Trace: trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) = Self::trace_weak_table);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::trace_plain_microtask_queue),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<microtask_queue::MicrotaskQueue>::trace_plain_microtask_queue),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<V8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_v8_console(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<V8Console>::trace_plain_v8_console),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_command_line_api_scope_data(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_plain_command_line_api_scope_data),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<ManagedChannel> {
    #[inline]
    pub unsafe fn get_trace_descriptor_managed_channel(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ManagedChannel>::trace_plain_managed_channel),
        }
    }
}

#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<TreeNode> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_tree_node);
#[cfg(feature = "cctest")]
rt::forward!(TraceTraitImpl<GCedWithCppHeapExternalJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref);
#[cfg(feature = "samples")]
rt::forward!(TraceTraitImpl<Rope> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_rope);
#[cfg(feature = "cctest")]
rt::forward!(TraceTraitImpl<TestGarbagedCollectedData> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_test_garbaged_collected_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<persistent_family_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_const);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMembers> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_members_const);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MovableSampledGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_movable_sampled_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MovableSampledHolder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_movable_sampled_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Child> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_child);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Cloner> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_cloner_persistent);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<10, 10>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<1, 1>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<3, 3>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ConcurrentlyTraceable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_concurrently_traceable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DerivedGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_derived_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<member_unittest::DerivedGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_derived_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DestructionCounter> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_destruction_counter);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DynamicallySizedObject> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_dynamically_sized_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolderForKeyWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_holder_for_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolderWithMixins> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_holder_with_mixins);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ExpectAtomicPause> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_expect_atomic_pause);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Foo> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_foo);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<concurrent_marking_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<cross_thread_persistent_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<liveness_broker_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<prefinalizer_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ephemeron_pair_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<testing_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_visitor_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<visitor_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<write_barrier_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marker_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<member_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_verifier_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_page_unittest::GCed<131072>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<1>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_statistics_collector_unittest::GCed<1>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<240>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<256>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_page_unittest::GCed<8>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<ConcurrentlyTraceable>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_concurrently_traceable_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<concurrent_marking_unittest::GCed>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<GCedWithCallback>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_callback_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<Mixin>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_mixin);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<NotConcurrentlyTraceable>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_not_concurrently_traceable_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marker_unittest::GCedWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCallbackAndChild> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_callback_and_child);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithComposite> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_composite);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCompositeWithVtable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_composite_with_vtable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithConstWeakMember> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_const_weak_member);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCustomWeakCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_custom_weak_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithFinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_finalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInConstructionCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_in_construction_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInlinedArray<Large>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_large_g_ced_with_inlined_array);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInlinedArray<Small>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_small_g_ced_with_inlined_array);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<GCedWithMixin> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_mixin);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<prefinalizer_unittest::GCedWithMixin> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_mixin);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMixins> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_mixins);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleComposite> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_multiple_composite);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleCompositeUninitializedVtable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_multiple_composite_uninitialized_vtable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleMember<CompressedPointer>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_multiple_member);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleMember<RawPointer>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_multiple_member);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<Holder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marker_unittest::Holder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_verifier_unittest::Holder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_callback_and_child_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Major as i32 }>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_in_construction_with_young_ref_major);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_in_construction_with_young_ref_minor);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<KeyWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<LargeSampledObject> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_large_sampled_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<LinkedNode> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_linked_node);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MixinInstanceWithoutTrace> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_mixin_instance_without_trace);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MutatingPrefinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_mutating_prefinalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NestedInConstructionWithYoungRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_nested_in_construction_with_young_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NonTraceableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_non_traceable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NotConcurrentlyTraceable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_not_concurrently_traceable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ObjectWithEphemeronPair> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_object_with_ephemeron_pair);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Parent> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_parent);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<PointsBack> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_points_back);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Large> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_large_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleGCed<16>> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Small> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_small_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleGCedBase> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_simple_g_ced_base);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleObject> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_simple_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SubClass> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_sub_class);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SubData> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_sub_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SuperClass> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_super_class);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<TraceCounter> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_trace_counter);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<TraceableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_traceable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WeakTableBacking> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_weak_table_backing);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WeakTableHolder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_weak_table_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedBase> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_base);
#[cfg(feature = "shell")]
rt::forward!(TraceTraitImpl<D8Console> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_d8_console);
rt::forward!(TraceTraitImpl<MicrotaskQueue> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_microtask_queue);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<BaseWithoutName> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_base_without_name);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ExternalDataWithJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_external_data_with_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithDynamicName> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_dynamic_name);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithHeapRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_heap_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ResettingPreFinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_resetting_pre_finalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Wrappable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_wrappable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<young_unified_heap_unittest::Wrappable> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_wrappable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WrappedContext> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_wrapped_context);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WrappedData> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_wrapped_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::CompactableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::CompactableHolder> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_compactable_holder);
#[cfg(feature = "testing")]
rt::forward!(TraceTraitImpl<DevToolsSession> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_dev_tools_session);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronContainer> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_container);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronKey> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_key);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronValue> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_ephemeron_value);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithWeakMember> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_g_ced_with_weak_member);
rt::forward!(TraceTraitImpl<microtask_queue::MicrotaskQueue> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_microtask_queue);
rt::forward!(TraceTraitImpl<V8Console> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_v8_console);
rt::forward!(TraceTraitImpl<CommandLineAPIScopeData> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_command_line_api_scope_data);
rt::forward!(TraceTraitImpl<ManagedChannel> as GetTraceDescriptor: get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor = Self::get_trace_descriptor_managed_channel);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImplTrue<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> TraceTraitImplTrue<T> {
    #[inline]
    pub unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::get_trace_descriptor(self_)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/trace_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
