// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-profiler.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String_;
use crate::include::v8_value::Value;
use crate::lib::__vector::vector::{
    __Cr_vector_Allocation_53012, __Cr_vector_Node_ptr_71f02, vector_CpuProfileDeoptFrame, vector_Sample,
};
use crate::src::profiler::heap_snapshot_generator::EmbedderGraphImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileDeoptFrame {
    pub script_id: i32,
    pub position: usize,
}

/// *
/// Identifies which component initiated CPU profiling for proper attribution.
pub type CpuProfileSource = u8;
pub mod cpu_profile_source {
    /// * Default value when no explicit source is specified.
    pub const kUnspecified: u8 = 0;
    /// * Profiling initiated via the DevTools Inspector protocol.
    pub const kInspector: u8 = 1;
    /// * Profiling initiated by the embedder (e.g., Blink) via self-profiling API.
    pub const kSelfProfiling: u8 = 2;
    /// * Profiling initiated internally by V8 (e.g., tracing CPU profiler).
    pub const kInternal: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileDeoptInfo {
    /// * A pointer to a static string owned by v8.
    pub deopt_reason: *const i8,
    pub stack: vector_CpuProfileDeoptFrame,
}

impl rt::Destroy for CpuProfileDeoptInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfileDeoptInfo) { CpuProfileDeoptInfo::dtor(this) }
}

impl CpuProfileDeoptInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { deopt_reason: std::ptr::null::<i8>(), stack: vector_CpuProfileDeoptFrame::new() }
    }

    #[inline]
    pub unsafe fn new_CpuProfileDeoptInfo_ref(p1: *mut Self) -> Self {
        Self {
            deopt_reason: (*p1).deopt_reason,
            stack: vector_CpuProfileDeoptFrame::__Cr_new_T_8c437(&raw mut (*p1).stack),
        }
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).deopt_reason = (*p1).deopt_reason;
        vector_CpuProfileDeoptFrame::__Cr_ctor_T_b7b0f(&raw mut (*this).stack, &raw const (*p1).stack);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_CpuProfileDeoptFrame::__Cr_dtor_6810b(&raw mut (*this).stack); }
}

/// *
/// CpuProfileNode represents a node in a call graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileNode_LineTick {
    /// * The 1-based number of the source line where the function originates.
    pub line: i32,
    /// * The 1-based number of the source column where the function originates.
    pub column: i32,
    /// * The count of samples associated with the source line.
    pub hit_count: u32,
}

/// An annotation hinting at the source of a CpuProfileNode.
pub type CpuProfileNode_SourceType = u32;
impl CpuProfileNode {
    /// User-supplied script with associated resource information.
    pub const kScript: CpuProfileNode_SourceType = 0;
    /// Native scripts and provided builtins.
    pub const kBuiltin: CpuProfileNode_SourceType = 1;
    /// Callbacks into native code.
    pub const kCallback: CpuProfileNode_SourceType = 2;
    /// VM-internal functions or state.
    pub const kInternal: CpuProfileNode_SourceType = 3;
    /// A node that failed to symbolize.
    pub const kUnresolved: CpuProfileNode_SourceType = 4;

    pub const kNoLineNumberInfo: i32 = Message::kNoLineNumberInfo;

    pub const kNoColumnNumberInfo: i32 = Message::kNoColumnInfo;
}

/// *
/// An interface for exporting data from V8, using "push" model.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStream_vtable {
    pub destroy: unsafe fn(*mut OutputStream),
    pub delete: unsafe fn(*mut OutputStream),
    pub EndOfStream: unsafe fn(*mut OutputStream),
    pub GetChunkSize: unsafe fn(*mut OutputStream) -> i32,
    pub WriteAsciiChunk: unsafe fn(*mut OutputStream, *mut i8, i32) -> OutputStream_WriteResult,
    pub WriteHeapStatsChunk: unsafe fn(*mut OutputStream, *mut HeapStatsUpdate, i32) -> OutputStream_WriteResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputStream {
    pub vptr: *const rt::Table,
}

pub static OutputStream_VTABLE: rt::Const<(rt::VTable<OutputStream_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OutputStream_vtable {
        destroy: OutputStream::dtor,
        delete: |p0| unsafe {
            OutputStream::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        EndOfStream: |p0| rt::pure_virtual(),
        GetChunkSize: OutputStream::GetChunkSize,
        WriteAsciiChunk: |p0, p1, p2| rt::pure_virtual(),
        WriteHeapStatsChunk: OutputStream::WriteHeapStatsChunk,
    },
},));

impl OutputStream {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const OutputStream_VTABLE.0.0.slots as *const rt::Table } }
}

pub type OutputStream_WriteResult = u32;
impl OutputStream {
    pub const kContinue: OutputStream_WriteResult = 0;
    pub const kAbort: OutputStream_WriteResult = 1;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// * Get preferred output chunk size. Called only once.
    #[inline]
    pub unsafe fn GetChunkSize(this: *mut Self) -> i32 { 1024 }

    /// *
    /// Writes the next chunk of heap stats data into the stream. Writing
    /// can be stopped by returning kAbort as function result. EndOfStream
    /// will not be called in case writing was aborted.
    #[inline]
    pub unsafe fn WriteHeapStatsChunk(
        this: *mut Self,
        data: *mut HeapStatsUpdate,
        count: i32,
    ) -> OutputStream_WriteResult {
        Self::kAbort
    }
}

/// *
/// CpuProfile contains a CPU profile in a form of top-down call tree
/// (from main() down to functions that do all the work).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile {
    pub _empty: u8,
}

pub type CpuProfile_SerializationFormat = u32;
impl CpuProfile {
    /// See format description near 'Serialize' method.
    pub const kJSON: CpuProfile_SerializationFormat = 0;
}

pub type CpuProfilingMode = u32;
/// In the resulting CpuProfile tree, intermediate nodes in a stack trace
/// (from the root to a leaf) will have line numbers that point to the start
/// line of the function, rather than the line of the callsite of the child.
pub const kLeafNodeLineNumbers: CpuProfilingMode = 0;
/// In the resulting CpuProfile tree, nodes are separated based on the line
/// number of their callsite in their parent.
pub const kCallerLineNumbers: CpuProfilingMode = 1;

/// Determines how names are derived for functions sampled.
pub type CpuProfilingNamingMode = u32;
/// Use the immediate name of functions at compilation time.
pub const kStandardNaming: CpuProfilingNamingMode = 0;
/// Use more verbose naming for functions without names, inferred from scope
/// where possible.
pub const kDebugNaming: CpuProfilingNamingMode = 1;

pub type CpuProfilingLoggingMode = u32;
/// Enables logging when a profile is active, and disables logging when all
/// profiles are detached.
pub const kLazyLogging: CpuProfilingLoggingMode = 0;
/// Enables logging for the lifetime of the CpuProfiler. Calls to
/// StartRecording are faster, at the expense of runtime overhead.
pub const kEagerLogging: CpuProfilingLoggingMode = 1;

/// Enum for returning profiling status. Once StartProfiling is called,
/// we want to return to clients whether the profiling was able to start
/// correctly, or return a descriptive error.
pub type CpuProfilingStatus = i32;
pub mod cpu_profiling_status {
    pub const kStarted: i32 = 0;
    pub const kAlreadyStarted: i32 = 1;
    pub const kErrorTooManyProfilers: i32 = 2;
}

/// *
/// Result from StartProfiling returning the Profiling Status, and
/// id of the started profiler, or 0 if profiler is not started
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilingResult {
    pub id: u32,
    pub status: CpuProfilingStatus,
}

/// *
/// Delegate for when max samples reached and samples are discarded.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegate_vtable {
    pub destroy: unsafe fn(*mut DiscardedSamplesDelegate),
    pub delete: unsafe fn(*mut DiscardedSamplesDelegate),
    pub Notify: unsafe fn(*mut DiscardedSamplesDelegate),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscardedSamplesDelegate {
    pub vptr: *const rt::Table,
    pub profiler_id_: u32,
}

pub static DiscardedSamplesDelegate_VTABLE: rt::Const<(rt::VTable<DiscardedSamplesDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiscardedSamplesDelegate_vtable {
            destroy: DiscardedSamplesDelegate::dtor,
            delete: |p0| unsafe {
                DiscardedSamplesDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Notify: |p0| rt::pure_virtual(),
        },
    },));

impl DiscardedSamplesDelegate {
    #[inline]
    pub unsafe fn new_DiscardedSamplesDelegate_ref(p1: *const Self) -> Self {
        Self {
            vptr: &raw const DiscardedSamplesDelegate_VTABLE.0.0.slots as *const rt::Table,
            profiler_id_: (*p1).profiler_id_,
        }
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const DiscardedSamplesDelegate_VTABLE.0.0.slots as *const rt::Table, profiler_id_: 0 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn GetId(this: *const Self) -> u32 { (*this).profiler_id_ }

    #[inline]
    pub unsafe fn SetId(this: *mut Self, id: u32) { (*this).profiler_id_ = id; }
}

/// *
/// Optional profiling attributes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilingOptions {
    pub mode_: CpuProfilingMode,
    pub max_samples_: u32,
    pub sampling_interval_us_: i32,
    pub filter_context_: Global<Context>,
    pub profile_source_: CpuProfileSource,
}

impl rt::Destroy for CpuProfilingOptions {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfilingOptions) { CpuProfilingOptions::dtor(this) }
}

impl CpuProfilingOptions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Global::<Context>::dtor(&raw mut (*this).filter_context_); }

    /// Indicates that the sample buffer size should not be explicitly limited.
    pub const kNoSampleLimit: u32 = 2147483647 * 2 + 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).mode_ = (*p1).mode_;
        (*this).max_samples_ = (*p1).max_samples_;
        (*this).sampling_interval_us_ = (*p1).sampling_interval_us_;
        Global::<Context>::ctor(&raw mut (*this).filter_context_, &raw mut (*p1).filter_context_);
        (*this).profile_source_ = (*p1).profile_source_;
    }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> CpuProfilingMode { (*this).mode_ }

    #[inline]
    pub unsafe fn max_samples(this: *const Self) -> u32 { (*this).max_samples_ }

    #[inline]
    pub unsafe fn sampling_interval_us(this: *const Self) -> i32 { (*this).sampling_interval_us_ }

    #[inline]
    pub unsafe fn profile_source(this: *const Self) -> CpuProfileSource { (*this).profile_source_ }

    #[inline]
    pub unsafe fn has_filter_context(this: *const Self) -> bool { !(*this).filter_context_.base.base.IsEmpty() }
}

/// *
/// Interface for controlling CPU profiling. Instance of the
/// profiler can be created using v8::CpuProfiler::New method.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfiler {
    pub _empty: u8,
}

/// *
/// HeapSnapshotEdge represents a directed connection between heap
/// graph nodes: from retainers to retained nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphEdge {
    pub _empty: u8,
}

pub type HeapGraphEdge_Type = u32;
impl HeapGraphEdge {
    /// A variable from a function context.
    pub const kContextVariable: HeapGraphEdge_Type = 0;
    /// An element of an array.
    pub const kElement: HeapGraphEdge_Type = 1;
    /// A named object property.
    pub const kProperty: HeapGraphEdge_Type = 2;
    /// A link that can't be accessed from JS,
    /// thus, its name isn't a real property name
    /// (e.g. parts of a ConsString).
    pub const kInternal: HeapGraphEdge_Type = 3;
    /// A link that is needed for proper sizes
    /// calculation, but may be hidden from user.
    pub const kHidden: HeapGraphEdge_Type = 4;
    /// A link that must not be followed during
    /// sizes calculation.
    pub const kShortcut: HeapGraphEdge_Type = 5;
    /// A weak reference (ignored by the GC).
    pub const kWeak: HeapGraphEdge_Type = 6;
}

/// *
/// HeapGraphNode represents a node in a heap graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapGraphNode {
    pub _empty: u8,
}

pub type HeapGraphNode_Type = u32;
impl HeapGraphNode {
    /// Hidden node, may be filtered when shown to user.
    pub const kHidden: HeapGraphNode_Type = 0;
    /// An array of elements.
    pub const kArray: HeapGraphNode_Type = 1;
    /// A string.
    pub const kString: HeapGraphNode_Type = 2;
    /// A JS object (except for arrays and strings).
    pub const kObject: HeapGraphNode_Type = 3;
    /// Compiled code.
    pub const kCode: HeapGraphNode_Type = 4;
    /// Function closure.
    pub const kClosure: HeapGraphNode_Type = 5;
    /// RegExp.
    pub const kRegExp: HeapGraphNode_Type = 6;
    /// Number stored in the heap.
    pub const kHeapNumber: HeapGraphNode_Type = 7;
    /// Native object (not from V8 heap).
    pub const kNative: HeapGraphNode_Type = 8;
    /// Synthetic object, usually used for grouping
    /// snapshot items together.
    pub const kSynthetic: HeapGraphNode_Type = 9;
    /// Concatenated string. A pair of pointers to strings.
    pub const kConsString: HeapGraphNode_Type = 10;
    /// Sliced string. A fragment of another string.
    pub const kSlicedString: HeapGraphNode_Type = 11;
    /// A Symbol (ES6).
    pub const kSymbol: HeapGraphNode_Type = 12;
    /// BigInt.
    pub const kBigInt: HeapGraphNode_Type = 13;
    /// Internal data used for tracking the shapes (or
    /// "hidden classes") of JS objects.
    pub const kObjectShape: HeapGraphNode_Type = 14;
}

/// *
/// HeapSnapshots record the state of the JS heap at some moment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapSnapshot {
    pub _empty: u8,
}

pub type HeapSnapshot_SerializationFormat = u32;
impl HeapSnapshot {
    /// See format description near 'Serialize' method.
    pub const kJSON: HeapSnapshot_SerializationFormat = 0;
}

/// *
/// An interface for reporting progress and controlling long-running
/// activities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivityControl_vtable {
    pub destroy: unsafe fn(*mut ActivityControl),
    pub delete: unsafe fn(*mut ActivityControl),
    pub ReportProgressValue: unsafe fn(*mut ActivityControl, u32, u32) -> ActivityControl_ControlOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActivityControl {
    pub vptr: *const rt::Table,
}

pub static ActivityControl_VTABLE: rt::Const<(rt::VTable<ActivityControl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActivityControl_vtable {
        destroy: ActivityControl::dtor,
        delete: |p0| unsafe {
            ActivityControl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReportProgressValue: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl ActivityControl {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ActivityControl_VTABLE.0.0.slots as *const rt::Table } }
}

pub type ActivityControl_ControlOption = u32;
impl ActivityControl {
    pub const kContinue: ActivityControl_ControlOption = 0;
    pub const kAbort: ActivityControl_ControlOption = 1;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// AllocationProfile is a sampled profile of allocations done by the program.
/// This is structured as a call-graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile_vtable {
    pub GetRootNode: unsafe fn(*mut AllocationProfile) -> *mut AllocationProfile_Node,
    pub GetSamples: unsafe fn(*mut AllocationProfile) -> *const vector_Sample,
    pub destroy: unsafe fn(*mut AllocationProfile),
    pub delete: unsafe fn(*mut AllocationProfile),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile {
    pub vptr: *const rt::Table,
}

pub static AllocationProfile_VTABLE: rt::Const<(rt::VTable<AllocationProfile_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllocationProfile_vtable {
            GetRootNode: |p0| rt::pure_virtual(),
            GetSamples: |p0| rt::pure_virtual(),
            destroy: AllocationProfile::dtor,
            delete: |p0| unsafe {
                AllocationProfile::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl AllocationProfile {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const AllocationProfile_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile_Allocation {
    /// *
    /// Size of the sampled allocation object.
    pub size: usize,
    /// *
    /// The number of objects of such size that were sampled.
    pub count: u32,
}

/// *
/// Represents a node in the call-graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile_Node {
    /// *
    /// Name of the function. May be empty for anonymous functions or if the
    /// script corresponding to this function has been unloaded.
    pub name: Local<String_>,
    /// *
    /// Name of the script containing the function. May be empty if the script
    /// name is not available, or if the script has been unloaded.
    pub script_name: Local<String_>,
    /// *
    /// id of the script where the function is located. May be equal to
    /// v8::UnboundScript::kNoScriptId in cases where the script doesn't exist.
    pub script_id: i32,
    /// *
    /// Start position of the function in the script.
    pub start_position: i32,
    /// *
    /// 1-indexed line number where the function starts. May be
    /// kNoLineNumberInfo if no line number information is available.
    pub line_number: i32,
    /// *
    /// 1-indexed column number where the function starts. May be
    /// kNoColumnNumberInfo if no line number information is available.
    pub column_number: i32,
    /// *
    /// Unique id of the node.
    pub node_id: u32,
    /// *
    /// List of callees called from this node for which we have sampled
    /// allocations. The lifetime of the children is scoped to the containing
    /// AllocationProfile.
    pub children: __Cr_vector_Node_ptr_71f02,
    /// *
    /// List of self allocations done by this node in the call-graph.
    pub allocations: __Cr_vector_Allocation_53012,
}

impl rt::Destroy for AllocationProfile_Node {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationProfile_Node) { AllocationProfile_Node::dtor(this) }
}

impl AllocationProfile_Node {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            name: (*p1).name,
            script_name: (*p1).script_name,
            script_id: (*p1).script_id,
            start_position: (*p1).start_position,
            line_number: (*p1).line_number,
            column_number: (*p1).column_number,
            node_id: (*p1).node_id,
            children: __Cr_vector_Node_ptr_71f02::__Cr_new_T_8c437(&raw mut (*p1).children),
            allocations: __Cr_vector_Allocation_53012::__Cr_new_T_8c437(&raw mut (*p1).allocations),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Allocation_53012::__Cr_dtor_6810b(&raw mut (*this).allocations);
        __Cr_vector_Node_ptr_71f02::__Cr_dtor_6810b(&raw mut (*this).children);
    }
}

/// *
/// Represent a single sample recorded for an allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationProfile_Sample {
    /// *
    /// id of the node in the profile tree.
    pub node_id: u32,
    /// *
    /// Size of the sampled allocation object.
    pub size: usize,
    /// *
    /// The number of objects of such size that were sampled.
    pub count: u32,
    /// *
    /// Unique time-ordered id of the allocation sample. Can be used to track
    /// what samples were added or removed between two snapshots.
    pub sample_id: usize,
    /// *
    /// Indicates whether the sampled allocation is still live or has already
    /// been collected by GC.
    pub is_live: bool,
    /// *
    /// Sample interval in bytes used when this sample was selected.
    pub sample_interval: usize,
    /// *
    /// Value returned for this sample by the SampleContextExtractor passed to
    /// HeapProfiler::StartSamplingHeapProfiler, or nullptr if none was
    /// installed. The embedder is responsible for any pointee lifetime required
    /// when using it; V8 never dereferences it.
    pub context: *mut rt::c_void,
}

impl AllocationProfile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    pub const kNoLineNumberInfo: i32 = Message::kNoLineNumberInfo;

    pub const kNoColumnNumberInfo: i32 = Message::kNoColumnInfo;
}

/// *
/// An object graph consisting of embedder objects and V8 objects.
/// Edges of the graph are strong references between the objects.
/// The embedder can build this graph during heap snapshot generation
/// to include the embedder objects in the heap snapshot.
/// Usage:
/// 1) Define derived class of EmbedderGraph::Node for embedder objects.
/// 2) Set the build embedder graph callback on the heap profiler using
///   HeapProfiler::AddBuildEmbedderGraphCallback.
/// 3) In the callback use graph->AddEdge(node1, node2) to add an edge from
///   node1 to node2.
/// 4) To represent references from/to V8 object, construct V8 nodes using
///   graph->V8Node(value).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraph_vtable {
    pub V8Node: unsafe fn(*mut EmbedderGraph, *const Local<Value>) -> *mut EmbedderGraph_Node,
    pub V8Node_2: unsafe fn(*mut EmbedderGraph, *const Local<Data>) -> *mut EmbedderGraph_Node,
    pub AddNode: unsafe fn(*mut EmbedderGraph, usize) -> *mut EmbedderGraph_Node,
    pub AddEdge: unsafe fn(*mut EmbedderGraph, *mut EmbedderGraph_Node, *mut EmbedderGraph_Node, *const i8),
    pub AddWeakEdge: unsafe fn(*mut EmbedderGraph, *mut EmbedderGraph_Node, *mut EmbedderGraph_Node, *const i8),
    pub AddNativeSize: unsafe fn(*mut EmbedderGraph, usize),
    pub destroy: unsafe fn(*mut EmbedderGraph),
    pub delete: unsafe fn(*mut EmbedderGraph),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraph {
    pub vptr: *const rt::Table,
}

pub static EmbedderGraph_VTABLE: rt::Const<(rt::VTable<EmbedderGraph_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EmbedderGraph_vtable {
        V8Node: |p0, p1| rt::pure_virtual(),
        V8Node_2: EmbedderGraph::V8Node,
        AddNode: |p0, p1| rt::pure_virtual(),
        AddEdge: |p0, p1, p2, p3| rt::pure_virtual(),
        AddWeakEdge: EmbedderGraph::AddWeakEdge,
        AddNativeSize: EmbedderGraph::AddNativeSize,
        destroy: EmbedderGraph::dtor,
        delete: |p0| unsafe {
            EmbedderGraph::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl EmbedderGraph {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const EmbedderGraph_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraph_Node_vtable {
    pub destroy: unsafe fn(*mut EmbedderGraph_Node),
    pub delete: unsafe fn(*mut EmbedderGraph_Node),
    pub Name: unsafe fn(*mut EmbedderGraph_Node) -> *const i8,
    pub SizeInBytes: unsafe fn(*mut EmbedderGraph_Node) -> usize,
    pub WrapperNode: unsafe fn(*mut EmbedderGraph_Node) -> *mut EmbedderGraph_Node,
    pub IsRootNode: unsafe fn(*mut EmbedderGraph_Node) -> bool,
    pub IsEmbedderNode: unsafe fn(*mut EmbedderGraph_Node) -> bool,
    pub NamePrefix: unsafe fn(*mut EmbedderGraph_Node) -> *const i8,
    pub GetNativeObject: unsafe fn(*mut EmbedderGraph_Node) -> *mut rt::c_void,
    pub GetDetachedness: unsafe fn(*mut EmbedderGraph_Node) -> EmbedderGraph_Node_Detachedness,
    pub GetAddress: unsafe fn(*mut EmbedderGraph_Node) -> *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbedderGraph_Node {
    pub vptr: *const rt::Table,
}

pub static EmbedderGraph_Node_VTABLE: rt::Const<(rt::VTable<EmbedderGraph_Node_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmbedderGraph_Node_vtable {
            destroy: EmbedderGraph_Node::dtor,
            delete: |p0| unsafe {
                EmbedderGraph_Node::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Name: |p0| rt::pure_virtual(),
            SizeInBytes: |p0| rt::pure_virtual(),
            WrapperNode: EmbedderGraph_Node::WrapperNode,
            IsRootNode: EmbedderGraph_Node::IsRootNode,
            IsEmbedderNode: EmbedderGraph_Node::IsEmbedderNode,
            NamePrefix: EmbedderGraph_Node::NamePrefix,
            GetNativeObject: EmbedderGraph_Node::GetNativeObject,
            GetDetachedness: EmbedderGraph_Node::GetDetachedness,
            GetAddress: EmbedderGraph_Node::GetAddress,
        },
    },));

/// *
/// Detachedness specifies whether an object is attached or detached from the
/// main application state. While unkown in general, there may be objects
/// that specifically know their state. V8 passes this information along in
/// the snapshot. Users of the snapshot may use it to annotate the object
/// graph.
pub type EmbedderGraph_Node_Detachedness = u8;
pub mod embedder_graph_node_detachedness {
    pub const kUnknown: u8 = 0;
    pub const kAttached: u8 = 1;
    pub const kDetached: u8 = 2;
}

impl EmbedderGraph_Node {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const EmbedderGraph_Node_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// The corresponding V8 wrapper node if not null.
    /// During heap snapshot generation the embedder node and the V8 wrapper
    /// node will be merged into one node to simplify retaining paths.
    #[inline]
    pub unsafe fn WrapperNode(this: *mut Self) -> *mut Self { std::ptr::null_mut::<Self>() }

    #[inline]
    pub unsafe fn IsRootNode(this: *mut Self) -> bool { false }

    /// * Must return true for non-V8 nodes.
    #[inline]
    pub unsafe fn IsEmbedderNode(this: *mut Self) -> bool { true }

    /// *
    /// Optional name prefix. It is used in Chrome for tagging detached nodes.
    #[inline]
    pub unsafe fn NamePrefix(this: *mut Self) -> *const i8 { std::ptr::null::<i8>() }

    /// *
    /// Returns the NativeObject that can be used for querying the
    /// |HeapSnapshot|.
    #[inline]
    pub unsafe fn GetNativeObject(this: *mut Self) -> *mut rt::c_void { std::ptr::null_mut::<rt::c_void>() }

    /// *
    /// Detachedness state of a given object. While unkown in general, there may
    /// be objects that specifically know their state. V8 passes this information
    /// along in the snapshot. Users of the snapshot may use it to annotate the
    /// object graph.
    #[inline]
    pub unsafe fn GetDetachedness(this: *mut Self) -> EmbedderGraph_Node_Detachedness {
        embedder_graph_node_detachedness::kUnknown
    }

    /// *
    /// Returns the address of the object in the embedder heap, or nullptr to not
    /// specify the address. If this address is provided, then V8 can generate
    /// consistent IDs for objects across subsequent heap snapshots, which allows
    /// devtools to determine which objects were retained from one snapshot to
    /// the next. This value is used only if GetNativeObject returns nullptr.
    #[inline]
    pub unsafe fn GetAddress(this: *mut Self) -> *const rt::c_void { std::ptr::null::<rt::c_void>() }
}

impl EmbedderGraph {
    /// *
    /// Adds an edge that represents a weak reference from the given
    /// node |from| to the given node |to|. The nodes must be added to the graph
    /// before calling this function.
    ///
    /// If name is nullptr, the edge will have auto-increment indexes, otherwise
    /// it will be named accordingly.
    #[inline]
    pub unsafe fn AddWeakEdge(
        this: *mut Self,
        from: *mut EmbedderGraph_Node,
        to: *mut EmbedderGraph_Node,
        name: *const i8,
    ) {
        EmbedderGraphImpl::AddEdge(this as *mut EmbedderGraphImpl, from, to, name);
    }

    /// *
    /// Adds a count of bytes that are not associated with any particular Node.
    /// An embedder may use this to represent the size of nodes which were omitted
    /// from this EmbedderGraph despite being retained by the graph, or other
    /// overhead costs. This number will contribute to the total size in a heap
    /// snapshot, without being represented in the object graph.
    #[inline]
    pub unsafe fn AddNativeSize(this: *mut Self, size: usize) {}

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectPredicate_vtable {
    pub destroy: unsafe fn(*mut QueryObjectPredicate),
    pub delete: unsafe fn(*mut QueryObjectPredicate),
    pub Filter: unsafe fn(*mut QueryObjectPredicate, usize) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QueryObjectPredicate {
    pub vptr: *const rt::Table,
}

pub static QueryObjectPredicate_VTABLE: rt::Const<(rt::VTable<QueryObjectPredicate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: QueryObjectPredicate_vtable {
            destroy: QueryObjectPredicate::dtor,
            delete: |p0| unsafe {
                QueryObjectPredicate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Filter: |p0, p1| rt::pure_virtual(),
        },
    },));

impl QueryObjectPredicate {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const QueryObjectPredicate_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// *
/// Interface for controlling heap profiling. Instance of the
/// profiler can be retrieved using v8::Isolate::GetHeapProfiler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler {
    pub _empty: u8,
}

pub type HeapProfiler_SamplingFlags = u32;
impl HeapProfiler {
    pub const kSamplingNoFlags: HeapProfiler_SamplingFlags = 0;
    pub const kSamplingForceGC: HeapProfiler_SamplingFlags = 1 << 0;
    pub const kSamplingIncludeObjectsCollectedByMajorGC: HeapProfiler_SamplingFlags = 1 << 1;
    pub const kSamplingIncludeObjectsCollectedByMinorGC: HeapProfiler_SamplingFlags = 1 << 2;

    /// *
    /// A constant for invalid SnapshotObjectId. GetSnapshotObjectId will return
    /// it in case heap profiler cannot find id  for the object passed as
    /// parameter. HeapSnapshot::GetNodeById will always return NULL for such id.
    pub const kUnknownObjectId: u32 = 0;
}

pub static HeapProfiler_kUnknownObjectId_: rt::Const<u32> = rt::Const::new(HeapProfiler::kUnknownObjectId);

/// *
/// Callback interface for retrieving user friendly names of a V8::Context
/// objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_ContextNameResolver_vtable {
    pub GetName: unsafe fn(*mut HeapProfiler_ContextNameResolver, usize) -> *const i8,
    pub destroy: unsafe fn(*mut HeapProfiler_ContextNameResolver),
    pub delete: unsafe fn(*mut HeapProfiler_ContextNameResolver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_ContextNameResolver {
    pub vptr: *const rt::Table,
}

pub static HeapProfiler_ContextNameResolver_VTABLE: rt::Const<(rt::VTable<HeapProfiler_ContextNameResolver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapProfiler_ContextNameResolver_vtable {
            GetName: |p0, p1| rt::pure_virtual(),
            destroy: HeapProfiler_ContextNameResolver::dtor,
            delete: |p0| unsafe {
                HeapProfiler_ContextNameResolver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl HeapProfiler_ContextNameResolver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const HeapProfiler_ContextNameResolver_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type HeapProfiler_HeapSnapshotMode = i32;
pub mod heap_profiler_heap_snapshot_mode {
    /// *
    /// Heap snapshot for regular developers.
    pub const kRegular: i32 = 0;
    /// *
    /// Heap snapshot is exposing internals that may be useful for experts.
    pub const kExposeInternals: i32 = 1;
}

pub type HeapProfiler_NumericsMode = i32;
pub mod heap_profiler_numerics_mode {
    /// *
    /// Numeric values are hidden as they are values of the corresponding
    /// objects.
    pub const kHideNumericValues: i32 = 0;
    /// *
    /// Numeric values are exposed in artificial fields.
    pub const kExposeNumericValues: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProfiler_HeapSnapshotOptions {
    /// *
    /// The control used to report intermediate progress to.
    pub control: *mut ActivityControl,
    /// *
    /// The resolver used by the snapshot generator to get names for v8::Context
    /// objects.
    pub context_name_resolver: *mut HeapProfiler_ContextNameResolver,
    /// *
    /// Mode for taking the snapshot, see `HeapSnapshotMode`.
    pub snapshot_mode: HeapProfiler_HeapSnapshotMode,
    /// *
    /// Mode for dealing with numeric values, see `NumericsMode`.
    pub numerics_mode: HeapProfiler_NumericsMode,
    /// *
    /// Whether stack is considered as a root set.
    pub stack_state: EmbedderStackState,
}

impl HeapProfiler_HeapSnapshotOptions {
    /// Manually define default constructor here to be able to use it in
    /// `TakeSnapshot()` below.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            control: std::ptr::null_mut::<ActivityControl>(),
            context_name_resolver: std::ptr::null_mut::<HeapProfiler_ContextNameResolver>(),
            snapshot_mode: heap_profiler_heap_snapshot_mode::kRegular,
            numerics_mode: heap_profiler_numerics_mode::kHideNumericValues,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
        }
    }
}

impl HeapProfiler {
    /// *
    /// Default value of persistent handle class ID. Must not be used to
    /// define a class. Can be used to reset a class of a persistent
    /// handle.
    pub const kPersistentHandleNoClassId: u16 = 0;
}

/// *
/// A struct for exporting HeapStats data from V8, using "push" model.
/// See HeapProfiler::GetHeapStats.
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

/// *
/// Note that this enum may be extended in the future. Please include a default
/// case if this enum is used in a switch statement.
pub type CodeEventType = u32;
pub const kUnknownType: CodeEventType = 0;
pub const kBuiltinType: CodeEventType = 1;
pub const kCallbackType: CodeEventType = 2;
pub const kEvalType: CodeEventType = 3;
pub const kFunctionType: CodeEventType = 4;
pub const kInterpretedFunctionType: CodeEventType = 5;
pub const kHandlerType: CodeEventType = 6;
pub const kBytecodeHandlerType: CodeEventType = 7;
pub const kLazyCompileType: CodeEventType = 8;
pub const kRegExpType: CodeEventType = 9;
pub const kScriptType: CodeEventType = 10;
pub const kStubType: CodeEventType = 11;
pub const kRelocationType: CodeEventType = 12;

/// *
/// Representation of a code creation event
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEvent {
    pub _empty: u8,
}

/// *
/// Interface to listen to code creation and code relocation events.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventHandler_vtable {
    pub destroy: unsafe fn(*mut CodeEventHandler),
    pub delete: unsafe fn(*mut CodeEventHandler),
    pub Handle: unsafe fn(*mut CodeEventHandler, *mut CodeEvent),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventHandler {
    pub vptr: *const rt::Table,
    pub internal_listener_: *mut rt::c_void,
}

pub static CodeEventHandler_VTABLE: rt::Const<(rt::VTable<CodeEventHandler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeEventHandler_vtable {
        destroy: CodeEventHandler::dtor,
        delete: |p0| unsafe {
            CodeEventHandler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Handle: |p0, p1| rt::pure_virtual(),
    },
},));
