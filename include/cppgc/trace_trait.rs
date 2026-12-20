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
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::GCedWithCppHeapExternalJSRef;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::trace_perf;
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
#[cfg(feature = "samples")]
use crate::samples::cppgc::hello_world::Rope;
#[cfg(feature = "shell")]
use crate::src::d8::d8_console::D8Console;
#[cfg(feature = "testing")]
use crate::test_::inspector::devtools_session::DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::heap::cppgc::minor_gc_unittest::NestedInConstructionWithYoungRef;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, ephemeron_pair_unittest, heap_page_unittest,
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
    GCedWithInlinedArray, InConstructionWithYoungRef, Large, SimpleGCed, SimpleGCedBase, Small,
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
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{GCType, GCedWithCustomWeakCallback};

#[cfg(not(feature = "libv8.so"))]
/// Describes how to trace an object, i.e., how to visit all Oilpan-relevant
/// fields of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceDescriptor {
    /// Adjusted base pointer, i.e., the pointer to the class inheriting directly
    /// from GarbageCollected, of the object that is being traced.
    pub base_object_payload: *const rt::c_void,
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TraceTraitBase<T> {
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

    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void)
    where
        T: Trace,
    {
        <T as Trace>::trace(self_ as *const T, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: *mut Visitor, self_: *const rt::c_void) {
        MicrotaskQueue::dyn_trace(self_ as *const MicrotaskQueue, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<GCedBuffer> {
    #[inline]
    pub unsafe fn trace_g_ced_buffer(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn trace_cpp_gc_managed_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn trace_embedder_data_slot_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn trace_external_string_resource_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn trace_microtask_queue(visitor: *mut Visitor, self_: *const rt::c_void) {
        microtask_queue::MicrotaskQueue::trace(self_ as *const microtask_queue::MicrotaskQueue, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn trace_wasm_memory_map_descriptor(visitor: *mut Visitor, self_: *const rt::c_void) {
        WasmMemoryMapDescriptor::trace(self_ as *const WasmMemoryMapDescriptor, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ChannelWrapper> {
    #[inline]
    pub unsafe fn trace_channel_wrapper(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedChannel::trace(self_ as *const ManagedChannel, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<TaskInfo> {
    #[inline]
    pub unsafe fn trace_task_info(visitor: *mut Visitor, self_: *const rt::c_void) {
        TaskInfo::trace(self_ as *const TaskInfo, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<CommandLineAPIData> {
    #[inline]
    pub unsafe fn trace_command_line_api_data(visitor: *mut Visitor, self_: *const rt::c_void) {
        CommandLineAPIData::trace(self_ as *const CommandLineAPIData, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn trace_command_line_api_scope_data(visitor: *mut Visitor, self_: *const rt::c_void) {
        CommandLineAPIScopeData::trace(self_ as *const CommandLineAPIScopeData, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<V8Console> {
    #[inline]
    pub unsafe fn trace_v8_console(visitor: *mut Visitor, self_: *const rt::c_void) {
        V8Console::trace(self_ as *const V8Console, visitor);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitBase<ManagedChannel> {
    #[inline]
    pub unsafe fn trace_managed_channel(visitor: *mut Visitor, self_: *const rt::c_void) {
        ManagedChannel::dyn_trace(self_ as *const ManagedChannel, visitor);
    }
}

pub trait GetTraceDescriptor: Sized {
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor;
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> visitor::GetTraceDescriptor for TraceTraitBase<T>
where
    TraceTraitImpl<T>: GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitBase::<T>::get_trace_descriptor(self_)
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait Trace: Sized {
    unsafe fn trace(this: *const Self, v: *mut Visitor);
}

impl<T: Copy> visitor::Trace for TraceTraitBase<T>
where
    T: Trace,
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

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<MicrotaskQueue>::trace_microtask_queue),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<microtask_queue::MicrotaskQueue> {
    #[inline]
    pub unsafe fn get_trace_descriptor_microtask_queue(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<microtask_queue::MicrotaskQueue>::trace_microtask_queue),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<V8Console> {
    #[inline]
    pub unsafe fn get_trace_descriptor_v8_console(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<V8Console>::trace_v8_console) }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<CommandLineAPIScopeData> {
    #[inline]
    pub unsafe fn get_trace_descriptor_command_line_api_scope_data(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<CommandLineAPIScopeData>::trace_command_line_api_scope_data),
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TraceTraitImpl<ManagedChannel> {
    #[inline]
    pub unsafe fn get_trace_descriptor_managed_channel(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<ManagedChannel>::trace_managed_channel),
        }
    }
}

#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<TreeNode> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<TreeNode>::get_trace_descriptor_tree_node);
#[cfg(feature = "cctest")]
rt::forward!(TraceTraitImpl<GCedWithCppHeapExternalJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithCppHeapExternalJSRef>::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref);
#[cfg(feature = "samples")]
rt::forward!(TraceTraitImpl<Rope> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Rope>::get_trace_descriptor_rope);
#[cfg(feature = "cctest")]
rt::forward!(TraceTraitImpl<TestGarbagedCollectedData> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<TestGarbagedCollectedData>::get_trace_descriptor_test_garbaged_collected_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCed>::get_trace_descriptor_g_ced_const);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMembers> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members_const);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MovableSampledGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<MovableSampledGCed>::get_trace_descriptor_movable_sampled_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MovableSampledHolder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<MovableSampledHolder>::get_trace_descriptor_movable_sampled_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Child> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Child>::get_trace_descriptor_child);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Cloner> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Cloner>::get_trace_descriptor_cloner_persistent);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<CompactableGCed>::get_trace_descriptor_compactable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<10, 10>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<CompactableHolder<10, 10>>::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<1, 1>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<CompactableHolder<1, 1>>::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<CompactableHolder<3, 3>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<CompactableHolder<3, 3>>::get_trace_descriptor_compactable_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ConcurrentlyTraceable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ConcurrentlyTraceable>::get_trace_descriptor_concurrently_traceable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DerivedGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<DerivedGCed>::get_trace_descriptor_derived_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<member_unittest::DerivedGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<member_unittest::DerivedGCed>::get_trace_descriptor_derived_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DestructionCounter> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<DestructionCounter>::get_trace_descriptor_destruction_counter);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<DynamicallySizedObject> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<DynamicallySizedObject>::get_trace_descriptor_dynamically_sized_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronHolder>::get_trace_descriptor_ephemeron_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolderForKeyWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronHolderForKeyWithCallback>::get_trace_descriptor_ephemeron_holder_for_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronHolderWithMixins> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronHolderWithMixins>::get_trace_descriptor_ephemeron_holder_with_mixins);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ExpectAtomicPause> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ExpectAtomicPause>::get_trace_descriptor_expect_atomic_pause);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Foo> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Foo>::get_trace_descriptor_foo);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<liveness_broker_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<liveness_broker_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ephemeron_pair_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ephemeron_pair_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marker_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<marker_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<member_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<member_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<concurrent_marking_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<concurrent_marking_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<prefinalizer_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<prefinalizer_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_visitor_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<marking_visitor_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_verifier_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<marking_verifier_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<testing_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<testing_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<visitor_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<visitor_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<cross_thread_persistent_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<cross_thread_persistent_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<write_barrier_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<write_barrier_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_page_unittest::GCed<131072>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<heap_page_unittest::GCed<131072>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_statistics_collector_unittest::GCed<1>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<heap_statistics_collector_unittest::GCed<1>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<1>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<sweeper_unittest::GCed<1>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<240>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<sweeper_unittest::GCed<240>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<sweeper_unittest::GCed<256>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<sweeper_unittest::GCed<256>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<heap_page_unittest::GCed<8>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<heap_page_unittest::GCed<8>>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<ConcurrentlyTraceable>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedHolder<ConcurrentlyTraceable>>::get_trace_descriptor_concurrently_traceable_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<concurrent_marking_unittest::GCed>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedHolder<concurrent_marking_unittest::GCed>>::get_trace_descriptor_g_ced_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<GCedWithCallback>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedHolder<GCedWithCallback>>::get_trace_descriptor_g_ced_with_callback_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<Mixin>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedHolder<Mixin>>::get_trace_descriptor_mixin);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedHolder<NotConcurrentlyTraceable>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedHolder<NotConcurrentlyTraceable>>::get_trace_descriptor_not_concurrently_traceable_g_ced_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marker_unittest::GCedWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<marker_unittest::GCedWithCallback>::get_trace_descriptor_g_ced_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithCallback>::get_trace_descriptor_g_ced_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCallbackAndChild> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithCallbackAndChild>::get_trace_descriptor_g_ced_with_callback_and_child);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCompositeWithVtable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithCompositeWithVtable>::get_trace_descriptor_g_ced_with_composite_with_vtable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithConstWeakMember> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithConstWeakMember>::get_trace_descriptor_g_ced_with_const_weak_member);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithCustomWeakCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithCustomWeakCallback>::get_trace_descriptor_g_ced_with_custom_weak_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithFinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithFinalizer>::get_trace_descriptor_g_ced_with_finalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInConstructionCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithInConstructionCallback>::get_trace_descriptor_g_ced_with_in_construction_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInlinedArray<Large>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithInlinedArray<Large>>::get_trace_descriptor_large_g_ced_with_inlined_array);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithInlinedArray<Small>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithInlinedArray<Small>>::get_trace_descriptor_small_g_ced_with_inlined_array);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMixin> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMixin>::get_trace_descriptor_g_ced_with_mixin);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<trace_perf::GCedWithMixin> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<trace_perf::GCedWithMixin>::get_trace_descriptor_g_ced_with_mixin);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMixins> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMixins>::get_trace_descriptor_g_ced_with_mixins);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleComposite> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMultipleComposite>::get_trace_descriptor_g_ced_with_multiple_composite);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleCompositeUninitializedVtable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMultipleCompositeUninitializedVtable>::get_trace_descriptor_g_ced_with_multiple_composite_uninitialized_vtable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleMember<CompressedPointer>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMultipleMember<CompressedPointer>>::get_trace_descriptor_g_ced_with_multiple_member);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithMultipleMember<RawPointer>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithMultipleMember<RawPointer>>::get_trace_descriptor_g_ced_with_multiple_member);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Holder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Holder>::get_trace_descriptor_holder);
#[cfg(feature = "cppgc_benchmarks")]
rt::forward!(TraceTraitImpl<trace_perf::Holder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<trace_perf::Holder>::get_trace_descriptor_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<marking_verifier_unittest::Holder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<marking_verifier_unittest::Holder>::get_trace_descriptor_g_ced_with_callback_and_child_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Major as i32 }>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>::get_trace_descriptor_in_construction_with_young_ref_major);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<InConstructionWithYoungRef<{ GCType::Minor as i32 }>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>::get_trace_descriptor_in_construction_with_young_ref_minor);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<KeyWithCallback> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<KeyWithCallback>::get_trace_descriptor_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<LargeSampledObject> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<LargeSampledObject>::get_trace_descriptor_large_sampled_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<LinkedNode> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<LinkedNode>::get_trace_descriptor_linked_node);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MixinInstanceWithoutTrace> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<MixinInstanceWithoutTrace>::get_trace_descriptor_mixin_instance_without_trace);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<MutatingPrefinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<MutatingPrefinalizer>::get_trace_descriptor_mutating_prefinalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NestedInConstructionWithYoungRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<NestedInConstructionWithYoungRef>::get_trace_descriptor_nested_in_construction_with_young_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NonTraceableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<NonTraceableGCed>::get_trace_descriptor_non_traceable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<NotConcurrentlyTraceable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<NotConcurrentlyTraceable>::get_trace_descriptor_not_concurrently_traceable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ObjectWithEphemeronPair> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ObjectWithEphemeronPair>::get_trace_descriptor_object_with_ephemeron_pair);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Parent> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Parent>::get_trace_descriptor_parent);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<PointsBack> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<PointsBack>::get_trace_descriptor_points_back);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Large> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Large>::get_trace_descriptor_large_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleGCed<16>> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SimpleGCed<16>>::get_trace_descriptor_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Small> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Small>::get_trace_descriptor_small_simple_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleGCedBase> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SimpleGCedBase>::get_trace_descriptor_simple_g_ced_base);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SimpleObject> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SimpleObject>::get_trace_descriptor_simple_object);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SubClass> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SubClass>::get_trace_descriptor_sub_class);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SubData> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SubData>::get_trace_descriptor_sub_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<SuperClass> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<SuperClass>::get_trace_descriptor_super_class);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<TraceCounter> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<TraceCounter>::get_trace_descriptor_trace_counter);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<TraceableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<TraceableGCed>::get_trace_descriptor_traceable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WeakTableBacking> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<WeakTableBacking>::get_trace_descriptor_weak_table_backing);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WeakTableHolder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<WeakTableHolder>::get_trace_descriptor_weak_table_holder);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedBase> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedBase>::get_trace_descriptor_g_ced_base);
#[cfg(feature = "shell")]
rt::forward!(TraceTraitImpl<D8Console> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<D8Console>::get_trace_descriptor_d8_console);
rt::forward!(TraceTraitImpl<MicrotaskQueue> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<MicrotaskQueue>::get_trace_descriptor_microtask_queue);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<BaseWithoutName> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<BaseWithoutName>::get_trace_descriptor_base_without_name);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ExternalDataWithJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ExternalDataWithJSRef>::get_trace_descriptor_external_data_with_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<unified_heap_snapshot_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_unittest::GCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<unified_heap_unittest::GCed>::get_trace_descriptor_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<unified_heap_snapshot_unittest::GCedWithCppHeapExternalJSRef>::get_trace_descriptor_g_ced_with_cpp_heap_external_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithDynamicName> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithDynamicName>::get_trace_descriptor_g_ced_with_dynamic_name);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithHeapRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithHeapRef>::get_trace_descriptor_g_ced_with_heap_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithJSRef> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithJSRef>::get_trace_descriptor_g_ced_with_js_ref);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<ResettingPreFinalizer> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ResettingPreFinalizer>::get_trace_descriptor_resetting_pre_finalizer);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<Wrappable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<Wrappable>::get_trace_descriptor_wrappable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<young_unified_heap_unittest::Wrappable> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<young_unified_heap_unittest::Wrappable>::get_trace_descriptor_wrappable);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WrappedContext> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<WrappedContext>::get_trace_descriptor_wrapped_context);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<WrappedData> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<WrappedData>::get_trace_descriptor_wrapped_data);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::CompactableGCed> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<unified_heap_snapshot_unittest::CompactableGCed>::get_trace_descriptor_compactable_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<unified_heap_snapshot_unittest::CompactableHolder> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<unified_heap_snapshot_unittest::CompactableHolder>::get_trace_descriptor_compactable_holder);
#[cfg(feature = "testing")]
rt::forward!(TraceTraitImpl<DevToolsSession> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<DevToolsSession>::get_trace_descriptor_dev_tools_session);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronContainer> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronContainer>::get_trace_descriptor_ephemeron_container);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronKey> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronKey>::get_trace_descriptor_ephemeron_key);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<EphemeronValue> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<EphemeronValue>::get_trace_descriptor_ephemeron_value);
#[cfg(feature = "unittests")]
rt::forward!(TraceTraitImpl<GCedWithWeakMember> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<GCedWithWeakMember>::get_trace_descriptor_g_ced_with_weak_member);
rt::forward!(TraceTraitImpl<microtask_queue::MicrotaskQueue> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<microtask_queue::MicrotaskQueue>::get_trace_descriptor_microtask_queue);
rt::forward!(TraceTraitImpl<V8Console> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<V8Console>::get_trace_descriptor_v8_console);
rt::forward!(TraceTraitImpl<CommandLineAPIScopeData> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<CommandLineAPIScopeData>::get_trace_descriptor_command_line_api_scope_data);
rt::forward!(TraceTraitImpl<ManagedChannel> as GetTraceDescriptor: get_trace_descriptor(self_: *const rt::c_void) -> TraceDescriptor = TraceTraitImpl::<ManagedChannel>::get_trace_descriptor_managed_channel);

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

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/trace_trait.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
