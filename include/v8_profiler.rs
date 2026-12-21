// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-profiler.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{NewWith3Values, allocator};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::src::profiler::heap_snapshot_generator::EmbedderGraphImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileDeoptFrame {
    pub script_id: i32,
    pub position: usize,
}

/// Identifies which component initiated CPU profiling for proper attribution.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfileSource {
    /// Default value when no explicit source is specified.
    Unspecified = 0,
    /// Profiling initiated via the DevTools Inspector protocol.
    Inspector = 1,
    /// Profiling initiated by the embedder (e.g., Blink) via self-profiling API.
    SelfProfiling = 2,
    /// Profiling initiated internally by V8 (e.g., tracing CPU profiler).
    Internal = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileDeoptInfo {
    /// A pointer to a static string owned by v8.
    pub deopt_reason: Ptr<i8>,
    pub stack: vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>,
}

impl CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { deopt_reason: Ptr::null(), stack: vector::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { deopt_reason: other.deopt_reason, stack: vector::new_move(other.stack.p()) }
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { deopt_reason: other.deopt_reason, stack: vector::new_copy(other.stack.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.stack.destroy(); }
}

rt::forward!(CpuProfileDeoptInfo as NewWithZone<Ptr<CpuProfileDeoptInfo>, false, (), (), (), false>: new(other: Ptr<CpuProfileDeoptInfo>) -> Self = Self::new_move);

impl rt::Destroy for CpuProfileDeoptInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfileDeoptInfo) { CpuProfileDeoptInfo::destroy(&*this) }
}

/// CpuProfileNode represents a node in a call graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineTick {
    /// The 1-based number of the source line where the function originates.
    pub line: i32,
    /// The 1-based number of the source column where the function originates.
    pub column: i32,
    /// The count of samples associated with the source line.
    pub hit_count: u32,
}

/// An annotation hinting at the source of a CpuProfileNode.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfileNodeSourceType {
    /// User-supplied script with associated resource information.
    Script = 0,
    /// Native scripts and provided builtins.
    Builtin = 1,
    /// Callbacks into native code.
    Callback = 2,
    /// VM-internal functions or state.
    Internal = 3,
    /// A node that failed to symbolize.
    Unresolved = 4,
}

impl CpuProfileNode {
    pub const NO_LINE_NUMBER_INFO: i32 = Message::NO_LINE_NUMBER_INFO;

    pub const NO_COLUMN_NUMBER_INFO: i32 = Message::NO_COLUMN_INFO;
}

/// An interface for exporting data from V8, using "push" model.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStream {
    pub vptr: Ptr<rt::Table>,
}

impl OutputStream {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OUTPUT_STREAM_VTABLE)) } }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WriteResult {
    Continue = 0,
    Abort = 1,
}

impl WriteResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Abort as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl OutputStream {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Notify about the end of stream.
    #[inline(always)]
    pub unsafe fn end_of_stream(&self) { ((*self.p().cast::<Ptr<OutputStreamVtable>>()).end_of_stream)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_chunk_size(&self) -> i32 {
        ((*self.p().cast::<Ptr<OutputStreamVtable>>()).get_chunk_size)(self.p().raw())
    }

    /// Get preferred output chunk size. Called only once.
    #[inline]
    pub unsafe fn get_chunk_size(&self) -> i32 { 1024 }

    #[cfg(not(feature = "libv8.so"))]
    /// Writes the next chunk of snapshot data into the stream. Writing
    /// can be stopped by returning kAbort as function result. end_of_stream
    /// will not be called in case writing was aborted.
    #[inline(always)]
    pub unsafe fn write_ascii_chunk(&self, data: Ptr<i8>, size: i32) -> WriteResult {
        WriteResult::from_raw(((*self.p().cast::<Ptr<OutputStreamVtable>>()).write_ascii_chunk)(
            self.p().raw(),
            data.raw(),
            size,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_write_heap_stats_chunk(&self, data: Ptr<HeapStatsUpdate>, count: i32) -> WriteResult {
        WriteResult::from_raw(((*self.p().cast::<Ptr<OutputStreamVtable>>()).write_heap_stats_chunk)(
            self.p().raw(),
            data.raw(),
            count,
        ))
    }

    /// Writes the next chunk of heap stats data into the stream. Writing
    /// can be stopped by returning Abort as function result. end_of_stream
    /// will not be called in case writing was aborted.
    #[inline]
    pub unsafe fn write_heap_stats_chunk(&self, data: Ptr<HeapStatsUpdate>, count: i32) -> WriteResult {
        WriteResult::Abort
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStreamVtable {
    pub destroy: unsafe fn(*mut OutputStream),
    pub delete: unsafe fn(*mut OutputStream),
    pub end_of_stream: unsafe fn(*mut OutputStream),
    pub get_chunk_size: unsafe fn(*mut OutputStream) -> i32,
    pub write_ascii_chunk: unsafe fn(*mut OutputStream, *mut i8, i32) -> u32,
    pub write_heap_stats_chunk: unsafe fn(*mut OutputStream, *mut HeapStatsUpdate, i32) -> u32,
}

#[cfg(not(feature = "libv8.so"))]
pub static OUTPUT_STREAM_VTABLE: rt::Const<(rt::VTable<OutputStreamVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OutputStreamVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        end_of_stream: |p0| rt::pure_virtual(),
        get_chunk_size: |p0| unsafe { (*p0).get_chunk_size() },
        write_ascii_chunk: |p0, p1, p2| rt::pure_virtual(),
        write_heap_stats_chunk: |p0, p1, p2| unsafe { (*p0).write_heap_stats_chunk(Ptr::new(p1), p2) as u32 },
    },
},));

/// CpuProfile contains a CPU profile in a form of top-down call tree
/// (from main() down to functions that do all the work).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfileSerializationFormat {
    /// See format description near 'Serialize' method.
    JSON = 0,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfilingMode {
    /// In the resulting CpuProfile tree, intermediate nodes in a stack trace
    /// (from the root to a leaf) will have line numbers that point to the start
    /// line of the function, rather than the line of the callsite of the child.
    LeafNodeLineNumbers,
    /// In the resulting CpuProfile tree, nodes are separated based on the line
    /// number of their callsite in their parent.
    CallerLineNumbers,
}

/// Determines how names are derived for functions sampled.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfilingNamingMode {
    /// Use the immediate name of functions at compilation time.
    StandardNaming,
    /// Use more verbose naming for functions without names, inferred from scope
    /// where possible.
    DebugNaming,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfilingLoggingMode {
    /// Enables logging when a profile is active, and disables logging when all
    /// profiles are detached.
    LazyLogging,
    /// Enables logging for the lifetime of the CpuProfiler. Calls to
    /// StartRecording are faster, at the expense of runtime overhead.
    EagerLogging,
}

/// Enum for returning profiling status. Once start_profiling is called,
/// we want to return to clients whether the profiling was able to start
/// correctly, or return a descriptive error.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CpuProfilingStatus {
    Started,
    AlreadyStarted,
    ErrorTooManyProfilers,
}

/// Result from start_profiling returning the Profiling Status, and
/// id of the started profiler, or 0 if profiler is not started
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilingResult {
    pub id: u32,
    pub status: CpuProfilingStatus,
}

/// Delegate for when max samples reached and samples are discarded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegate {
    pub vptr: Ptr<rt::Table>,
    pub profiler_id: u32,
}

impl DiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { vptr: Ptr::new(rt::table!(DISCARDED_SAMPLES_DELEGATE_VTABLE)), profiler_id: other.profiler_id }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(DISCARDED_SAMPLES_DELEGATE_VTABLE)), profiler_id: 0 }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DiscardedSamplesDelegateVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn notify(&self) { ((*self.p().cast::<Ptr<DiscardedSamplesDelegateVtable>>()).notify)(self.p().raw()) }

    #[inline]
    pub unsafe fn get_id(&self) -> u32 { self.profiler_id }

    #[inline]
    pub unsafe fn set_id(&self, id: u32) { self.m().profiler_id = id; }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegateVtable {
    pub destroy: unsafe fn(*mut DiscardedSamplesDelegate),
    pub delete: unsafe fn(*mut DiscardedSamplesDelegate),
    pub notify: unsafe fn(*mut DiscardedSamplesDelegate),
}

#[cfg(not(feature = "libv8.so"))]
pub static DISCARDED_SAMPLES_DELEGATE_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DiscardedSamplesDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            notify: |p0| rt::pure_virtual(),
        },
    },));

/// Optional profiling attributes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilingOptions {
    pub mode: CpuProfilingMode,
    pub max_samples: u32,
    pub sampling_interval_us: i32,
    pub filter_context: Global<Context>,
    pub profile_source: CpuProfileSource,
}

impl CpuProfilingOptions {
    #[inline]
    pub unsafe fn destroy(&self) { self.filter_context.destroy(); }

    /// Indicates that the sample buffer size should not be explicitly limited.
    pub const NO_SAMPLE_LIMIT: u32 = 2147483647 * 2 + 1;

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().mode = other.mode;
        self.m().max_samples = other.max_samples;
        self.m().sampling_interval_us = other.sampling_interval_us;
        self.filter_context.construct_move(other.filter_context.p());
        self.m().profile_source = other.profile_source;
    }

    #[inline]
    pub unsafe fn mode(&self) -> CpuProfilingMode { self.mode }

    #[inline]
    pub unsafe fn max_samples(&self) -> u32 { self.max_samples }

    #[inline]
    pub unsafe fn sampling_interval_us(&self) -> i32 { self.sampling_interval_us }

    #[inline]
    pub unsafe fn profile_source(&self) -> CpuProfileSource { self.profile_source }

    #[inline]
    pub unsafe fn has_filter_context(&self) -> bool { !self.filter_context.is_empty() }
}

impl rt::Destroy for CpuProfilingOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfilingOptions) { CpuProfilingOptions::destroy(&*this) }
}

/// Interface for controlling CPU profiling. Instance of the
/// profiler can be created using v8::CpuProfiler::New method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfiler {
    pub _empty: u8,
}

/// HeapSnapshotEdge represents a directed connection between heap
/// graph nodes: from retainers to retained nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphEdge {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapGraphEdgeType {
    /// A variable from a function context.
    ContextVariable = 0,
    /// An element of an array.
    Element = 1,
    /// A named object property.
    Property = 2,
    /// A link that can't be accessed from JS,
    /// thus, its name isn't a real property name
    /// (e.g. parts of a ConsString).
    Internal = 3,
    /// A link that is needed for proper sizes
    /// calculation, but may be hidden from user.
    Hidden = 4,
    /// A link that must not be followed during
    /// sizes calculation.
    Shortcut = 5,
    /// A weak reference (ignored by the GC).
    Weak = 6,
}

impl HeapGraphEdgeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Weak as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// HeapGraphNode represents a node in a heap graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphNode {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapGraphNodeType {
    /// Hidden node, may be filtered when shown to user.
    Hidden = 0,
    /// An array of elements.
    Array = 1,
    /// A string.
    String = 2,
    /// A JS object (except for arrays and strings).
    Object = 3,
    /// Compiled code.
    Code = 4,
    /// Function closure.
    Closure = 5,
    /// RegExp.
    RegExp = 6,
    /// Number stored in the heap.
    HeapNumber = 7,
    /// Native object (not from V8 heap).
    Native = 8,
    /// Synthetic object, usually used for grouping
    /// snapshot items together.
    Synthetic = 9,
    /// Concatenated string. A pair of pointers to strings.
    ConsString = 10,
    /// Sliced string. A fragment of another string.
    SlicedString = 11,
    /// A Symbol (ES6).
    Symbol = 12,
    /// BigInt.
    BigInt = 13,
    /// Internal data used for tracking the shapes (or
    /// "hidden classes") of JS objects.
    ObjectShape = 14,
}

impl HeapGraphNodeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ObjectShape as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// HeapSnapshots record the state of the JS heap at some moment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshot {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapSnapshotSerializationFormat {
    /// See format description near 'Serialize' method.
    JSON = 0,
}

/// An interface for reporting progress and controlling long-running
/// activities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivityControl {
    pub vptr: Ptr<rt::Table>,
}

impl ActivityControl {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ACTIVITY_CONTROL_VTABLE)) } }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlOption {
    Continue = 0,
    Abort = 1,
}

impl ControlOption {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Abort as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ActivityControl {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Notify about current progress. The activity can be stopped by
    /// returning kAbort as the callback result.
    #[inline(always)]
    pub unsafe fn report_progress_value(&self, done: u32, total: u32) -> ControlOption {
        ControlOption::from_raw(((*self.p().cast::<Ptr<ActivityControlVtable>>()).report_progress_value)(
            self.p().raw(),
            done,
            total,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivityControlVtable {
    pub destroy: unsafe fn(*mut ActivityControl),
    pub delete: unsafe fn(*mut ActivityControl),
    pub report_progress_value: unsafe fn(*mut ActivityControl, u32, u32) -> u32,
}

#[cfg(not(feature = "libv8.so"))]
pub static ACTIVITY_CONTROL_VTABLE: rt::Const<(rt::VTable<ActivityControlVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ActivityControlVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        report_progress_value: |p0, p1, p2| rt::pure_virtual(),
    },
},));

/// AllocationProfile is a sampled profile of allocations done by the program.
/// This is structured as a call-graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile {
    pub vptr: Ptr<rt::Table>,
}

impl AllocationProfile {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ALLOCATION_PROFILE_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileAllocation {
    /// Size of the sampled allocation object.
    pub size: usize,
    /// The number of objects of such size that were sampled.
    pub count: u32,
}

/// Represents a node in the call-graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileNode {
    /// Name of the function. May be empty for anonymous functions or if the
    /// script corresponding to this function has been unloaded.
    pub name: Local<String>,
    /// Name of the script containing the function. May be empty if the script
    /// name is not available, or if the script has been unloaded.
    pub script_name: Local<String>,
    /// id of the script where the function is located. May be equal to
    /// v8::UnboundScript::NO_SCRIPT_ID in cases where the script doesn't exist.
    pub script_id: i32,
    /// Start position of the function in the script.
    pub start_position: i32,
    /// 1-indexed line number where the function starts. May be
    /// NO_LINE_NUMBER_INFO if no line number information is available.
    pub line_number: i32,
    /// 1-indexed column number where the function starts. May be
    /// NO_COLUMN_NUMBER_INFO if no line number information is available.
    pub column_number: i32,
    /// Unique id of the node.
    pub node_id: u32,
    /// List of callees called from this node for which we have sampled
    /// allocations. The lifetime of the children is scoped to the containing
    /// AllocationProfile.
    pub children: vector<Ptr<AllocationProfileNode>, allocator<Ptr<AllocationProfileNode>>>,
    /// List of self allocations done by this node in the call-graph.
    pub allocations: vector<AllocationProfileAllocation, allocator<AllocationProfileAllocation>>,
}

impl rt::Destroy for AllocationProfileNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationProfileNode) { AllocationProfileNode::destroy(&*this) }
}

/// Represent a single sample recorded for an allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileSample {
    /// id of the node in the profile tree.
    pub node_id: u32,
    /// Size of the sampled allocation object.
    pub size: usize,
    /// The number of objects of such size that were sampled.
    pub count: u32,
    /// Unique time-ordered id of the allocation sample. Can be used to track
    /// what samples were added or removed between two snapshots.
    pub sample_id: usize,
    /// Indicates whether the sampled allocation is still live or has already
    /// been collected by GC.
    pub is_live: bool,
    /// Sample interval in bytes used when this sample was selected.
    pub sample_interval: usize,
    /// Value returned for this sample by the SampleContextExtractor passed to
    /// HeapProfiler::start_sampling_heap_profiler, or nullptr if none was
    /// installed. The embedder is responsible for any pointee lifetime required
    /// when using it; V8 never dereferences it.
    pub context: Ptr<rt::c_void>,
}

impl AllocationProfileNode {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: other.name,
            script_name: other.script_name,
            script_id: other.script_id,
            start_position: other.start_position,
            line_number: other.line_number,
            column_number: other.column_number,
            node_id: other.node_id,
            children: vector::new_move(other.children.p()),
            allocations: vector::new_move(other.allocations.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocations.destroy();
        self.children.destroy();
    }
}

impl AllocationProfile {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AllocationProfileVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    pub const NO_LINE_NUMBER_INFO: i32 = Message::NO_LINE_NUMBER_INFO;

    pub const NO_COLUMN_NUMBER_INFO: i32 = Message::NO_COLUMN_INFO;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfileVtable {
    pub get_root_node: unsafe fn(*mut AllocationProfile) -> *mut AllocationProfileNode,
    pub get_samples:
        unsafe fn(*mut AllocationProfile) -> *const vector<AllocationProfileSample, allocator<AllocationProfileSample>>,
    pub destroy: unsafe fn(*mut AllocationProfile),
    pub delete: unsafe fn(*mut AllocationProfile),
}

#[cfg(not(feature = "libv8.so"))]
pub static ALLOCATION_PROFILE_VTABLE: rt::Const<(rt::VTable<AllocationProfileVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllocationProfileVtable {
            get_root_node: |p0| rt::pure_virtual(),
            get_samples: |p0| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

rt::forward!(AllocationProfileNode as NewWithZone<Ptr<AllocationProfileNode>, false, (), (), (), false>: new(other: Ptr<AllocationProfileNode>) -> Self = Self::new_move);

/// An object graph consisting of embedder objects and V8 objects.
/// Edges of the graph are strong references between the objects.
/// The embedder can build this graph during heap snapshot generation
/// to include the embedder objects in the heap snapshot.
/// Usage:
/// 1) Define derived class of EmbedderGraph::Node for embedder objects.
/// 2) Set the build embedder graph callback on the heap profiler using
///   HeapProfiler::add_build_embedder_graph_callback.
/// 3) In the callback use graph->add_edge(node1, node2) to add an edge from
///   node1 to node2.
/// 4) To represent references from/to V8 object, construct V8 nodes using
///   graph->v8_node(value).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraph {
    pub vptr: Ptr<rt::Table>,
}

impl EmbedderGraph {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(EMBEDDER_GRAPH_VTABLE)) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphNode {
    pub vptr: Ptr<rt::Table>,
}

/// Detachedness specifies whether an object is attached or detached from the
/// main application state. While unkown in general, there may be objects
/// that specifically know their state. V8 passes this information along in
/// the snapshot. Users of the snapshot may use it to annotate the object
/// graph.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeDetachedness {
    Unknown = 0,
    Attached = 1,
    Detached = 2,
}

impl NodeDetachedness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Detached as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl EmbedderGraphNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(EMBEDDER_GRAPH_NODE_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn name(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).name)(self.p().raw()))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn size_in_bytes(&self) -> usize {
        ((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).size_in_bytes)(self.p().raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_wrapper_node(&self) -> Ptr<Self> {
        Ptr::new(((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).wrapper_node)(self.p().raw()))
    }

    /// The corresponding V8 wrapper node if not null.
    /// During heap snapshot generation the embedder node and the V8 wrapper
    /// node will be merged into one node to simplify retaining paths.
    #[inline]
    pub unsafe fn wrapper_node(&self) -> Ptr<Self> { Ptr::null() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_root_node(&self) -> bool {
        ((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).is_root_node)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_root_node(&self) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_is_embedder_node(&self) -> bool {
        ((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).is_embedder_node)(self.p().raw())
    }

    /// Must return true for non-V8 nodes.
    #[inline]
    pub unsafe fn is_embedder_node(&self) -> bool { true }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_name_prefix(&self) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).name_prefix)(self.p().raw()))
    }

    /// Optional name prefix. It is used in Chrome for tagging detached nodes.
    #[inline]
    pub unsafe fn name_prefix(&self) -> Ptr<i8> { Ptr::null() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_native_object(&self) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<EmbedderGraphNodeVtable>>()).get_native_object)(self.p().raw()))
    }

    /// Returns the NativeObject that can be used for querying the
    /// |HeapSnapshot|.
    #[inline]
    pub unsafe fn get_native_object(&self) -> Ptr<rt::c_void> { Ptr::null() }

    /// Detachedness state of a given object. While unkown in general, there may
    /// be objects that specifically know their state. V8 passes this information
    /// along in the snapshot. Users of the snapshot may use it to annotate the
    /// object graph.
    #[inline]
    pub unsafe fn get_detachedness(&self) -> NodeDetachedness { NodeDetachedness::Unknown }

    /// Returns the address of the object in the embedder heap, or nullptr to not
    /// specify the address. If this address is provided, then V8 can generate
    /// consistent IDs for objects across subsequent heap snapshots, which allows
    /// devtools to determine which objects were retained from one snapshot to
    /// the next. This value is used only if get_native_object returns nullptr.
    #[inline]
    pub unsafe fn get_address(&self) -> Ptr<rt::c_void> { Ptr::null() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphNodeVtable {
    pub destroy: unsafe fn(*mut EmbedderGraphNode),
    pub delete: unsafe fn(*mut EmbedderGraphNode),
    pub name: unsafe fn(*mut EmbedderGraphNode) -> *const i8,
    pub size_in_bytes: unsafe fn(*mut EmbedderGraphNode) -> usize,
    pub wrapper_node: unsafe fn(*mut EmbedderGraphNode) -> *mut EmbedderGraphNode,
    pub is_root_node: unsafe fn(*mut EmbedderGraphNode) -> bool,
    pub is_embedder_node: unsafe fn(*mut EmbedderGraphNode) -> bool,
    pub name_prefix: unsafe fn(*mut EmbedderGraphNode) -> *const i8,
    pub get_native_object: unsafe fn(*mut EmbedderGraphNode) -> *mut rt::c_void,
    pub get_detachedness: unsafe fn(*mut EmbedderGraphNode) -> u8,
    pub get_address: unsafe fn(*mut EmbedderGraphNode) -> *const rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
pub static EMBEDDER_GRAPH_NODE_VTABLE: rt::Const<(rt::VTable<EmbedderGraphNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EmbedderGraphNodeVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            name: |p0| rt::pure_virtual(),
            size_in_bytes: |p0| rt::pure_virtual(),
            wrapper_node: |p0| unsafe {
                let p_ = (*p0).wrapper_node();
                p_.raw()
            },
            is_root_node: |p0| unsafe { (*p0).is_root_node() },
            is_embedder_node: |p0| unsafe { (*p0).is_embedder_node() },
            name_prefix: |p0| unsafe { (*p0).name_prefix().raw() as *const i8 },
            get_native_object: |p0| unsafe { (*p0).get_native_object().raw() },
            get_detachedness: |p0| unsafe { (*p0).get_detachedness() as u8 },
            get_address: |p0| unsafe { (*p0).get_address().raw() as *const rt::c_void },
        },
    },));

impl EmbedderGraph {
    #[cfg(not(feature = "libv8.so"))]
    /// Adds an edge that represents a weak reference from the given
    /// node |from| to the given node |to|. The nodes must be added to the graph
    /// before calling this function.
    ///
    /// If name is nullptr, the edge will have auto-increment indexes, otherwise
    /// it will be named accordingly.
    #[inline]
    pub unsafe fn add_weak_edge(&self, from: Ptr<EmbedderGraphNode>, to: Ptr<EmbedderGraphNode>, name: Ptr<i8>) {
        self.p().cast::<EmbedderGraphImpl>().add_edge(from, to, name);
    }

    /// Adds a count of bytes that are not associated with any particular Node.
    /// An embedder may use this to represent the size of nodes which were omitted
    /// from this EmbedderGraph despite being retained by the graph, or other
    /// overhead costs. This number will contribute to the total size in a heap
    /// snapshot, without being represented in the object graph.
    #[inline]
    pub unsafe fn add_native_size(&self, size: usize) {}

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraphVtable {
    pub v8_node: unsafe fn(*mut EmbedderGraph, *const Local<Value>) -> *mut EmbedderGraphNode,
    pub v8_node_2: unsafe fn(*mut EmbedderGraph, *const Local<Data>) -> *mut EmbedderGraphNode,
    pub add_node: unsafe fn(*mut EmbedderGraph, usize) -> *mut EmbedderGraphNode,
    pub add_edge: unsafe fn(*mut EmbedderGraph, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_weak_edge: unsafe fn(*mut EmbedderGraph, *mut EmbedderGraphNode, *mut EmbedderGraphNode, *const i8),
    pub add_native_size: unsafe fn(*mut EmbedderGraph, usize),
    pub destroy: unsafe fn(*mut EmbedderGraph),
    pub delete: unsafe fn(*mut EmbedderGraph),
}

#[cfg(not(feature = "libv8.so"))]
pub static EMBEDDER_GRAPH_VTABLE: rt::Const<(rt::VTable<EmbedderGraphVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EmbedderGraphVtable {
        v8_node: |p0, p1| rt::pure_virtual(),
        v8_node_2: |p0, p1| unsafe {
            let p_ = (*p0).v8_node(Ptr::new(p1));
            p_.raw()
        },
        add_node: |p0, p1| rt::pure_virtual(),
        add_edge: |p0, p1, p2, p3| rt::pure_virtual(),
        add_weak_edge: |p0, p1, p2, p3| unsafe { (*p0).add_weak_edge(Ptr::new(p1), Ptr::new(p2), Ptr::new(p3)) },
        add_native_size: |p0, p1| unsafe { (*p0).add_native_size(p1) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectPredicate {
    pub vptr: Ptr<rt::Table>,
}

impl QueryObjectPredicate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(QUERY_OBJECT_PREDICATE_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn filter(&self, object: Local<Object>) -> bool {
        ((*self.p().cast::<Ptr<QueryObjectPredicateVtable>>()).filter)(self.p().raw(), rt::same_bytes(object))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectPredicateVtable {
    pub destroy: unsafe fn(*mut QueryObjectPredicate),
    pub delete: unsafe fn(*mut QueryObjectPredicate),
    pub filter: unsafe fn(*mut QueryObjectPredicate, usize) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
pub static QUERY_OBJECT_PREDICATE_VTABLE: rt::Const<(rt::VTable<QueryObjectPredicateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: QueryObjectPredicateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            filter: |p0, p1| rt::pure_virtual(),
        },
    },));

/// Interface for controlling heap profiling. Instance of the
/// profiler can be retrieved using v8::Isolate::get_heap_profiler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler {
    pub _empty: u8,
}

pub type SamplingFlags = u32;
impl HeapProfiler {
    pub const SAMPLING_NO_FLAGS: SamplingFlags = 0;
    pub const SAMPLING_FORCE_GC: SamplingFlags = 1 << 0;
    pub const SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MAJOR_GC: SamplingFlags = 1 << 1;
    pub const SAMPLING_INCLUDE_OBJECTS_COLLECTED_BY_MINOR_GC: SamplingFlags = 1 << 2;
}

/// Callback interface for retrieving user friendly names of a V8::Context
/// objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerContextNameResolver {
    pub vptr: Ptr<rt::Table>,
}

impl HeapProfilerContextNameResolver {
    #[cfg(not(feature = "libv8.so"))]
    /// Returns name to be used in the heap snapshot for given node. Returned
    /// string must stay alive until snapshot collection is completed.
    /// If no user friendly name is available return nullptr.
    #[inline(always)]
    pub unsafe fn get_name(&self, context: Local<Context>) -> Ptr<i8> {
        Ptr::new(((*self.p().cast::<Ptr<HeapProfilerContextNameResolverVtable>>()).get_name)(
            self.p().raw(),
            rt::same_bytes(context),
        ))
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfilerContextNameResolverVtable {
    pub get_name: unsafe fn(*mut HeapProfilerContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut HeapProfilerContextNameResolver),
    pub delete: unsafe fn(*mut HeapProfilerContextNameResolver),
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapSnapshotMode {
    /// Heap snapshot for regular developers.
    Regular,
    /// Heap snapshot is exposing internals that may be useful for experts.
    ExposeInternals,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NumericsMode {
    /// Numeric values are hidden as they are values of the corresponding
    /// objects.
    HideNumericValues,
    /// Numeric values are exposed in artificial fields.
    ExposeNumericValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshotOptions {
    /// The control used to report intermediate progress to.
    pub control: Ptr<ActivityControl>,
    /// The resolver used by the snapshot generator to get names for v8::Context
    /// objects.
    pub context_name_resolver: Ptr<HeapProfilerContextNameResolver>,
    /// Mode for taking the snapshot, see `HeapSnapshotMode`.
    pub snapshot_mode: HeapSnapshotMode,
    /// Mode for dealing with numeric values, see `NumericsMode`.
    pub numerics_mode: NumericsMode,
    /// Whether stack is considered as a root set.
    pub stack_state: EmbedderStackState,
}

impl HeapSnapshotOptions {
    /// Manually define default constructor here to be able to use it in
    /// `take_snapshot()` below.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            control: Ptr::null(),
            context_name_resolver: Ptr::null(),
            snapshot_mode: HeapSnapshotMode::Regular,
            numerics_mode: NumericsMode::HideNumericValues,
            stack_state: EmbedderStackState::MayContainHeapPointers,
        }
    }
}

impl HeapProfiler {
    /// A constant for invalid SnapshotObjectId. get_snapshot_object_id will return
    /// it in case heap profiler cannot find id  for the object passed as
    /// parameter. HeapSnapshot::get_node_by_id will always return NULL for such id.
    pub const UNKNOWN_OBJECT_ID: u32 = 0;
}

pub static UNKNOWN_OBJECT_ID_STATIC: rt::Const<u32> = rt::Const::new(HeapProfiler::UNKNOWN_OBJECT_ID);

impl HeapProfilerContextNameResolver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(HEAP_PROFILER_CONTEXT_NAME_RESOLVER_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static HEAP_PROFILER_CONTEXT_NAME_RESOLVER_VTABLE: rt::Const<(rt::VTable<HeapProfilerContextNameResolverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HeapProfilerContextNameResolverVtable {
            get_name: |p0, p1| rt::pure_virtual(),
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

impl HeapProfiler {
    /// Default value of persistent handle class ID. Must not be used to
    /// define a class. Can be used to reset a class of a persistent
    /// handle.
    pub const PERSISTENT_HANDLE_NO_CLASS_ID: u16 = 0;
}

/// A struct for exporting HeapStats data from V8, using "push" model.
/// See HeapProfiler::get_heap_stats.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatsUpdate {
    /// Index of the time interval that was changed.
    pub index: u32,
    /// New value of count field for the interval with this index.
    pub count: u32,
    /// New value of size field for the interval with this index.
    pub size: u32,
}

impl HeapStatsUpdate {
    #[inline]
    pub unsafe fn new(index: u32, count: u32, size: u32) -> Self { Self { index, count, size } }
}

rt::forward!(HeapStatsUpdate as NewWith3Values<u32, u32, u32>: new(index: u32, count: u32, size: u32) -> Self = Self::new);

/// Note that this enum may be extended in the future. Please include a default
/// case if this enum is used in a switch statement.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeEventType {
    UnknownType = 0,
    BuiltinType,
    CallbackType,
    EvalType,
    FunctionType,
    InterpretedFunctionType,
    HandlerType,
    BytecodeHandlerType,
    LazyCompileType,
    RegExpType,
    ScriptType,
    StubType,
    RelocationType,
}

/// Representation of a code creation event
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEvent {
    pub _empty: u8,
}

/// Interface to listen to code creation and code relocation events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventHandler {
    pub vptr: Ptr<rt::Table>,
    pub internal_listener: Ptr<rt::c_void>,
}

#[cfg(not(feature = "libv8.so"))]
impl CodeEventHandler {
    /// Handle is called every time a code object is created or moved. Information
    /// about each code event will be available through the `code_event`
    /// parameter.
    ///
    /// When the CodeEventType is RelocationType, the code for this CodeEvent has
    /// moved from `get_previous_code_start_address()` to `get_code_start_address()`.
    #[inline(always)]
    pub unsafe fn handle(&self, code_event: Ptr<CodeEvent>) {
        ((*self.p().cast::<Ptr<CodeEventHandlerVtable>>()).handle)(self.p().raw(), code_event.raw())
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventHandlerVtable {
    pub destroy: unsafe fn(*mut CodeEventHandler),
    pub delete: unsafe fn(*mut CodeEventHandler),
    pub handle: unsafe fn(*mut CodeEventHandler, *mut CodeEvent),
}

#[cfg(not(feature = "libv8.so"))]
pub static CODE_EVENT_HANDLER_VTABLE: rt::Const<(rt::VTable<CodeEventHandlerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeEventHandlerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        handle: |p0, p1| rt::pure_virtual(),
    },
},));

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
