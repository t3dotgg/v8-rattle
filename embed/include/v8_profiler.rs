// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-profiler.h
// What libv8.so has in another form than include/v8_profiler.rs, or alone.

use super::*;

impl CpuProfileSource {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Internal as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamVtable {
    pub destroy: unsafe extern "C" fn(*mut OutputStream),
    pub delete: unsafe extern "C" fn(*mut OutputStream),
    pub end_of_stream: unsafe extern "C" fn(*mut OutputStream),
    pub get_chunk_size: unsafe extern "C" fn(*mut OutputStream) -> i32,
    pub write_ascii_chunk: unsafe extern "C" fn(*mut OutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe extern "C" fn(*mut OutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

unsafe extern "C" fn output_stream_vtable_destroy(p0: *mut OutputStream) { OutputStream::destroy(p0) }

unsafe extern "C" fn output_stream_vtable_delete(p0: *mut OutputStream) {
    OutputStream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn output_stream_vtable_end_of_stream(p0: *mut OutputStream) { rt::pure_virtual() }

unsafe extern "C" fn output_stream_vtable_get_chunk_size(p0: *mut OutputStream) -> i32 {
    OutputStream::get_chunk_size(p0)
}

unsafe extern "C" fn output_stream_vtable_write_ascii_chunk(p0: *mut OutputStream, p1: *mut i8, p2: i32) -> u32 {
    rt::pure_virtual()
}

unsafe extern "C" fn output_stream_vtable_write_heap_stats_chunk(
    p0: *mut OutputStream,
    p1: *mut HeapStatsUpdate,
    p2: i32,
) -> u32 {
    OutputStream::write_heap_stats_chunk(p0, p1, p2) as u32
}

pub static OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<OutputStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OutputStreamVtable {
        destroy: output_stream_vtable_destroy,
        delete: output_stream_vtable_delete,
        end_of_stream: output_stream_vtable_end_of_stream,
        get_chunk_size: output_stream_vtable_get_chunk_size,
        write_ascii_chunk: output_stream_vtable_write_ascii_chunk,
        write_heap_stats_chunk: output_stream_vtable_write_heap_stats_chunk,
    },
},));

impl CpuProfileSerializationFormat {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::JSON as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CpuProfilingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::CallerLineNumbers as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CpuProfilingNamingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DebugNaming as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CpuProfilingLoggingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::EagerLogging as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut DiscardedSamplesDelegate),
    pub delete: unsafe extern "C" fn(*mut DiscardedSamplesDelegate),
    pub notify: unsafe extern "C" fn(*mut DiscardedSamplesDelegate),
}

unsafe extern "C" fn discarded_samples_delegate_vtable_destroy(p0: *mut DiscardedSamplesDelegate) {
    DiscardedSamplesDelegate::destroy(p0)
}

unsafe extern "C" fn discarded_samples_delegate_vtable_delete(p0: *mut DiscardedSamplesDelegate) {
    DiscardedSamplesDelegate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn discarded_samples_delegate_vtable_notify(p0: *mut DiscardedSamplesDelegate) { rt::pure_virtual() }

pub static DISCARDED_SAMPLES_DELEGATE_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardedSamplesDelegateVtable {
            destroy: discarded_samples_delegate_vtable_destroy,
            delete: discarded_samples_delegate_vtable_delete,
            notify: discarded_samples_delegate_vtable_notify,
        },
    },));

impl HeapSnapshotSerializationFormat {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::JSON as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivityControlVtable {
    pub destroy: unsafe extern "C" fn(*mut ActivityControl),
    pub delete: unsafe extern "C" fn(*mut ActivityControl),
    pub report_progress_value: unsafe extern "C" fn(*mut ActivityControl, u32, u32) -> u32,
}

unsafe extern "C" fn activity_control_vtable_destroy(p0: *mut ActivityControl) { ActivityControl::destroy(p0) }

unsafe extern "C" fn activity_control_vtable_delete(p0: *mut ActivityControl) {
    ActivityControl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn activity_control_vtable_report_progress_value(p0: *mut ActivityControl, p1: u32, p2: u32) -> u32 {
    rt::pure_virtual()
}

pub static ACTIVITY_CONTROL_VTABLE: rt::Const<(rt::VTable<ActivityControlVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActivityControlVtable {
        destroy: activity_control_vtable_destroy,
        delete: activity_control_vtable_delete,
        report_progress_value: activity_control_vtable_report_progress_value,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileVtable {
    pub get_root_node: unsafe extern "C" fn(*mut AllocationProfile) -> *mut AllocationProfileNode,
    pub get_samples: unsafe extern "C" fn(
        *mut AllocationProfile,
    )
        -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
    pub destroy: unsafe extern "C" fn(*mut AllocationProfile),
    pub delete: unsafe extern "C" fn(*mut AllocationProfile),
}

unsafe extern "C" fn allocation_profile_vtable_get_root_node(p0: *mut AllocationProfile) -> *mut AllocationProfileNode {
    rt::pure_virtual()
}

unsafe extern "C" fn allocation_profile_vtable_get_samples(
    p0: *mut AllocationProfile,
) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>> {
    rt::pure_virtual()
}

unsafe extern "C" fn allocation_profile_vtable_destroy(p0: *mut AllocationProfile) { AllocationProfile::destroy(p0) }

unsafe extern "C" fn allocation_profile_vtable_delete(p0: *mut AllocationProfile) {
    AllocationProfile::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static ALLOCATION_PROFILE_VTABLE: rt::Const<(rt::VTable<AllocationProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationProfileVtable {
            get_root_node: allocation_profile_vtable_get_root_node,
            get_samples: allocation_profile_vtable_get_samples,
            destroy: allocation_profile_vtable_destroy,
            delete: allocation_profile_vtable_delete,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphNodeVtable {
    pub destroy: unsafe extern "C" fn(*mut EmbedderGraphNode),
    pub delete: unsafe extern "C" fn(*mut EmbedderGraphNode),
    pub name: unsafe extern "C" fn(*mut EmbedderGraphNode) -> *const i8,
    pub size_in_bytes: unsafe extern "C" fn(*mut EmbedderGraphNode) -> usize,
    pub wrapper_node: unsafe extern "C" fn(*mut EmbedderGraphNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe extern "C" fn(*mut EmbedderGraphNode) -> bool,
    pub is_embedder_node: unsafe extern "C" fn(*mut EmbedderGraphNode) -> bool,
    pub name_prefix: unsafe extern "C" fn(*mut EmbedderGraphNode) -> *const i8,
    pub get_native_object: unsafe extern "C" fn(*mut EmbedderGraphNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe extern "C" fn(*mut EmbedderGraphNode) -> u8,
    pub get_address: unsafe extern "C" fn(*mut EmbedderGraphNode) -> *const rt::c_void,
}

unsafe extern "C" fn embedder_graph_node_vtable_destroy(p0: *mut EmbedderGraphNode) { EmbedderGraphNode::destroy(p0) }

unsafe extern "C" fn embedder_graph_node_vtable_delete(p0: *mut EmbedderGraphNode) {
    EmbedderGraphNode::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn embedder_graph_node_vtable_name(p0: *mut EmbedderGraphNode) -> *const i8 { rt::pure_virtual() }

unsafe extern "C" fn embedder_graph_node_vtable_size_in_bytes(p0: *mut EmbedderGraphNode) -> usize {
    rt::pure_virtual()
}

unsafe extern "C" fn embedder_graph_node_vtable_wrapper_node(p0: *mut EmbedderGraphNode) -> *mut EmbedderGraphNode {
    EmbedderGraphNode::wrapper_node(p0)
}

unsafe extern "C" fn embedder_graph_node_vtable_is_root_node(p0: *mut EmbedderGraphNode) -> bool {
    EmbedderGraphNode::is_root_node(p0)
}

unsafe extern "C" fn embedder_graph_node_vtable_is_embedder_node(p0: *mut EmbedderGraphNode) -> bool {
    EmbedderGraphNode::is_embedder_node(p0)
}

unsafe extern "C" fn embedder_graph_node_vtable_name_prefix(p0: *mut EmbedderGraphNode) -> *const i8 {
    EmbedderGraphNode::name_prefix(p0)
}

unsafe extern "C" fn embedder_graph_node_vtable_get_native_object(p0: *mut EmbedderGraphNode) -> *mut rt::c_void {
    EmbedderGraphNode::get_native_object(p0)
}

unsafe extern "C" fn embedder_graph_node_vtable_get_detachedness(p0: *mut EmbedderGraphNode) -> u8 {
    EmbedderGraphNode::get_detachedness(p0) as u8
}

unsafe extern "C" fn embedder_graph_node_vtable_get_address(p0: *mut EmbedderGraphNode) -> *const rt::c_void {
    EmbedderGraphNode::get_address(p0)
}

pub static EMBEDDER_GRAPH_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderGraphNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraphNodeVtable {
            destroy: embedder_graph_node_vtable_destroy,
            delete: embedder_graph_node_vtable_delete,
            name: embedder_graph_node_vtable_name,
            size_in_bytes: embedder_graph_node_vtable_size_in_bytes,
            wrapper_node: embedder_graph_node_vtable_wrapper_node,
            is_root_node: embedder_graph_node_vtable_is_root_node,
            is_embedder_node: embedder_graph_node_vtable_is_embedder_node,
            name_prefix: embedder_graph_node_vtable_name_prefix,
            get_native_object: embedder_graph_node_vtable_get_native_object,
            get_detachedness: embedder_graph_node_vtable_get_detachedness,
            get_address: embedder_graph_node_vtable_get_address,
        },
    },));

impl EmbedderGraph {
    /// Adds an edge that represents a weak reference from the given
    /// node |from| to the given node |to|. The nodes must be added to the graph
    /// before calling this function.
    ///
    /// If name is nullptr, the edge will have auto-increment indexes, otherwise
    /// it will be named accordingly.
    #[inline]
    pub unsafe fn add_weak_edge(
        this: *mut Self,
        from: *mut EmbedderGraphNode,
        to: *mut EmbedderGraphNode,
        name: *const i8,
    ) {
        ((**(this as *const *const EmbedderGraphVtable)).add_edge)(this, from, to, name);
    }
}

pub unsafe fn embedder_graph_add_weak_edge_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize) -> usize {
    EmbedderGraph::add_weak_edge(
        i0 as *mut EmbedderGraph,
        i1 as *mut EmbedderGraphNode,
        i2 as *mut EmbedderGraphNode,
        i3 as *const i8,
    );
    0
}

pub unsafe fn embedder_graph_add_native_size_for_cxx(i0: usize, i1: usize) -> usize {
    EmbedderGraph::add_native_size(i0 as *mut EmbedderGraph, i1 as usize);
    0
}

pub unsafe fn embedder_graph_destroy_for_cxx(i0: usize) -> usize {
    EmbedderGraph::destroy(i0 as *mut EmbedderGraph);
    0
}

pub unsafe fn embedder_graph_destroy_delete_for_cxx(i0: usize) -> usize {
    EmbedderGraph::destroy(i0 as *mut EmbedderGraph);
    rt::operator_delete(i0 as *mut EmbedderGraph as *mut rt::c_void);
    0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphVtable {
    pub v8_node: unsafe extern "C" fn(*mut EmbedderGraph, *const Local<Value>) -> *mut EmbedderGraphNode,
    pub v8_node_2: unsafe extern "C" fn(*mut EmbedderGraph, *const Local<Data>) -> *mut EmbedderGraphNode,
    pub add_node: unsafe extern "C" fn(*mut EmbedderGraph, usize) -> *mut EmbedderGraphNode,
    pub add_edge: unsafe extern "C" fn(*mut EmbedderGraph, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_weak_edge:
        unsafe extern "C" fn(*mut EmbedderGraph, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_native_size: unsafe extern "C" fn(*mut EmbedderGraph, usize),
    pub destroy: unsafe extern "C" fn(*mut EmbedderGraph),
    pub delete: unsafe extern "C" fn(*mut EmbedderGraph),
}

unsafe extern "C" fn embedder_graph_vtable_v8_node(
    p0: *mut EmbedderGraph,
    p1: *const Local<Value>,
) -> *mut EmbedderGraphNode {
    rt::pure_virtual()
}

unsafe extern "C" fn embedder_graph_vtable_v8_node_2(
    p0: *mut EmbedderGraph,
    p1: *const Local<Data>,
) -> *mut EmbedderGraphNode {
    EmbedderGraph::v8_node(p0, p1)
}

unsafe extern "C" fn embedder_graph_vtable_add_node(p0: *mut EmbedderGraph, p1: usize) -> *mut EmbedderGraphNode {
    rt::pure_virtual()
}

unsafe extern "C" fn embedder_graph_vtable_add_edge(
    p0: *mut EmbedderGraph,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn embedder_graph_vtable_add_weak_edge(
    p0: *mut EmbedderGraph,
    p1: *mut EmbedderGraphNode,
    p2: *mut EmbedderGraphNode,
    p3: *const i8,
) {
    EmbedderGraph::add_weak_edge(p0, p1, p2, p3)
}

unsafe extern "C" fn embedder_graph_vtable_add_native_size(p0: *mut EmbedderGraph, p1: usize) {
    EmbedderGraph::add_native_size(p0, p1)
}

unsafe extern "C" fn embedder_graph_vtable_destroy(p0: *mut EmbedderGraph) { EmbedderGraph::destroy(p0) }

unsafe extern "C" fn embedder_graph_vtable_delete(p0: *mut EmbedderGraph) {
    EmbedderGraph::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static EMBEDDER_GRAPH_VTABLE: rt::Const<(rt::VTable<EmbedderGraphVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderGraphVtable {
        v8_node: embedder_graph_vtable_v8_node,
        v8_node_2: embedder_graph_vtable_v8_node_2,
        add_node: embedder_graph_vtable_add_node,
        add_edge: embedder_graph_vtable_add_edge,
        add_weak_edge: embedder_graph_vtable_add_weak_edge,
        add_native_size: embedder_graph_vtable_add_native_size,
        destroy: embedder_graph_vtable_destroy,
        delete: embedder_graph_vtable_delete,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectPredicateVtable {
    pub destroy: unsafe extern "C" fn(*mut QueryObjectPredicate),
    pub delete: unsafe extern "C" fn(*mut QueryObjectPredicate),
    pub filter: unsafe extern "C" fn(*mut QueryObjectPredicate, usize) -> bool,
}

unsafe extern "C" fn query_object_predicate_vtable_destroy(p0: *mut QueryObjectPredicate) {
    QueryObjectPredicate::destroy(p0)
}

unsafe extern "C" fn query_object_predicate_vtable_delete(p0: *mut QueryObjectPredicate) {
    QueryObjectPredicate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn query_object_predicate_vtable_filter(p0: *mut QueryObjectPredicate, p1: usize) -> bool {
    rt::pure_virtual()
}

pub static QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<QueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: QueryObjectPredicateVtable {
            destroy: query_object_predicate_vtable_destroy,
            delete: query_object_predicate_vtable_delete,
            filter: query_object_predicate_vtable_filter,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerContextNameResolverVtable {
    pub get_name: unsafe extern "C" fn(*mut HeapProfilerContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe extern "C" fn(*mut HeapProfilerContextNameResolver),
    pub delete: unsafe extern "C" fn(*mut HeapProfilerContextNameResolver),
}

unsafe extern "C" fn heap_profiler_context_name_resolver_vtable_get_name(
    p0: *mut HeapProfilerContextNameResolver,
    p1: usize,
) -> *const i8 {
    rt::pure_virtual()
}

unsafe extern "C" fn heap_profiler_context_name_resolver_vtable_destroy(p0: *mut HeapProfilerContextNameResolver) {
    HeapProfilerContextNameResolver::destroy(p0)
}

unsafe extern "C" fn heap_profiler_context_name_resolver_vtable_delete(p0: *mut HeapProfilerContextNameResolver) {
    HeapProfilerContextNameResolver::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

pub static HEAP_PROFILER_CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<HeapProfilerContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapProfilerContextNameResolverVtable {
            get_name: heap_profiler_context_name_resolver_vtable_get_name,
            destroy: heap_profiler_context_name_resolver_vtable_destroy,
            delete: heap_profiler_context_name_resolver_vtable_delete,
        },
    },));

impl CodeEventType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::RelocationType as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventHandlerVtable {
    pub destroy: unsafe extern "C" fn(*mut CodeEventHandler),
    pub delete: unsafe extern "C" fn(*mut CodeEventHandler),
    pub handle: unsafe extern "C" fn(*mut CodeEventHandler, *mut CodeEvent),
}

unsafe extern "C" fn code_event_handler_vtable_destroy(p0: *mut CodeEventHandler) { CodeEventHandler::destroy(p0) }

unsafe extern "C" fn code_event_handler_vtable_delete(p0: *mut CodeEventHandler) {
    CodeEventHandler::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn code_event_handler_vtable_handle(p0: *mut CodeEventHandler, p1: *mut CodeEvent) {
    rt::pure_virtual()
}

pub static CODE_EVENT_HANDLER_VTABLE: rt::Const<(rt::VTable<CodeEventHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeEventHandlerVtable {
        destroy: code_event_handler_vtable_destroy,
        delete: code_event_handler_vtable_delete,
        handle: code_event_handler_vtable_handle,
    },
},));
