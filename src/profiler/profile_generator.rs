// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profile-generator-inl.h, src/profiler/profile-generator.cc, src/profiler/profile-generator.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_embedder_state_scope::{EmbedderStateTag, embedder_state_tag};
use crate::include::v8_internal::{HEAP_OBJECT_TAG, NULL_ADDRESS};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{Task, TaskRunner};
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSource,
    CpuProfilingMode, CpuProfilingOptions, CpuProfilingResult, CpuProfilingStatus, DiscardedSamplesDelegate, LineTick,
    OutputStream,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::map;
use crate::lib::algorithm::{any_of, find_if, lower_bound};
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, __atomic_base, atomic, atomic_thread_fence};
use crate::lib::compare::{CmpUnspecifiedParam, ge, le_2};
use crate::lib::deque::deque;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::{__wrap_iter, distance_2, eq_wrap_iter, ne_ptr___wrap_iter};
use crate::lib::map::{MapConstIteratorCodeEntryMapInfo, MultimapCodeEntryMapInfo, ne, ne_tree_const_iterator};
use crate::lib::memory::{
    NewWithNativeModule, allocator, default_delete, eq_unique_ptr, make_unique_with_args_2, shared_ptr, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_294_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    UnorderedMapI32I32Pair, UnorderedMapProfileStackTrace, eq, eq_hash_const_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetCodeEntryEquals;
use crate::lib::utility::pair;
use crate::lib::vector::{ProfileStackTrace, VectorCpuProfile, vector};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_31, BIT_FIELD_SHIFT_8, BitField};
use crate::src::base::hashing::Hasher;
use crate::src::base::iterator::reversed_vector;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{BailoutReason, get_bailout_reason};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_DEOPTIMIZATION_ID;
use crate::src::copies::lib::algorithm::find_if_cpu_profile;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::name::Name;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, TraceID, add_trace_event_with_arg1_name_traced_value,
};
use crate::src::tracing::traced_value::TracedValue;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::base::thread_id::ThreadId};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineAndColumn {
    pub line: i32,
    pub column: i32,
}

/// Provides a mapping from the offsets within generated code or a bytecode array
/// to the source line and inlining id.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable {
    /// This is logically a map, but we store it as a vector of tuples, sorted by
    /// the pc offset, so that we can save space and look up items using binary
    /// search.
    pub pc_offsets_to_lines: vector<SourcePositionTuple, allocator<SourcePositionTuple>>,
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn destroy(&self) { self.pc_offsets_to_lines.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTuple {
    pub pc_offset: i32,
    pub line_number: i32,
    pub column_number: i32,
    pub inlining_id: i32,
}

impl SourcePositionTuple {
    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.pc_offset < other.pc_offset }
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { pc_offsets_to_lines: vector::new() } }
}

impl rt::Destroy for SourcePositionTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTable) { SourcePositionTable::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry {
    pub bit_field: u32,
    pub ref_count: atomic<usize, __atomic_base<usize>>,
    pub name: Ptr<i8>,
    pub resource_name: Ptr<i8>,
    pub line_and_column: LineAndColumn,
    pub script_id: i32,
    pub position: i32,
    pub line_info: unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>,
    pub rare_data: unique_ptr<CodeEntryRareData, default_delete<CodeEntryRareData>>,
    pub instruction_start: usize,
    pub heap_object_location: Ptr<usize>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeEntryCodeType {
    JS,
    WASM,
    OTHER,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryEquals {
    pub _empty: u8,
}

impl CodeEntryEquals {
    #[inline]
    pub unsafe fn call(self, lhs: Ptr<CodeEntry>, rhs: Ptr<CodeEntry>) -> bool { lhs.is_same_function_as(rhs) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryHasher {
    pub _empty: u8,
}

impl CodeEntryHasher {
    #[inline]
    pub unsafe fn call(self, e: Ptr<CodeEntry>) -> usize { e.get_hash() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryRareData {
    pub deopt_reason: Ptr<i8>,
    pub bailout_reason: Ptr<i8>,
    pub deopt_id: i32,
    pub inline_stacks: UnorderedMapProfileStackTrace,
    pub inline_entries: UnorderedSetCodeEntryEquals,
    pub deopt_inlined_frames: vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>,
}

impl CodeEntryCodeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::JS as i32 || number > Self::OTHER as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CodeEntry {
    #[inline]
    pub unsafe fn destroy(&self) {
        // No alive handles should be associated with the CodeEntry at time of
        // destruction.
        rt::dcheck!(self.heap_object_location.is_null());
        // DCHECK_EQ(ref_count, 0UL);
        self.rare_data.destroy::<(), (), (), ()>();
        self.line_info.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn name(&self) -> Ptr<i8> { self.name }

    #[inline]
    pub unsafe fn resource_name(&self) -> Ptr<i8> { self.resource_name }

    #[inline]
    pub unsafe fn line_and_column(&self) -> LineAndColumn { self.line_and_column }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn line_info(&self) -> Ptr<SourcePositionTable> { self.line_info.get() }

    #[inline]
    pub unsafe fn script_id(&self) -> i32 { self.script_id }

    #[inline]
    pub unsafe fn set_script_id(&self, script_id: i32) { self.m().script_id = script_id; }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.position }

    #[inline]
    pub unsafe fn set_position(&self, position: i32) { self.m().position = position; }

    #[inline]
    pub unsafe fn set_bailout_reason(&self, bailout_reason: Ptr<i8>) {
        self.ensure_rare_data().m().bailout_reason = bailout_reason;
    }

    #[inline]
    pub unsafe fn bailout_reason(&self) -> Ptr<i8> {
        if self.rare_data.to_bool() { self.rare_data.bailout_reason } else { *EMPTY_BAILOUT_REASON.p() }
    }

    #[inline]
    pub unsafe fn has_deopt_info(&self) -> bool {
        self.rare_data.to_bool() && self.rare_data.deopt_id != NO_DEOPTIMIZATION_ID
    }

    #[inline]
    pub unsafe fn clear_deopt_info(&self) {
        if !self.rare_data.to_bool() {
            return;
        }
        // TODO(alph): Clear rare_data if that was the only field in use.
        self.rare_data.m().deopt_reason = *NO_DEOPT_REASON.p();
        self.rare_data.m().deopt_id = NO_DEOPTIMIZATION_ID;
    }

    #[inline]
    pub unsafe fn code_type_string(&self) -> Ptr<i8> {
        match <BitField<CodeEntryCodeType, 29, 2>>::decode(self.bit_field) {
            CodeEntryCodeType::JS => c"JS".p(),
            CodeEntryCodeType::WASM => c"wasm".p(),
            CodeEntryCodeType::OTHER => c"other".p(),
        }
    }

    /// Returns the start address of the instruction segment represented by this
    /// CodeEntry. Used as a key in the containing InstructionStreamMap.
    #[inline]
    pub unsafe fn instruction_start(&self) -> usize { self.instruction_start }

    #[inline]
    pub unsafe fn set_instruction_start(&self, address: usize) { self.m().instruction_start = address; }

    #[inline]
    pub unsafe fn heap_object_location_address(&self) -> Ptr<Ptr<usize>> { self.heap_object_location.p() }

    #[inline]
    pub unsafe fn builtin(&self) -> Builtin {
        <BitField<Builtin, 8, 20>>::decode::<{ <BitField<Builtin, 8, 20>>::MASK_BUILTIN }, { BIT_FIELD_SHIFT_8 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn is_shared_cross_origin(&self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>(self.bit_field)
    }

    /// Returns whether or not the lifetime of this CodeEntry is reference
    /// counted, and managed by an InstructionStreamMap.
    #[inline]
    pub unsafe fn is_ref_counted(&self) -> bool {
        <BitField<bool, 28, 1>>::decode::<{ <BitField<bool, 28, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn code_tag(&self) -> CodeTag { <BitField<CodeTag, 0, 4>>::decode(self.bit_field) }
}

impl CodeEntryRareData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            deopt_reason: *NO_DEOPT_REASON.p(),
            bailout_reason: *EMPTY_BAILOUT_REASON.p(),
            deopt_id: NO_DEOPTIMIZATION_ID,
            inline_stacks: UnorderedMapProfileStackTrace::new(),
            inline_entries: UnorderedSetCodeEntryEquals::new(),
            deopt_inlined_frames: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.deopt_inlined_frames.destroy();
        self.inline_entries.destroy();
        self.inline_stacks.destroy();
    }
}

impl CodeEntry {
    #[inline]
    pub unsafe fn mark_ref_counted(&self) {
        self.m().bit_field = <BitField<bool, 28, 1>>::update::<
            { <BitField<bool, 28, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_28 },
        >(self.bit_field, true);
        self.ref_count.assign(1);
    }

    #[inline]
    // DCHECK(is_ref_counted());
    // DCHECK_LT(ref_count, std::numeric_limits<size_t>::max());
    pub unsafe fn add_ref(&self) -> usize { self.ref_count.inc() }

    #[inline]
    // DCHECK(is_ref_counted());
    // DCHECK_GT(ref_count, 0UL);
    pub unsafe fn dec_ref(&self) -> usize { self.ref_count.dec() }
}

impl rt::Destroy for CodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntry) { CodeEntry::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryAndPosition {
    pub code_entry: Ptr<CodeEntry>,
    pub line_and_column: LineAndColumn,
}

/// Filters stack frames from sources other than a target native context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextFilter {
    pub native_context_address: usize,
}

impl ContextFilter {
    #[inline]
    pub unsafe fn new(native_context_address: usize) -> Self { Self { native_context_address } }

    #[inline]
    pub unsafe fn accept(self, native_context_address: usize) -> bool {
        if self.native_context_address == NULL_ADDRESS {
            return true;
        }
        (native_context_address & !HEAP_OBJECT_TAG as usize) == self.native_context_address
    }

    /// Update the context's tracked address based on VM-thread events.
    #[inline]
    pub unsafe fn set_native_context_address(&self, address: usize) { self.m().native_context_address = address; }

    #[inline]
    pub unsafe fn native_context_address(self) -> usize { self.native_context_address }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub tree: Ptr<ProfileTree>,
    pub entry: Ptr<CodeEntry>,
    pub self_ticks: u32,
    pub children: unordered_map<CodeEntryAndPosition, Ptr<ProfileNode>, ProfileNodeHasher, ProfileNodeEquals>,
    pub line_and_column: LineAndColumn,
    pub children_list: vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>,
    pub parent: Ptr<ProfileNode>,
    pub id: u32,
    /// maps line and column --> number of ticks
    pub line_and_column_ticks: UnorderedMapI32I32Pair,
    pub deopt_infos: vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeEquals {
    pub _empty: u8,
}

impl ProfileNodeEquals {
    #[inline]
    pub unsafe fn call(self, lhs: CodeEntryAndPosition, rhs: CodeEntryAndPosition) -> bool {
        lhs.code_entry.is_same_function_as(rhs.code_entry)
            && lhs.line_and_column.line == rhs.line_and_column.line
            && lhs.line_and_column.column == rhs.line_and_column.column
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNodeHasher {
    pub _empty: u8,
}

impl ProfileNodeHasher {
    #[inline]
    pub unsafe fn call(self, pair: CodeEntryAndPosition) -> usize {
        let hasher = Hasher::with_seed(pair.code_entry.get_hash());
        hasher.add_i32(pair.line_and_column.line);
        hasher.add_i32(pair.line_and_column.column);
        hasher.hash()
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn increment_self_ticks(&self) { self.m().self_ticks = self.self_ticks.wrapping_add(1); }

    #[inline]
    pub unsafe fn entry(&self) -> Ptr<CodeEntry> { self.entry }

    #[inline]
    pub unsafe fn self_ticks(&self) -> u32 { self.self_ticks }

    #[inline]
    pub unsafe fn children(&self) -> Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>> { self.children_list.p() }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }

    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Self> { self.parent }

    #[inline]
    pub unsafe fn line_and_column(&self) -> LineAndColumn {
        if self.line_and_column.line != 0 { self.line_and_column } else { self.entry.line_and_column() }
    }

    #[inline]
    pub unsafe fn get_hit_line_count(&self) -> u32 { self.line_and_column_ticks.size() as u32 }

    #[inline]
    pub unsafe fn deopt_infos(&self) -> Ptr<vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>> {
        self.deopt_infos.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTree {
    pub pending_nodes: vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>,
    pub next_node_id: u32,
    pub isolate: Ptr<Isolate>,
    pub code_entries: Ptr<CodeEntryStorage>,
    pub root: Ptr<ProfileNode>,
}

impl ProfileTree {
    #[inline]
    pub unsafe fn root(&self) -> Ptr<ProfileNode> { self.root }

    #[inline]
    pub unsafe fn next_node_id(&self) -> u32 {
        let v = self.next_node_id;
        self.m().next_node_id = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn print(&self) { self.root.print(0); }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn enqueue_node(&self, node: Ptr<ProfileNode>) { self.pending_nodes.push_back_copy(node); }

    #[inline]
    pub unsafe fn pending_nodes_count(&self) -> usize { self.pending_nodes.size() }

    #[inline]
    pub unsafe fn take_pending_nodes(&self, ret: Ptr<vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>>) {
        *ret.m() = vector::new_move(self.pending_nodes.p());
    }

    #[inline]
    pub unsafe fn code_entries(&self) -> Ptr<CodeEntryStorage> { self.code_entries }
}

impl rt::Destroy for ProfileTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileTree) { ProfileTree::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile {
    pub title: Ptr<i8>,
    pub options: CpuProfilingOptions,
    pub delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    pub context_filter: ContextFilter,
    pub start_time: TimeTicks,
    pub end_time: TimeTicks,
    pub samples: deque<CpuProfileSampleInfo>,
    pub top_down: ProfileTree,
    pub profiler: Ptr<CpuProfiler>,
    pub streaming_next_sample: usize,
    pub id: u32,
    /// Number of microseconds worth of profiler ticks that should elapse before
    /// the next sample is recorded.
    pub next_sample_delta: TimeDelta,
}

impl CpuProfile {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.top_down.destroy();
        self.samples.destroy::<9, 9>();
        self.delegate.destroy::<(), (), (), ()>();
        self.options.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileSampleInfo {
    pub node: Ptr<ProfileNode>,
    pub timestamp: TimeTicks,
    pub line_and_column: LineAndColumn,
    pub state_tag: StateTag,
    pub embedder_state_tag: EmbedderStateTag,
    pub trace_id: optional_2<usize>,
    pub sample_context: Ptr<rt::c_void>,
}

impl CpuProfile {
    #[inline]
    pub unsafe fn title(&self) -> Ptr<i8> { self.title }

    #[inline]
    pub unsafe fn top_down(&self) -> Ptr<ProfileTree> { self.top_down.p() }

    #[inline]
    pub unsafe fn samples_count(&self) -> i32 { self.samples.size() as i32 }

    #[inline]
    pub unsafe fn sample(&self, index: i32) -> Ptr<CpuProfileSampleInfo> { self.samples.index::<9>(index as usize) }

    #[inline]
    pub unsafe fn sampling_interval_us(&self) -> isize { self.options.sampling_interval_us() as isize }

    #[inline]
    pub unsafe fn start_time(&self) -> TimeTicks { self.start_time }

    #[inline]
    pub unsafe fn end_time(&self) -> TimeTicks { self.end_time }

    #[inline]
    pub unsafe fn cpu_profiler(&self) -> Ptr<CpuProfiler> { self.profiler }

    #[inline]
    pub unsafe fn context_filter(&self) -> Ptr<ContextFilter> { self.context_filter.p() }

    #[inline]
    pub unsafe fn id(&self) -> u32 { self.id }
}

impl rt::Destroy for CpuProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfile) { CpuProfile::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTask {
    pub base: Task,
    pub delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
}

rt::derives!(CpuProfileMaxSamplesCallbackTask, base: Task);

impl CpuProfileMaxSamplesCallbackTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CpuProfileMaxSamplesCallbackTaskVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE));
        self.delegate.destroy::<(), (), (), ()>();
        Task::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> Self {
        let _delegate = rt::guard(delegate.p());
        let mut this = Self { base: Task::new(), delegate: unique_ptr::new_move(delegate.p()) };
        this.vptr = Ptr::new(rt::table!(CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(&self) { self.delegate.notify(); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTaskVtable {
    pub destroy: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub delete: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub run: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
}

#[cfg(not(feature = "libv8.so"))]
pub static CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE: rt::Const<(
    rt::VTable<CpuProfileMaxSamplesCallbackTaskVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CpuProfileMaxSamplesCallbackTaskVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

rt::forward!(CpuProfileMaxSamplesCallbackTask as NewWithNativeModule<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>>: new(delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamMap {
    pub code_map: MultimapCodeEntryMapInfo,
    pub code_entries: Ptr<CodeEntryStorage>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryMapInfo {
    pub entry: Ptr<CodeEntry>,
    pub size: u32,
}

#[cfg(not(feature = "libv8.so"))]
impl InstructionStreamMap {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn size(&self) -> usize { self.code_map.size() }
}

impl rt::Destroy for InstructionStreamMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStreamMap) { InstructionStreamMap::destroy(&*this) }
}

/// Manages the lifetime of CodeEntry objects, and stores shared resources
/// between them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryStorage {
    pub function_and_resource_names: StringsStorage,
}

impl CodeEntryStorage {
    #[inline]
    pub unsafe fn construct(&self) {
        self.function_and_resource_names.construct(V8_FLAGS.heap_snapshot_string_limit.value());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.function_and_resource_names.destroy(); }

    #[inline]
    pub unsafe fn create_bool_ref_ref(
        args: CodeTag,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: LineAndColumn,
        args_5: Ptr<Ptr<rt::c_void>>,
        args_6: Ptr<bool>,
    ) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                *args_6,
                CodeEntryCodeType::JS,
            ),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn create_bool(
        args: CodeTag,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: LineAndColumn,
        args_5: Ptr<Ptr<rt::c_void>>,
        args_6: Ptr<bool>,
        args_7: Ptr<CodeEntryCodeType>,
    ) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(args, args_2, args_3, args_4, unique_ptr::from_ptrrtcvoid(Ptr::null()), *args_6, *args_7),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn create_2(
        args: CodeTag,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: LineAndColumn,
        args_5: Ptr<Ptr<rt::c_void>>,
    ) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn create<const N: usize>(args: CodeTag, args_2: Ptr<[i8; N]>) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(
                args,
                args_2.cast(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn create_bool_ref(
        args: CodeTag,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: LineAndColumn,
        args_5: Ptr<unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>>,
        args_6: Ptr<bool>,
    ) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(args, args_2, args_3, args_4, unique_ptr::new_move(args_5), *args_6, CodeEntryCodeType::JS),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn create_str(args: CodeTag, args_2: Ptr<i8>) -> Ptr<CodeEntry> {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()).cast::<CodeEntry>(),
            CodeEntry::new(
                args,
                args_2,
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        entry.mark_ref_counted();
        entry
    }

    #[inline]
    pub unsafe fn strings(&self) -> Ptr<StringsStorage> { self.function_and_resource_names.p() }
}

impl rt::Destroy for CodeEntryStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntryStorage) { CodeEntryStorage::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection {
    pub resource_names: StringsStorage,
    pub finished_profiles: VectorCpuProfile,
    pub profiler: Ptr<CpuProfiler>,
    /// Accessed by VM thread and profile generator thread.
    pub current_profiles: VectorCpuProfile,
    pub current_profiles_mutex: RecursiveMutex,
    pub isolate: Ptr<Isolate>,
}

impl CpuProfilesCollection {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.current_profiles_mutex.destroy();
        self.current_profiles.destroy_2();
        self.finished_profiles.destroy_2();
        self.resource_names.destroy();
    }

    #[inline]
    pub unsafe fn set_cpu_profiler(&self, profiler: Ptr<CpuProfiler>) { self.m().profiler = profiler; }

    #[inline]
    pub unsafe fn profiles(&self) -> Ptr<VectorCpuProfile> { self.finished_profiles.p() }

    #[inline]
    pub unsafe fn get_name(&self, name: Tagged<Name>) -> Ptr<i8> { self.resource_names.get_name(name) }

    /// Limits the number of profiles that can be simultaneously collected.
    pub const MAX_SIMULTANEOUS_PROFILES: i32 = 100;
}

impl rt::Destroy for CpuProfilesCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfilesCollection) { CpuProfilesCollection::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileJSONSerializer {
    pub profile: Ptr<CpuProfile>,
    pub writer: Ptr<OutputStreamWriter>,
}

impl CpuProfileJSONSerializer {
    #[inline]
    pub unsafe fn new(profile: Ptr<CpuProfile>) -> Self { Self { profile, writer: Ptr::null() } }
}

impl CodeEntry {
    // Include the non-inl header before the rest of the headers.

    /// CodeEntry may reference strings (|name|, |resource_name|) managed by a
    /// StringsStorage instance. These must be freed via release_strings.
    #[inline]
    pub unsafe fn new(
        tag: CodeTag,
        name: Ptr<i8>,
        resource_name: Ptr<i8>,
        line_and_column: LineAndColumn,
        mut line_info: unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>,
        is_shared_cross_origin: bool,
        code_type: CodeEntryCodeType,
    ) -> Self {
        let _line_info = rt::guard(line_info.p());
        Self {
            bit_field: <BitField<CodeTag, 0, 4>>::encode(tag)
                | <BitField<Builtin, 8, 20>>::encode_builtin(builtin::Illegal)
                | <BitField<CodeEntryCodeType, 29, 2>>::encode(code_type)
                | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>(is_shared_cross_origin),
            ref_count: atomic::from_value(0),
            name,
            resource_name,
            line_and_column,
            script_id: UnboundScript::NO_SCRIPT_ID,
            position: 0,
            line_info: unique_ptr::new_move(line_info.p()),
            rare_data: unique_ptr::new(),
            instruction_start: NULL_ADDRESS,
            heap_object_location: Ptr::null(),
        }
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn construct(
        &self,
        tree: Ptr<ProfileTree>,
        entry: Ptr<CodeEntry>,
        parent: Ptr<Self>,
        line_and_column: LineAndColumn,
    ) {
        self.m().tree = tree;
        self.m().entry = entry;
        self.m().self_ticks = 0;
        self.m().children =
            unordered_map::<CodeEntryAndPosition, Ptr<Self>, ProfileNodeHasher, ProfileNodeEquals>::new();
        self.m().line_and_column = line_and_column;
        self.m().children_list = vector::<Ptr<Self>, allocator<Ptr<Self>>>::new();
        self.m().parent = parent;
        self.m().id = tree.next_node_id();
        self.m().line_and_column_ticks = UnorderedMapI32I32Pair::new();
        self.m().deopt_infos = vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::new();
        self.tree.enqueue_node(self.p());
        if !self.tree.code_entries().is_null() {
            self.tree.code_entries().add_ref(self.entry);
        }
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.tree.isolate() }
}

impl SourcePositionTable {
    pub unsafe fn set_position(&self, pc_offset: i32, pos: LineAndColumn, inlining_id: i32) {
        rt::dcheck!(pc_offset >= 0);
        rt::dcheck!(pos.line > 0); // The 1-based number of the source line.
        // It's possible that we map multiple source positions to a pc_offset in
        // optimized code. Usually these map to the same line, so there is no
        // difference here as we only store line number and not line/col in the form
        // of a script offset. Ignore any subsequent sets to the same offset.
        if !self.pc_offsets_to_lines.empty() && self.pc_offsets_to_lines.back_mut().pc_offset == pc_offset {
            return;
        }
        // Check that we are inserting in ascending order, so that the vector remains
        // sorted.
        // DCHECK(pc_offsets_to_lines.empty() || pc_offsets_to_lines.back().pc_offset < pc_offset);
        if self.pc_offsets_to_lines.empty()
            || self.pc_offsets_to_lines.back_mut().line_number != pos.line
            || self.pc_offsets_to_lines.back_mut().column_number != pos.column
            || self.pc_offsets_to_lines.back_mut().inlining_id != inlining_id
        {
            self.pc_offsets_to_lines.push_back_move(SourcePositionTuple {
                pc_offset,
                line_number: pos.line,
                column_number: pos.column,
                inlining_id,
            });
        }
    }

    pub unsafe fn get_source_line_number(&self, pc_offset: i32) -> i32 { self.get_tuple(pc_offset).line_number }

    pub unsafe fn get_source_column_number(&self, pc_offset: i32) -> i32 { self.get_tuple(pc_offset).column_number }

    pub unsafe fn get_source_line_and_column(&self, pc_offset: i32) -> LineAndColumn {
        let tuple = self.get_tuple(pc_offset);
        LineAndColumn { line: tuple.line_number, column: tuple.column_number }
    }

    pub unsafe fn get_inlining_id(&self, pc_offset: i32) -> i32 { self.get_tuple(pc_offset).inlining_id }

    pub unsafe fn get_tuple(&self, pc_offset: i32) -> Ptr<SourcePositionTuple> {
        if self.pc_offsets_to_lines.empty() {
            return EMPTY_TUPLE_STATIC.p();
        }
        let it = lower_bound(
            self.pc_offsets_to_lines.begin(),
            self.pc_offsets_to_lines.end(),
            Ptr::to(&mut SourcePositionTuple {
                pc_offset,
                line_number: 0,
                column_number: 0,
                inlining_id: SourcePosition::NOT_INLINED,
            }),
        );
        if !eq_wrap_iter(it, self.pc_offsets_to_lines.begin()) {
            it.dec();
        }
        it.deref()
    }
}

pub const EMPTY_TUPLE: SourcePositionTuple = SourcePositionTuple {
    pc_offset: -1,
    line_number: CpuProfileNode::NO_LINE_NUMBER_INFO,
    column_number: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
    inlining_id: SourcePosition::NOT_INLINED,
};

pub static EMPTY_TUPLE_STATIC: rt::Const<SourcePositionTuple> = rt::Const::new(EMPTY_TUPLE);

impl SourcePositionTable {
    pub unsafe fn size(&self) -> usize {
        size_of::<Self>()
            .wrapping_add(self.pc_offsets_to_lines.capacity().wrapping_mul(size_of::<SourcePositionTuple>()))
    }

    pub unsafe fn print(&self) {
        OS::print(c" - source position table at %p\n".p(), rt::va!(self.p()));
        for pos_info in rt::each(self.pc_offsets_to_lines.begin().__i, self.pc_offsets_to_lines.end().__i) {
            OS::print(
                c"    %d --> line_number: %d inlining_id: %d\n".p(),
                rt::va!(pos_info.pc_offset, pos_info.line_number, pos_info.inlining_id),
            );
        }
    }
}

pub static EMPTY_RESOURCE_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(rt::EMPTY.as_ptr()));

pub static EMPTY_BAILOUT_REASON: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(rt::EMPTY.as_ptr()));

pub static NO_DEOPT_REASON: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(rt::EMPTY.as_ptr()));

pub static PROGRAM_ENTRY_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"(program)".as_ptr()));

pub static IDLE_ENTRY_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"(idle)".as_ptr()));

pub static GARBAGE_COLLECTOR_ENTRY_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"(garbage collector)".as_ptr()));

pub static UNRESOLVED_FUNCTION_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"(unresolved function)".as_ptr()));

pub static ROOT_ENTRY_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"(root)".as_ptr()));

impl CodeEntry {
    pub unsafe fn program_entry() -> Ptr<Self> {
        if PROGRAM_ENTRY_GUARD.begin() {
            PROGRAM_ENTRY.p().construct_code_tag(
                CodeTag::Function,
                *PROGRAM_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut false),
                Ptr::to(&mut CodeEntryCodeType::OTHER),
            );
            PROGRAM_ENTRY_GUARD.end();
        }
        PROGRAM_ENTRY.p().get()
    }
}

pub static PROGRAM_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static PROGRAM_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn idle_entry() -> Ptr<Self> {
        if IDLE_ENTRY_GUARD.begin() {
            IDLE_ENTRY.p().construct_code_tag(
                CodeTag::Function,
                *IDLE_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut false),
                Ptr::to(&mut CodeEntryCodeType::OTHER),
            );
            IDLE_ENTRY_GUARD.end();
        }
        IDLE_ENTRY.p().get()
    }
}

pub static IDLE_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static IDLE_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn gc_entry() -> Ptr<Self> {
        if GC_ENTRY_GUARD.begin() {
            GC_ENTRY.p().construct_code_tag(
                CodeTag::Builtin,
                *GARBAGE_COLLECTOR_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut false),
                Ptr::to(&mut CodeEntryCodeType::OTHER),
            );
            GC_ENTRY_GUARD.end();
        }
        GC_ENTRY.p().get()
    }
}

pub static GC_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static GC_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn unresolved_entry() -> Ptr<Self> {
        if UNRESOLVED_ENTRY_GUARD.begin() {
            UNRESOLVED_ENTRY.p().construct_code_tag(
                CodeTag::Function,
                *UNRESOLVED_FUNCTION_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut false),
                Ptr::to(&mut CodeEntryCodeType::OTHER),
            );
            UNRESOLVED_ENTRY_GUARD.end();
        }
        UNRESOLVED_ENTRY.p().get()
    }
}

pub static UNRESOLVED_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static UNRESOLVED_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn root_entry() -> Ptr<Self> {
        if ROOT_ENTRY_GUARD.begin() {
            ROOT_ENTRY.p().construct_code_tag(
                CodeTag::Function,
                *ROOT_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut false),
                Ptr::to(&mut CodeEntryCodeType::OTHER),
            );
            ROOT_ENTRY_GUARD.end();
        }
        ROOT_ENTRY.p().get()
    }
}

pub static ROOT_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static ROOT_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn get_hash(&self) -> usize {
        let hasher = Hasher::new();
        if self.script_id != UnboundScript::NO_SCRIPT_ID {
            hasher.add_i32(self.script_id);
            hasher.add_i32(self.position);
        } else {
            hasher.add_2::<Ptr<i8>, _, _>(self.name);
            hasher.add_2::<Ptr<i8>, _, _>(self.resource_name);
            hasher.add_i32(self.position);
        }
        hasher.hash()
    }

    pub unsafe fn is_same_function_as(&self, entry: Ptr<Self>) -> bool {
        if self.p() == entry {
            return true;
        }
        if self.script_id != UnboundScript::NO_SCRIPT_ID {
            return self.script_id == entry.script_id && self.position == entry.position;
        }
        self.name == entry.name
            && self.resource_name == entry.resource_name
            && self.line_and_column.line == entry.line_and_column.line
            && self.line_and_column.column == entry.line_and_column.column
    }

    pub unsafe fn set_builtin_id(&self, id: Builtin) {
        self.m().bit_field = <BitField<CodeTag, 0, 4>>::update::<{ <BitField<CodeTag, 0, 4>>::MASK_CODE_TAG }, 0, 0>(
            self.bit_field,
            CodeTag::Builtin,
        );
        self.m().bit_field = <BitField<Builtin, 8, 20>>::update_8(self.bit_field, id);
    }

    pub unsafe fn get_source_position(&self, pc_offset: i32) -> LineAndColumn {
        if self.line_info.to_bool() {
            return self.line_info.get_source_line_and_column(pc_offset);
        }
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
    }

    pub unsafe fn set_inline_stacks(
        &self,
        inline_entries: Ptr<UnorderedSetCodeEntryEquals>,
        inline_stacks: Ptr<UnorderedMapProfileStackTrace>,
    ) {
        let inline_entries_2 = inline_entries;
        self.ensure_rare_data().inline_entries.assign_move(inline_entries_2);
        self.rare_data.inline_stacks.assign_move(inline_stacks);
    }

    pub unsafe fn get_inline_stack(&self, pc_offset: i32) -> Ptr<ProfileStackTrace> {
        if !self.line_info.to_bool() {
            return Ptr::null();
        }
        let inlining_id = self.line_info.get_inlining_id(pc_offset);
        if inlining_id == SourcePosition::NOT_INLINED {
            return Ptr::null();
        }
        // DCHECK(rare_data);
        let it = self.rare_data.inline_stacks.find_mut_3(inlining_id.p());
        if !eq(it, self.rare_data.inline_stacks.end_mut()) { it.second.p() } else { Ptr::null() }
    }

    pub unsafe fn set_deopt_info(
        &self,
        deopt_reason: Ptr<i8>,
        deopt_id: i32,
        inlined_frames: Ptr<vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>>,
    ) {
        let rare_data = self.ensure_rare_data();
        rare_data.m().deopt_reason = deopt_reason;
        rare_data.m().deopt_id = deopt_id;
        rare_data.deopt_inlined_frames.assign_move(inlined_frames);
    }

    pub unsafe fn fill_function_info(&self, shared: Tagged<SharedFunctionInfo>) {
        if !is_script_heap_object(shared.script()) {
            return;
        }
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(shared.script());
        self.set_script_id(script.id());
        self.set_position(shared.start_position());
        if shared.all_optimization_disabled() {
            self.set_bailout_reason(get_bailout_reason(shared.disabled_optimization_reason()));
        }
    }

    pub unsafe fn estimated_size(&self) -> usize {
        let mut estimated_size: usize = 0;
        if self.rare_data.to_bool() {
            estimated_size = estimated_size.wrapping_add(size_of::<Ptr<CodeEntryRareData>>());
            let range = self.rare_data.inline_entries.p();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let inline_entry = begin.deref();
                estimated_size = estimated_size.wrapping_add((*inline_entry).estimated_size());
                begin.inc();
            }
            estimated_size =
                estimated_size.wrapping_add(self.rare_data.inline_entries.size().wrapping_mul(size_of::<Ptr<Self>>()));
            let range_2 = self.rare_data.inline_stacks.p();
            let begin_2 = range_2.begin_mut();
            let end_2 = range_2.end_mut();
            while !eq(begin_2, end_2) {
                let inline_stack_pair = begin_2.deref();
                estimated_size = estimated_size
                    .wrapping_add(inline_stack_pair.second.size().wrapping_mul(size_of::<CodeEntryAndPosition>()));
                begin_2.inc();
            }
            estimated_size = estimated_size.wrapping_add(
                self.rare_data
                    .inline_stacks
                    .size()
                    .wrapping_mul(size_of::<i32>() + size_of::<pair<i32, ProfileStackTrace>>()),
            );
            estimated_size = estimated_size.wrapping_add(
                self.rare_data.deopt_inlined_frames.capacity().wrapping_mul(size_of::<CpuProfileDeoptFrame>()),
            );
        }
        if self.line_info.to_bool() {
            estimated_size = estimated_size.wrapping_add(self.line_info.size());
        }
        size_of::<Self>().wrapping_add(estimated_size)
    }

    pub unsafe fn get_deopt_info(&self, ret: Ptr<CpuProfileDeoptInfo>) {
        rt::dcheck!(self.has_deopt_info());
        *ret.m() = CpuProfileDeoptInfo::new();
        let _info = rt::guard(ret);
        ret.m().deopt_reason = self.rare_data.deopt_reason;
        // DCHECK_NE(NO_DEOPTIMIZATION_ID, rare_data->deopt_id);
        if self.rare_data.deopt_inlined_frames.empty() {
            ret.stack.push_back_move(CpuProfileDeoptFrame {
                script_id: self.script_id,
                position: self.position().max(0) as usize,
            });
        } else {
            ret.stack.assign_value(self.rare_data.deopt_inlined_frames.p());
        }
        core::mem::forget(_info);
    }

    pub unsafe fn ensure_rare_data(&self) -> Ptr<CodeEntryRareData> {
        if !self.rare_data.to_bool() {
            // On platforms with store-store reordering, we need to ensure that the
            // field initializations in RareData complete before the pointer (in the
            // std::unique_ptr) becomes visible. Using an std::atomic for rare_data
            // would also work, but would penalize every read, also on platforms with
            // no store-store reordering (like x64).
            // See http://crbug.com/513435594 for additional details.
            let rare_data = rt::new_at(
                rt::operator_new(size_of::<CodeEntryRareData>()).cast::<CodeEntryRareData>(),
                CodeEntryRareData::new(),
            );
            atomic_thread_fence(MEMORY_ORDER_RELEASE);
            self.rare_data.reset::<(), (), (), ()>(rare_data);
        }
        self.rare_data.get()
    }

    /// Releases strings owned by this CodeEntry, which may be allocated in the
    /// provided StringsStorage instance. This instance is not stored directly
    /// with the CodeEntry in order to reduce memory footprint.
    /// Called before every destruction.
    pub unsafe fn release_strings(&self, strings: Ptr<StringsStorage>) {
        // DCHECK_EQ(ref_count, 0UL);
        if !self.name.is_null() {
            strings.release(self.name);
            self.m().name = Ptr::null();
        }
        if !self.resource_name.is_null() {
            strings.release(self.resource_name);
            self.m().resource_name = Ptr::null();
        }
    }

    pub unsafe fn print(&self) {
        OS::print(c"CodeEntry: at %p\n".p(), rt::va!(self.p()));
        OS::print(c" - name: %s\n".p(), rt::va!(self.name));
        OS::print(c" - resource_name: %s\n".p(), rt::va!(self.resource_name));
        OS::print(c" - line_number: %d\n".p(), rt::va!(self.line_and_column.line));
        OS::print(c" - column_number: %d\n".p(), rt::va!(self.line_and_column.column));
        OS::print(c" - script_id: %d\n".p(), rt::va!(self.script_id));
        OS::print(c" - position: %d\n".p(), rt::va!(self.position));
        if self.line_info.to_bool() {
            self.line_info.print();
        }
        if self.rare_data.to_bool() {
            OS::print(c" - deopt_reason: %s\n".p(), rt::va!(self.rare_data.deopt_reason));
            OS::print(c" - bailout_reason: %s\n".p(), rt::va!(self.rare_data.bailout_reason));
            OS::print(c" - deopt_id: %d\n".p(), rt::va!(self.rare_data.deopt_id));
            if !self.rare_data.inline_stacks.empty() {
                OS::print(c" - inline stacks:\n".p(), rt::va!());
                let it = self.rare_data.inline_stacks.begin_mut();
                while !eq(it, self.rare_data.inline_stacks.end_mut()) {
                    OS::print(c"    inlining_id: [%d]\n".p(), rt::va!(it.first));
                    let range = it.second.p();
                    for e in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                        OS::print(
                            c"     %s --> %d:%d\n".p(),
                            rt::va!(e.code_entry.name(), e.line_and_column.line, e.line_and_column.column),
                        );
                    }
                    it.post_inc(0);
                }
            } else {
                OS::print(c" - inline stacks: (empty)\n".p(), rt::va!());
            }
            if !self.rare_data.deopt_inlined_frames.empty() {
                OS::print(c" - deopt inlined frames:\n".p(), rt::va!());
                let range = self.rare_data.deopt_inlined_frames.p();
                for frame in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    OS::print(c"script_id: %d position: %zu\n".p(), rt::va!(frame.script_id, frame.position));
                }
            } else {
                OS::print(c" - deopt inlined frames: (empty)\n".p(), rt::va!());
            }
        }
        OS::print(c"\n".p(), rt::va!());
    }
}

impl ProfileNode {
    pub unsafe fn destroy(&self) {
        if !self.tree.code_entries().is_null() {
            self.tree.code_entries().dec_ref(self.entry);
        }
        self.deopt_infos.destroy_2();
        self.line_and_column_ticks.destroy_2();
        self.children_list.destroy();
        self.children.destroy_2();
    }

    pub unsafe fn source_type(&self) -> CpuProfileNodeSourceType {
        // Handle metadata and VM state code entry types.
        if self.entry == CodeEntry::program_entry()
            || self.entry == CodeEntry::idle_entry()
            || self.entry == CodeEntry::gc_entry()
            || self.entry == CodeEntry::root_entry()
        {
            return CpuProfileNodeSourceType::Internal;
        }
        if self.entry == CodeEntry::unresolved_entry() {
            return CpuProfileNodeSourceType::Unresolved;
        }
        // Otherwise, resolve based on logger tag.
        match self.entry.code_tag() {
            CodeTag::Eval | CodeTag::Script | CodeTag::Function => CpuProfileNodeSourceType::Script,
            CodeTag::Builtin
            | CodeTag::Handler
            | CodeTag::BytecodeHandler
            | CodeTag::NativeFunction
            | CodeTag::NativeScript => CpuProfileNodeSourceType::Builtin,
            CodeTag::Callback => CpuProfileNodeSourceType::Callback,
            CodeTag::RegExp | CodeTag::Stub | CodeTag::Length => CpuProfileNodeSourceType::Internal,
        }
    }

    pub unsafe fn collect_deopt_info(&self, entry: Ptr<CodeEntry>) {
        {
            rt::object!(CpuProfileDeoptInfo, t = entry.get_deopt_info());
            self.deopt_infos.push_back_move_2(t);
        }
        entry.clear_deopt_info();
    }

    pub unsafe fn find_child(&self, entry: Ptr<CodeEntry>, line_and_column: LineAndColumn) -> Ptr<Self> {
        let map_entry =
            self.children.find_mut_3(Ptr::to(&mut CodeEntryAndPosition { code_entry: entry, line_and_column }));
        if !eq(map_entry, self.children.end_mut()) { map_entry.second } else { Ptr::null() }
    }

    pub unsafe fn find_or_add_child(&self, entry: Ptr<CodeEntry>, line_and_column: LineAndColumn) -> Ptr<Self> {
        let map_entry =
            self.children.find_mut_3(Ptr::to(&mut CodeEntryAndPosition { code_entry: entry, line_and_column }));
        if eq(map_entry, self.children.end_mut()) {
            let node = rt::operator_new(size_of::<Self>()).cast::<Self>();
            node.construct(self.tree, entry, self.p(), line_and_column);
            *self.children.index(Ptr::to(&mut CodeEntryAndPosition { code_entry: entry, line_and_column })).m() = node;
            self.children_list.push_back_copy(node);
            node
        } else {
            map_entry.second
        }
    }

    pub unsafe fn increment_line_and_column_ticks(&self, line_and_column: LineAndColumn) {
        if line_and_column.line == CpuProfileNode::NO_LINE_NUMBER_INFO {
            return;
        }
        // Increment a hit counter of a certain source line.
        // Adds a new source line if not found.
        let mut t = rt::room!(pair<i32, i32>);
        let p = self.line_and_column_ticks.index_i32_pair({
            t = pair::with_u1(line_and_column.line, line_and_column.column);
            t.p()
        });
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn get_line_ticks(&self, entries: Ptr<LineTick>, length: u32) -> bool {
        if entries.is_null() || length == 0 {
            return false;
        }
        let line_count = self.line_and_column_ticks.size() as u32;
        if line_count == 0 {
            return true;
        }
        if length < line_count {
            return false;
        }
        let mut entry = entries;
        let p = self.line_and_column_ticks.begin();
        while !eq_hash_const_iterator(p, self.line_and_column_ticks.end()) {
            entry.m().line = p.first.first;
            entry.m().column = p.first.second;
            entry.m().hit_count = p.second as u32;
            p.post_inc(0);
            entry = entry.add(1);
        }
        true
    }

    pub unsafe fn print(&self, indent: i32) {
        let line_and_column = self.line_and_column();
        OS::print(
            c"%5u %*s %s:%d:%d %d %d #%d".p(),
            rt::va!(
                self.self_ticks,
                indent,
                Ptr::new(rt::EMPTY.as_ptr()),
                self.entry.name(),
                line_and_column.line,
                line_and_column.column,
                self.source_type() as i32,
                self.entry.script_id(),
                self.id()
            ),
        );
        if *self.entry.resource_name().add(0) != 0 {
            OS::print(
                c" %s:%d:%d".p(),
                rt::va!(
                    self.entry.resource_name(),
                    self.entry.line_and_column().line,
                    self.entry.line_and_column().column
                ),
            );
        }
        OS::print(c"\n".p(), rt::va!());
        for info in rt::each(self.deopt_infos.begin().__i, self.deopt_infos.end().__i) {
            OS::print(
                c"%*s;;; deopted at script_id: %d position: %zu with reason '%s'.\n".p(),
                rt::va!(
                    indent.wrapping_add(10),
                    Ptr::new(rt::EMPTY.as_ptr()),
                    info.stack.index(0).script_id,
                    info.stack.index(0).position,
                    info.deopt_reason
                ),
            );
            let mut index: usize = 1;
            while index < info.stack.size() {
                OS::print(
                    c"%*s;;;     Inline point: script_id %d position: %zu.\n".p(),
                    rt::va!(
                        indent.wrapping_add(10),
                        Ptr::new(rt::EMPTY.as_ptr()),
                        info.stack.index(index).script_id,
                        info.stack.index(index).position
                    ),
                );
                index += 1;
            }
        }
        let bailout_reason = self.entry.bailout_reason();
        if bailout_reason != get_bailout_reason(BailoutReason::NoReason) && bailout_reason != *EMPTY_BAILOUT_REASON.p()
        {
            OS::print(
                c"%*s bailed out due to '%s'\n".p(),
                rt::va!(indent.wrapping_add(10), Ptr::new(rt::EMPTY.as_ptr()), bailout_reason),
            );
        }
        let begin = self.children.begin();
        let end = self.children.end();
        while !eq_hash_const_iterator(begin, end) {
            let child = *begin.deref();
            child.second.print(indent.wrapping_add(2));
            begin.inc();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeleteNodesCallback {
    pub _empty: u8,
}

impl DeleteNodesCallback {
    #[inline]
    pub unsafe fn before_traversing_child(&self, p1: Ptr<ProfileNode>, p2: Ptr<ProfileNode>) {}

    #[inline]
    pub unsafe fn after_all_children_traversed(&self, node: Ptr<ProfileNode>) {
        if !node.is_null() {
            node.destroy();
            rt::operator_delete(node.cast::<rt::c_void>());
        }
    }
}

impl ProfileTree {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, storage: Ptr<CodeEntryStorage>) {
        self.m().pending_nodes = vector::<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>::new();
        self.m().next_node_id = 1;
        self.m().isolate = isolate;
        self.m().code_entries = storage;
        let p = rt::operator_new(size_of::<ProfileNode>()).cast::<ProfileNode>();
        p.construct(
            self.p(),
            CodeEntry::root_entry(),
            Ptr::null(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        );
        self.m().root = p;
    }

    pub unsafe fn destroy(&self) {
        {
            rt::local!(DeleteNodesCallback, mut cb = self.traverse_depth_first());
        }
        self.pending_nodes.destroy();
    }

    pub unsafe fn add_path_from_end(
        &self,
        path: Ptr<vector<Ptr<CodeEntry>, allocator<Ptr<CodeEntry>>>>,
        pos: LineAndColumn,
        update_stats: bool,
    ) -> Ptr<ProfileNode> {
        let mut node = self.root;
        let mut last_entry: Ptr<CodeEntry> = Ptr::null();
        let range = reversed_vector(path);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            'next: {
                let entry = *begin.deref();
                if entry.is_null() {
                    break 'next;
                }
                last_entry = entry;
                node = node.find_or_add_child(
                    entry,
                    LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    },
                );
            }
            begin.inc();
        }
        if !last_entry.is_null() && last_entry.has_deopt_info() {
            node.collect_deopt_info(last_entry);
        }
        if update_stats {
            node.increment_self_ticks();
            if pos.line != CpuProfileNode::NO_LINE_NUMBER_INFO {
                node.increment_line_and_column_ticks(pos);
            }
        }
        node
    }

    pub unsafe fn add_path_from_end_profile_stack_trace(
        &self,
        path: Ptr<ProfileStackTrace>,
        pos: LineAndColumn,
        update_stats: bool,
        mode: CpuProfilingMode,
    ) -> Ptr<ProfileNode> {
        let mut node = self.root;
        let mut last_entry: Ptr<CodeEntry> = Ptr::null();
        let mut parent_pos =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        let range = reversed_vector(path);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            'next: {
                let parts = begin.deref();
                if parts.code_entry.is_null() {
                    break 'next;
                }
                last_entry = parts.code_entry;
                node = node.find_or_add_child(parts.code_entry, parent_pos);
                parent_pos = if matches!(mode, CpuProfilingMode::CallerLineNumbers) {
                    parts.line_and_column
                } else {
                    LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    }
                };
            }
            begin.inc();
        }
        if !last_entry.is_null() && last_entry.has_deopt_info() {
            node.collect_deopt_info(last_entry);
        }
        if update_stats {
            node.increment_self_ticks();
            if pos.line != CpuProfileNode::NO_LINE_NUMBER_INFO {
                node.increment_line_and_column_ticks(pos);
            }
        }
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Position {
    pub node: Ptr<ProfileNode>,
    pub child_idx: i32,
}

impl Position {
    #[inline]
    pub unsafe fn new(node: Ptr<ProfileNode>) -> Self { Self { node, child_idx: 0 } }

    #[inline(always)]
    pub unsafe fn current_child(&self) -> Ptr<ProfileNode> { *self.node.children().at(self.child_idx as usize) }

    #[inline(always)]
    pub unsafe fn has_current_child(&self) -> bool { self.child_idx < self.node.children().size() as i32 }

    #[inline(always)]
    pub unsafe fn next_child(&self) { self.m().child_idx = self.child_idx.wrapping_add(1); }
}

rt::forward!(Position as NewWithZone<Ptr<ProfileNode>, false, (), (), (), false>: new(node: Ptr<ProfileNode>) -> Self = Self::new);

impl ProfileTree {
    /// Non-recursive implementation of a depth-first post-order tree traversal.
    pub unsafe fn traverse_depth_first(&self, callback: Ptr<DeleteNodesCallback>) {
        rt::scoped!(vector<Position, allocator<Position>>, stack = vector::<Position, allocator<Position>>::new());
        stack.emplace_back_with_arg::<Ptr<Ptr<ProfileNode>>, _>(self.root);
        while !stack.empty() {
            let current = stack.back_mut();
            if current.has_current_child() {
                callback.before_traversing_child(current.node, current.current_child());
                stack.emplace_back_with_arg::<Ptr<ProfileNode>, _>(current.current_child());
            } else {
                callback.after_all_children_traversed(current.node);
                if stack.size() > 1 {
                    let parent = stack.index_mut(stack.size().wrapping_sub(2));
                    parent.next_child();
                }
                // Remove child from the stack.
                stack.pop_back();
            }
        }
    }
}

impl ContextFilter {
    /// Invoked when a native context has changed address.
    pub unsafe fn on_move_event(&self, from_address: usize, to_address: usize) {
        if self.native_context_address() != from_address {
            return;
        }
        self.set_native_context_address(to_address);
    }
}

#[inline]
pub unsafe fn to_string(source: CpuProfileSource) -> Ptr<i8> {
    match source {
        CpuProfileSource::Unspecified => c"Unspecified".p(),
        CpuProfileSource::Inspector => c"Inspector".p(),
        CpuProfileSource::SelfProfiling => c"SelfProfiling".p(),
        CpuProfileSource::Internal => c"Internal".p(),
    }
}

pub static LAST_ID: rt::Global<atomic<u32, __atomic_base<u32>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn construct(
        &self,
        profiler: Ptr<CpuProfiler>,
        id: u32,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) {
        let _delegate = rt::guard(delegate.p());
        self.m().title = title;
        self.options.construct_move(options);
        self.m().delegate = unique_ptr::new_move(delegate.p());
        self.m().context_filter = ContextFilter::new(NULL_ADDRESS);
        self.m().start_time = TimeTicks::now();
        self.m().end_time = TimeTicks::new();
        self.m().samples = deque::<CpuProfileSampleInfo>::new();
        self.top_down.construct(profiler.isolate(), profiler.code_entries());
        self.m().profiler = profiler;
        self.m().streaming_next_sample = 0;
        self.m().id = id;
        self.m().next_sample_delta = TimeDelta::new();
        // The startTime timestamp is not converted to Perfetto's clock domain and
        // will get out of sync with other timestamps Perfetto knows about, including
        // the automatic trace event "ts" timestamp. startTime is included for
        // backward compatibility with the tracing protocol but the value of "ts"
        // should be used instead (it is recorded nearly immediately after).
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_double(c"startTime".p(), self.start_time.since_origin().in_microseconds() as f64);
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC625.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.cpu_profiler".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC625.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"Profile".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
        if self.delegate.to_bool() {
            self.delegate.set_id(self.id);
        }
        if self.options.has_filter_context() {
            let raw_filter_context = self.options.raw_filter_context().raw() as usize;
            self.context_filter.set_native_context_address(raw_filter_context);
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC625: rt::Global<isize> = rt::Global::new(0);

impl CpuProfile {
    pub unsafe fn check_subsample(&self, source_sampling_interval: TimeDelta) -> bool {
        // DCHECK_GE(source_sampling_interval, base::TimeDelta());
        // If the sampling source's sampling interval is 0, record as many samples
        // are possible irrespective of the profile's sampling interval. Manually
        // taken samples (via collect_sample) fall into this case as well.
        if source_sampling_interval.is_zero() {
            return true;
        }
        self.next_sample_delta.sub_assign(source_sampling_interval);
        if le_2(self.next_sample_delta.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
            self.m().next_sample_delta = TimeDelta::from_microseconds(self.options.sampling_interval_us() as isize);
            return true;
        }
        false
    }

    /// Add pc -> ... -> main() call path to the profile.
    pub unsafe fn add_path(
        &self,
        timestamp: TimeTicks,
        path: Ptr<ProfileStackTrace>,
        src_pos: LineAndColumn,
        update_stats: bool,
        sampling_interval: TimeDelta,
        state_tag: StateTag,
        embedder_state_tag: EmbedderStateTag,
        trace_id: optional_2<usize>,
        sample_context: Ptr<rt::c_void>,
    ) {
        if !self.check_subsample(sampling_interval) {
            return;
        }
        let top_frame_node =
            self.top_down.add_path_from_end_profile_stack_trace(path, src_pos, update_stats, self.options.mode());
        let is_buffer_full = self.options.max_samples() != CpuProfilingOptions::NO_SAMPLE_LIMIT
            && self.samples.size() >= self.options.max_samples() as usize;
        let should_record_sample = !timestamp.is_null()
            && ge(timestamp.cmp(self.start_time.base), CmpUnspecifiedParam { _empty: 0 })
            && !is_buffer_full;
        if should_record_sample {
            self.samples.push_back::<9>(Ptr::to(&mut CpuProfileSampleInfo {
                node: top_frame_node,
                timestamp,
                line_and_column: src_pos,
                state_tag,
                embedder_state_tag,
                trace_id,
                sample_context,
            }));
        } else if is_buffer_full && !eq_unique_ptr(self.delegate, Ptr::null()) {
            rt::scoped!(
                shared_ptr<TaskRunner>,
                task_runner = V8::get_current_platform().get_foreground_task_runner(self.profiler.isolate().cast())
            );
            task_runner.post_task(
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_2::<CpuProfileMaxSamplesCallbackTask, _, _>(
                        self.delegate.p(),
                    ))
                    .0,
                )),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_294_VALUE.p() }),
            );
            // std::move ensures that the delegate will be null on the next sample,
            // so we don't post a task multiple times.
        }
        let samples_flush_count: i32 = 100;
        let nodes_flush_count: i32 = 10;
        if self.samples.size().wrapping_sub(self.streaming_next_sample) >= samples_flush_count as usize
            || self.top_down.pending_nodes_count() >= nodes_flush_count as usize
        {
            self.stream_pending_trace_events();
        }
    }
}

pub unsafe fn build_node_value(node: Ptr<ProfileNode>, value: Ptr<TracedValue>) {
    let entry = node.entry();
    value.begin_dictionary_with_name(c"callFrame".p());
    value.set_string_str(c"functionName".p(), entry.name());
    if *entry.resource_name() != 0 {
        value.set_string_str(c"url".p(), entry.resource_name());
    }
    value.set_integer(c"scriptId".p(), entry.script_id());
    if entry.line_and_column().line != 0 {
        value.set_integer(c"lineNumber".p(), entry.line_and_column().line.wrapping_sub(1));
    }
    if entry.line_and_column().line != 0 {
        value.set_integer(c"columnNumber".p(), entry.line_and_column().column.wrapping_sub(1));
    }
    value.set_string_str(c"codeType".p(), entry.code_type_string());
    value.end_dictionary();
    value.set_integer(c"id".p(), node.id() as i32);
    if !node.parent().is_null() {
        value.set_integer(c"parent".p(), node.parent().id() as i32);
    }
    let deopt_reason = entry.bailout_reason();
    if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason.raw(), c"no reason".as_ptr()) != 0 {
        value.set_string_str(c"deoptReason".p(), deopt_reason);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn stream_pending_trace_events(&self) {
        rt::object!(vector<Ptr<ProfileNode>, allocator<Ptr<ProfileNode>>>, mut pending_nodes = self.top_down.take_pending_nodes());
        if pending_nodes.empty() && self.samples.empty() {
            return;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        if !pending_nodes.empty() || self.streaming_next_sample != self.samples.size() {
            value.begin_dictionary_with_name(c"cpuProfile".p());
            if !pending_nodes.empty() {
                value.begin_array_with_name(c"nodes".p());
                for node in rt::values(pending_nodes.begin_mut().__i, pending_nodes.end_mut().__i) {
                    value.begin_dictionary();
                    build_node_value(node, value.get());
                    value.end_dictionary();
                }
                value.end_array();
            }
            if self.streaming_next_sample != self.samples.size() {
                value.begin_array_with_name(c"samples".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).node.id() as i32);
                    i += 1;
                }
                value.end_array();
                value.begin_dictionary_with_name(c"trace_ids".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    'next: {
                        if !self.samples.index_mut::<9>(i).trace_id.has_value() {
                            break 'next;
                        }
                        rt::temp!(t, string);
                        value.set_unsigned_integer(
                            ({
                                to_string_usize(t.p().raw(), *self.samples.index_mut::<9>(i).trace_id.value());
                                t.live()
                            })
                            .c_str(),
                            self.samples.index_mut::<9>(i).node.id() as usize,
                        );
                    }
                    i += 1;
                }
                value.end_dictionary();
            }
            value.end_dictionary();
        }
        if self.streaming_next_sample != self.samples.size() {
            // timeDeltas are computed within CLOCK_MONOTONIC. However, trace event
            // "ts" timestamps are converted to CLOCK_BOOTTIME by Perfetto. To get
            // absolute timestamps in CLOCK_BOOTTIME from timeDeltas, add them to
            // the "ts" timestamp from the initial "Profile" trace event sent by
            // CpuProfile::CpuProfile().
            //
            // Note that if the system is suspended and resumed while samples is
            // captured, timeDeltas derived after resume will not be convertible to
            // correct CLOCK_BOOTTIME time values (for instance, producing
            // CLOCK_BOOTTIME time values in the middle of the suspended period).
            value.begin_array_with_name(c"timeDeltas".p());
            let mut last_timestamp: TimeTicks = if self.streaming_next_sample != 0 {
                self.samples.index_mut::<9>(self.streaming_next_sample.wrapping_sub(1)).timestamp
            } else {
                self.start_time()
            };
            let mut i = self.streaming_next_sample;
            while i < self.samples.size() {
                value.append_integer(
                    self.samples.index_mut::<9>(i).timestamp.sub(last_timestamp).in_microseconds() as i32
                );
                last_timestamp = self.samples.index_mut::<9>(i).timestamp;
                i += 1;
            }
            value.end_array();
            let has_non_zero_lines = any_of(
                self.samples.begin_mut::<9>().add::<9>(self.streaming_next_sample as isize),
                self.samples.end_mut::<9>(),
                |sample: Ptr<CpuProfileSampleInfo>| sample.line_and_column.line != 0,
            );
            if has_non_zero_lines {
                value.begin_array_with_name(c"lines".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).line_and_column.line);
                    i += 1;
                }
                value.end_array();
                value.begin_array_with_name(c"columns".p());
                let mut i = self.streaming_next_sample;
                while i < self.samples.size() {
                    value.append_integer(self.samples.index_mut::<9>(i).line_and_column.column);
                    i += 1;
                }
                value.end_array();
            }
            self.m().streaming_next_sample = self.samples.size();
        }
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC802.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.cpu_profiler".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC802.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC802: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn finish_profile(&self) {
        self.m().end_time = TimeTicks::now();
        // Stop tracking context movements after profiling stops.
        self.context_filter.set_native_context_address(NULL_ADDRESS);
        self.stream_pending_trace_events();
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"source".p(), to_string(self.options.profile_source()));
        // The endTime timestamp is not converted to Perfetto's clock domain and will
        // get out of sync with other timestamps Perfetto knows about, including the
        // automatic trace event "ts" timestamp. endTime is included for backward
        // compatibility with the tracing protocol: its presence in "data" is used by
        // devtools to identify the last ProfileChunk but the value of "ts" should be
        // used instead (it is recorded nearly immediately after).
        value.set_double(c"endTime".p(), self.end_time.since_origin().in_microseconds() as f64);
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC820.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.cpu_profiler".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC820.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32(self.id, trace_event_flags.p());
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".p(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".p(),
                value.p(),
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC820: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn flatten_nodes_tree(
    node: Ptr<CpuProfileNode>,
    nodes: Ptr<vector<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>>,
) {
    nodes.emplace_back_with_arg::<Ptr<Ptr<CpuProfileNode>>, _>(node);
    let children_count = node.get_children_count();
    for i in 0..children_count {
        flatten_nodes_tree(node.get_child(i), nodes);
    }
}

impl CpuProfileJSONSerializer {
    pub unsafe fn serialize(&self, stream: Ptr<OutputStream>) {
        rt::dcheck!(self.writer.is_null());
        self.m().writer = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()).cast::<OutputStreamWriter>(),
            OutputStreamWriter::new(stream),
        );
        self.serialize_impl();
        if !self.writer.is_null() {
            self.writer.destroy();
            rt::operator_delete(self.writer.cast::<rt::c_void>());
        }
        self.m().writer = Ptr::null();
    }

    pub unsafe fn serialize_position_ticks(&self, node: Ptr<CpuProfileNode>, line_count: i32) {
        rt::scoped!(vector<LineTick, allocator<LineTick>>, entries = vector::<LineTick, allocator<LineTick>>::with_n(line_count as usize));
        if node.get_line_ticks(entries.index_mut(0), line_count as u32) {
            for i in 0..line_count {
                self.writer.add_character(b'{' as i8);
                self.writer.add_string(c"\"line\":".p());
                self.writer.add_number(entries.index_mut(i as usize).line);
                self.writer.add_string(c",\"ticks\":".p());
                self.writer.add_number(entries.index_mut(i as usize).hit_count);
                self.writer.add_character(b'}' as i8);
                if i != line_count - 1 {
                    self.writer.add_character(b',' as i8);
                }
            }
        }
    }

    pub unsafe fn serialize_call_frame(&self, node: Ptr<CpuProfileNode>) {
        self.writer.add_string(c"\"functionName\":".p());
        self.writer.add_json_escaped_string(node.get_function_name_str().cast());
        self.writer.add_string(c",\"lineNumber\":".p());
        self.writer.add_number(node.get_line_number().wrapping_sub(1));
        self.writer.add_string(c",\"columnNumber\":".p());
        self.writer.add_number(node.get_column_number().wrapping_sub(1));
        self.writer.add_string(c",\"scriptId\":".p());
        self.writer.add_number(node.get_script_id());
        self.writer.add_string(c",\"url\":".p());
        self.writer.add_json_escaped_string(node.get_script_resource_name_str().cast());
    }

    pub unsafe fn serialize_children(&self, node: Ptr<CpuProfileNode>, children_count: i32) {
        for i in 0..children_count {
            self.writer.add_number(node.get_child(i).get_node_id());
            if i != children_count - 1 {
                self.writer.add_character(b',' as i8);
            }
        }
    }

    pub unsafe fn serialize_node(&self, node: Ptr<CpuProfileNode>) {
        self.writer.add_character(b'{' as i8);
        self.writer.add_string(c"\"id\":".p());
        self.writer.add_number(node.get_node_id());
        self.writer.add_string(c",\"hitCount\":".p());
        self.writer.add_number(node.get_hit_count());
        self.writer.add_string(c",\"callFrame\":{".p());
        self.serialize_call_frame(node);
        self.writer.add_character(b'}' as i8);
        let children_count = node.get_children_count();
        if children_count != 0 {
            self.writer.add_string(c",\"children\":[".p());
            self.serialize_children(node, children_count);
            self.writer.add_character(b']' as i8);
        }
        let deopt_reason = node.get_bailout_reason();
        if !deopt_reason.is_null()
            && *deopt_reason.add(0) != 0
            && strcmp(deopt_reason.raw(), c"no reason".as_ptr()) != 0
        {
            self.writer.add_string(c",\"deoptReason\":".p());
            self.writer.add_json_escaped_string(deopt_reason.cast());
        }
        let line_count = node.get_hit_line_count();
        if line_count != 0 {
            self.writer.add_string(c",\"positionTicks\":[".p());
            self.serialize_position_ticks(node, line_count as i32);
            self.writer.add_character(b']' as i8);
        }
        self.writer.add_character(b'}' as i8);
    }

    pub unsafe fn serialize_nodes(&self) {
        rt::scoped!(
            vector<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>,
            nodes = vector::<Ptr<CpuProfileNode>, allocator<Ptr<CpuProfileNode>>>::new()
        );
        flatten_nodes_tree(self.profile.top_down().root().cast(), nodes.p());
        let mut i: usize = 0;
        while i < nodes.size() {
            self.serialize_node(*nodes.at_mut(i));
            if self.writer.aborted() {
                return;
            }
            if i != nodes.size().wrapping_sub(1) {
                self.writer.add_character(b',' as i8);
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_time_deltas(&self) {
        let count = self.profile.samples_count();
        let mut last_time = self.profile.start_time().since_origin().in_microseconds() as usize;
        for i in 0..count {
            let ts = self.profile.sample(i).timestamp.since_origin().in_microseconds() as usize;
            self.writer.add_number(ts.wrapping_sub(last_time) as i32);
            if i != count - 1 {
                self.writer.add_string(c",".p());
            }
            last_time = ts;
        }
    }

    pub unsafe fn serialize_samples(&self) {
        let count = self.profile.samples_count();
        for i in 0..count {
            self.writer.add_number(self.profile.sample(i).node.id());
            if i != count - 1 {
                self.writer.add_string(c",".p());
            }
        }
    }

    pub unsafe fn serialize_impl(&self) {
        self.writer.add_character(b'{' as i8);
        self.writer.add_string(c"\"nodes\":[".p());
        self.serialize_nodes();
        self.writer.add_string(c"]".p());
        self.writer.add_string(c",\"startTime\":".p());
        self.writer.add_number(self.profile.start_time().since_origin().in_microseconds() as u32);
        self.writer.add_string(c",\"endTime\":".p());
        self.writer.add_number(self.profile.end_time().since_origin().in_microseconds() as u32);
        self.writer.add_string(c",\"samples\":[".p());
        self.serialize_samples();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_character(b']' as i8);
        self.writer.add_string(c",\"timeDeltas\":[".p());
        self.serialize_time_deltas();
        if self.writer.aborted() {
            return;
        }
        self.writer.add_string(c"]".p());
        self.writer.add_character(b'}' as i8);
        self.writer.finalize();
    }
}

impl CpuProfile {
    pub unsafe fn print(&self) {
        OS::print(c"[Top down]:\n".p(), rt::va!());
        self.top_down.print();
        ProfilerStats::instance().print();
        ProfilerStats::instance().clear();
    }
}

impl CodeEntryStorage {
    pub unsafe fn add_ref(&self, entry: Ptr<CodeEntry>) {
        if entry.is_ref_counted() {
            entry.add_ref();
        }
    }

    pub unsafe fn dec_ref(&self, entry: Ptr<CodeEntry>) {
        if entry.is_ref_counted() && entry.dec_ref() == 0 {
            if entry.rare_data.to_bool() {
                let range = entry.rare_data.inline_entries.p();
                let begin = range.begin_mut();
                let end = range.end_mut();
                while ne_hash_const_iterator(begin, end) {
                    let inline_entry = *begin.deref();
                    self.dec_ref(inline_entry);
                    begin.inc();
                }
            }
            entry.release_strings(self.function_and_resource_names.p());
            if !entry.is_null() {
                entry.destroy();
                rt::operator_delete(entry.cast::<rt::c_void>());
            }
        }
    }
}

impl InstructionStreamMap {
    pub unsafe fn construct(&self, storage: Ptr<CodeEntryStorage>) {
        self.code_map.construct();
        self.m().code_entries = storage;
    }

    pub unsafe fn destroy(&self) {
        self.clear();
        self.code_map.destroy_2();
    }

    pub unsafe fn clear(&self) {
        let begin = self.code_map.begin_mut();
        let end = self.code_map.end_mut();
        while ne(begin, end) {
            let slot = begin.deref();
            let entry = slot.second.entry;
            if !entry.is_null() {
                self.code_entries.dec_ref(entry);
            } else {
                // We expect all entries in the code mapping to contain a CodeEntry.
                unreachable!();
            }
            begin.inc();
        }
        self.code_map.clear();
    }

    /// Adds the given CodeEntry to the InstructionStreamMap. The
    /// InstructionStreamMap takes ownership of the CodeEntry.
    pub unsafe fn add_code(&self, addr: usize, entry: Ptr<CodeEntry>, size: u32) {
        self.code_map.emplace::<CodeEntryMapInfo, _, _>(addr, CodeEntryMapInfo { entry, size });
        entry.set_instruction_start(addr);
    }

    /// Attempts to remove the given CodeEntry from the InstructionStreamMap.
    /// Returns true iff the entry was found and removed.
    pub unsafe fn remove_code(&self, entry: Ptr<CodeEntry>) -> bool {
        let range = self.code_map.equal_range(Ptr::to(&mut entry.instruction_start()));
        let i = range.first;
        while ne(i, range.second) {
            if i.arrow().second.entry == entry {
                self.code_entries.dec_ref(entry);
                self.code_map.erase(i);
                return true;
            }
            i.inc();
        }
        false
    }

    pub unsafe fn clear_codes_in_range(&self, start: usize, end: usize) {
        let left = self.code_map.upper_bound(start.p());
        if ne(left, self.code_map.begin_mut()) {
            left.dec();
            if left.arrow().first.wrapping_add(left.arrow().second.size as usize) <= start {
                left.inc();
            }
        }
        let right = left;
        while ne(right, self.code_map.end_mut()) && right.arrow().first < end {
            self.code_entries.dec_ref(right.arrow().second.entry);
            right.inc();
        }
        self.code_map.erase_usize(
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(left),
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(right),
        );
    }

    pub unsafe fn find_entry(&self, addr: usize, out_instruction_start: Ptr<usize>) -> Ptr<CodeEntry> {
        // Note that an address may correspond to multiple CodeEntry objects. An
        // arbitrary selection is made (as per multimap spec) in the event of a
        // collision.
        let it = self.code_map.upper_bound(addr.p());
        if map::eq(it, self.code_map.begin_mut()) {
            return Ptr::null();
        }
        it.dec();
        let start_address = it.arrow().first;
        let end_address = start_address.wrapping_add(it.arrow().second.size as usize);
        let ret_: Ptr<CodeEntry> = if addr < end_address { it.arrow().second.entry } else { Ptr::null() };
        rt::dcheck!(ret_.is_null() || (addr >= start_address && addr < end_address));
        if !ret_.is_null() && !out_instruction_start.is_null() {
            *out_instruction_start.m() = start_address;
        }
        ret_
    }

    pub unsafe fn move_code(&self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let range = self.code_map.equal_range(from.p());
        // Instead of iterating until |range.second|, iterate the number of elements.
        // This is because the |range.second| may no longer be the element past the
        // end of the equal elements range after insertions.
        let mut distance = distance_2(range.first, range.second) as usize;
        let it = range.first;
        while {
            let v = distance;
            distance = v.wrapping_sub(1);
            v
        } != 0
        {
            let info = it.arrow().second.p();
            rt::dcheck!(!info.entry.is_null());
            rt::dcheck!(info.entry.instruction_start() == from);
            info.entry.set_instruction_start(to);
            rt::dcheck!(from.wrapping_add(info.size as usize) <= to || to.wrapping_add(info.size as usize) <= from);
            self.code_map.emplace::<Ptr<CodeEntryMapInfo>, _, _>(to, *info);
            it.post_inc(0);
        }
        self.code_map.erase_usize(
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(range.first),
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(it),
        );
    }

    pub unsafe fn print(&self) {
        let begin = self.code_map.begin_mut();
        let end = self.code_map.end_mut();
        while ne(begin, end) {
            let pair = begin.deref();
            OS::print(
                c"%p %5d %s\n".p(),
                rt::va!(Ptr::new(pair.first as *mut rt::c_void), pair.second.size, pair.second.entry.name()),
            );
            begin.inc();
        }
    }

    pub unsafe fn get_estimated_memory_usage(&self) -> usize {
        let mut map_size: usize = 0;
        let begin = self.code_map.begin();
        let end = self.code_map.end();
        while ne_tree_const_iterator(begin, end) {
            let pair = begin.deref();
            map_size = map_size.wrapping_add(
                (size_of::<usize>() + size_of::<CodeEntryMapInfo>()).wrapping_add(pair.second.entry.estimated_size()),
            );
            begin.inc();
        }
        size_of::<Self>().wrapping_add(map_size)
    }
}

impl CpuProfilesCollection {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.resource_names.construct(V8_FLAGS.heap_snapshot_string_limit.value());
        self.m().finished_profiles = VectorCpuProfile::new();
        self.m().profiler = Ptr::null();
        self.m().current_profiles = VectorCpuProfile::new();
        self.m().current_profiles_mutex = rt::zeroed!(RecursiveMutex);
        self.current_profiles_mutex.construct();
        self.m().isolate = isolate;
    }

    /// This Method is only visible for testing
    pub unsafe fn start_profiling_for_testing(&self, id: u32) -> CpuProfilingResult {
        rt::object!(
            t = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                0,
                MaybeLocal::new(),
                CpuProfileSource::Unspecified
            )
        );
        self.start_profiling_u32(id, Ptr::null(), t, unique_ptr::from_ptrrtcvoid(Ptr::null()))
    }

    pub unsafe fn start_profiling(
        &self,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let a = LAST_ID.p().inc();
        rt::object!(t = CpuProfilingOptions::construct_move(options));
        self.start_profiling_u32(a, title, t, unique_ptr::new_move(delegate.p()))
    }

    pub unsafe fn start_profiling_u32(
        &self,
        id: u32,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        if self.current_profiles.size() as i32 >= Self::MAX_SIMULTANEOUS_PROFILES {
            return CpuProfilingResult { id: 0, status: CpuProfilingStatus::ErrorTooManyProfilers };
        }
        for profile in rt::each(self.current_profiles.begin_mut().__i, self.current_profiles.end_mut().__i) {
            if (!profile.title().is_null() && !title.is_null() && strcmp(profile.title().raw(), title.raw()) == 0)
                || profile.id() == id
            {
                // Ignore attempts to start profile with the same title or id
                // ... though return AlreadyStarted to force it collect a sample.
                return CpuProfilingResult { id: profile.id(), status: CpuProfilingStatus::AlreadyStarted };
            }
        }
        let mut profile: Ptr<CpuProfile> = {
            let p = rt::operator_new(size_of::<CpuProfile>()).cast::<CpuProfile>();
            let profiler = self.profiler;
            rt::object!(t = CpuProfilingOptions::construct_move(options));
            p.construct(profiler, id, title, t, unique_ptr::new_move(delegate.p()));
            p
        };
        self.current_profiles.emplace_back_with_arg_3::<Ptr<Ptr<CpuProfile>>, _>(profile.p());
        CpuProfilingResult { id: profile.id(), status: CpuProfilingStatus::Started }
    }

    pub unsafe fn stop_profiling(&self, id: u32) -> Ptr<CpuProfile> {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        let mut profile: Ptr<CpuProfile> = Ptr::null();
        let it = find_if::<_, unique_ptr<CpuProfile, default_delete<CpuProfile>>, _>(
            self.current_profiles.rbegin_mut(),
            self.current_profiles.rend_mut(),
            move |p: unique_ptr<CpuProfile, default_delete<CpuProfile>>| id == p.id(),
        );
        if ne_ptr___wrap_iter(it, self.current_profiles.rend_mut()) {
            it.deref().finish_profile();
            profile = it.arrow().get();
            self.finished_profiles.push_back(it.deref());
            // Convert reverse iterator to matching forward iterator.
            self.current_profiles.erase(__wrap_iter::from_ptr(*Ptr::to(&mut it.base()).dec()));
        }
        profile
    }

    pub unsafe fn lookup(&self, title: Ptr<i8>) -> Ptr<CpuProfile> {
        if title.is_null() {
            return Ptr::null();
        }
        // http://crbug/51594, edge case console.profile may provide an empty title
        // and must not crash
        let empty_title = *title.add(0) == 0;
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        let it = find_if_cpu_profile(
            self.current_profiles.rbegin_mut(),
            self.current_profiles.rend_mut(),
            move |p: Ptr<unique_ptr<CpuProfile, default_delete<CpuProfile>>>| {
                empty_title || (!p.title().is_null() && strcmp(p.title().raw(), title.raw()) == 0)
            },
        );
        if ne_ptr___wrap_iter(it, self.current_profiles.rend_mut()) {
            return it.arrow().get();
        }
        Ptr::null()
    }

    pub unsafe fn is_last_profile_left(&self, id: u32) -> bool {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        if self.current_profiles.size() != 1 {
            return false;
        }
        id == self.current_profiles.index_mut(0).id()
    }

    pub unsafe fn remove_profile(&self, profile: Ptr<CpuProfile>) {
        // Called from VM thread for a completed profile.
        rt::dcheck!(ThreadId::current().eq(self.isolate.thread_id()));
        let pos = find_if::<_, unique_ptr<CpuProfile, default_delete<CpuProfile>>, _>(
            self.finished_profiles.begin_mut(),
            self.finished_profiles.end_mut(),
            move |finished_profile: unique_ptr<CpuProfile, default_delete<CpuProfile>>| {
                finished_profile.get() == profile
            },
        );
        // DCHECK(pos != finished_profiles.end());
        self.finished_profiles.erase(__wrap_iter::from_ptr(pos));
    }
}

pub unsafe fn greatest_common_divisor(a: isize, b: isize) -> isize {
    if b != 0 { greatest_common_divisor(b, rt::rem(a, b)) } else { a }
}

impl CpuProfilesCollection {
    /// Finds a common sampling interval dividing each CpuProfile's interval,
    /// rounded up to the nearest multiple of the CpuProfiler's sampling interval.
    /// Returns 0 if no profiles are attached.
    pub unsafe fn get_common_sampling_interval(&self) -> TimeDelta {
        rt::dcheck!(!self.profiler.is_null());
        let base_sampling_interval_us = self.profiler.sampling_interval().in_microseconds();
        if base_sampling_interval_us == 0 {
            return TimeDelta::new();
        }
        let mut interval_us: isize = 0;
        {
            let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
            for profile in rt::each(self.current_profiles.begin_mut().__i, self.current_profiles.end_mut().__i) {
                // Snap the profile's requested sampling interval to the next multiple of
                // the base sampling interval.
                let profile_interval_us: isize = rt::div(
                    profile.sampling_interval_us().wrapping_add(base_sampling_interval_us).wrapping_sub(1),
                    base_sampling_interval_us,
                )
                .max(1)
                .wrapping_mul(base_sampling_interval_us);
                interval_us = greatest_common_divisor(interval_us, profile_interval_us);
            }
        }
        TimeDelta::from_microseconds(interval_us)
    }

    /// Called from profile generator thread.
    pub unsafe fn add_path_to_current_profiles(
        &self,
        timestamp: TimeTicks,
        path: Ptr<ProfileStackTrace>,
        src_pos: LineAndColumn,
        update_stats: bool,
        sampling_interval: TimeDelta,
        mut state: StateTag,
        embedder_state_tag: EmbedderStateTag,
        native_context_address: usize,
        embedder_native_context_address: usize,
        trace_id: optional_2<usize>,
        sample_context: Ptr<rt::c_void>,
    ) {
        // As starting / stopping profiles is rare relatively to this
        // method, we don't bother minimizing the duration of lock holding,
        // e.g. copying contents of the list to a local vector.
        let empty_path = ProfileStackTrace::new();
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        for profile in rt::each(self.current_profiles.begin_mut().__i, self.current_profiles.end_mut().__i) {
            let context_filter = profile.context_filter();
            // If the context filter check failed, omit the contents of the stack.
            let accepts_context = context_filter.accept(native_context_address);
            let accepts_embedder_context = context_filter.accept(embedder_native_context_address);
            // if FilterContext is set, do not propagate StateTag if not accepted.
            // GC (and LOGGING when during GC) is the exception, because native context
            // address can be empty but we still want to know that this is GC.
            if !accepts_context && !matches!(state, StateTag::GC | StateTag::LOGGING) {
                state = StateTag::IDLE;
            }
            profile.add_path(
                timestamp,
                if accepts_context { path } else { empty_path.p() },
                src_pos,
                update_stats,
                sampling_interval,
                state,
                if accepts_embedder_context { embedder_state_tag } else { embedder_state_tag::EMPTY },
                trace_id,
                sample_context,
            );
        }
    }

    /// Called from profile generator thread.
    pub unsafe fn update_native_context_address_for_current_profiles(&self, from: usize, to: usize) {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(self.current_profiles_mutex.p()));
        for profile in rt::each(self.current_profiles.begin_mut().__i, self.current_profiles.end_mut().__i) {
            profile.context_filter().on_move_event(from, to);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/profile_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
