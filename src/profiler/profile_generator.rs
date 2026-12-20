// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profile-generator-inl.h, src/profiler/profile-generator.cc, src/profiler/profile-generator.h

use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::{v8_isolate, v8_maybe};
use crate::include::v8_context::Context;
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, NULL_ADDRESS};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNodeSourceType, CpuProfileSource,
    CpuProfilingMode, CpuProfilingOptions, CpuProfilingResult, CpuProfilingStatus, DiscardedSamplesDelegate, LineTick,
    OutputStream,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::StateTag;
use crate::lib::map;
use crate::lib::algorithm::lower_bound;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELEASE, atomic, atomic_thread_fence};
use crate::lib::compare::{CmpUnspecifiedParam, ge, le_2};
use crate::lib::deque::deque;
use crate::lib::hash_table::{
    HashNodeI32I32Pair, HashNodeProfileNode, HashNodeProfileStackTrace, __hash_const_iterator, __hash_iterator,
    __hash_node, ne_hash_const_iterator,
};
use crate::lib::iterator::{__wrap_iter, distance_4, eq_wrap_iter_wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::map::{
    MapConstIteratorCodeEntryMapInfo, MapIteratorCodeEntryMapInfo, MultimapCodeEntryMapInfo, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    Destroy, NewWithNativeModule, allocator, default_delete, eq_unique_ptr, make_unique_with_args_2, shared_ptr,
    unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_80_VALUE, source_location};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCodeEntryMapInfo, __tree_iterator};
use crate::lib::unordered_map::{
    UnorderedMapI32I32Pair, UnorderedMapProfileStackTrace, __hash_map_const_iterator, __hash_map_iterator, eq,
    eq_hash_const_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetCodeEntryEquals;
use crate::lib::utility::pair;
use crate::lib::vector::{ProfileStackTrace, VectorCpuProfile, vector};
use crate::opaque::__value_type;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_28, BIT_FIELD_SHIFT_31, BIT_FIELD_SHIFT_8, BitField};
use crate::src::base::hashing::Hasher;
use crate::src::base::iterator::reversed;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::{RecursiveMutex, RecursiveMutexGuard};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{BailoutReason, get_bailout_reason};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_DEOPTIMIZATION_ID;
use crate::src::copies::lib::algorithm::{
    any_of_sample_info, find_if_cpu_profile, find_if_cpu_profile_reverse_iterator,
    find_if_cpu_profile_reverse_iterator_2,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::CodeTag;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object};
use crate::src::objects::name::Name;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, TraceID, add_trace_event_with_arg1_name_traced_value,
};
use crate::src::tracing::traced_value::TracedValue;
use crate::src::utils::allocation::Malloced;
use crate::third_party::libc__::src::src::string::to_string_usize;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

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
    pub unsafe fn destroy(this: *mut Self) {
        vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::destroy(&raw mut (*this).pc_offsets_to_lines);
    }
}

rt::forward!(SourcePositionTable as Destroy: destroy(this: *mut Self) = Self::destroy);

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
    pub unsafe fn new() -> Self {
        Self { pc_offsets_to_lines: vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::new() }
    }
}

impl rt::Destroy for SourcePositionTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTable) { SourcePositionTable::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry {
    pub bit_field: u32,
    pub ref_count: atomic<usize, AtomicBaseTrue<usize>>,
    pub name: *const i8,
    pub resource_name: *const i8,
    pub line_and_column: LineAndColumn,
    pub script_id: i32,
    pub position: i32,
    pub line_info: unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>,
    pub rare_data: unique_ptr<CodeEntryRareData, default_delete<CodeEntryRareData>>,
    pub instruction_start: usize,
    pub heap_object_location: *mut usize,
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
    pub unsafe fn call(self, lhs: *const CodeEntry, rhs: *const CodeEntry) -> bool {
        CodeEntry::is_same_function_as(lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryHasher {
    pub _empty: u8,
}

impl CodeEntryHasher {
    #[inline]
    pub unsafe fn call(self, e: *mut CodeEntry) -> usize { CodeEntry::get_hash(e) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryRareData {
    pub deopt_reason: *const i8,
    pub bailout_reason: *const i8,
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
    pub unsafe fn destroy(this: *mut Self) {
        // No alive handles should be associated with the CodeEntry at time of
        // destruction.
        unique_ptr::<CodeEntryRareData, default_delete<CodeEntryRareData>>::destroy_2::<()>(&raw mut (*this).rare_data);
        unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::destroy_6::<Malloced>(
            &raw mut (*this).line_info,
        );
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name }

    #[inline]
    pub unsafe fn resource_name(this: *const Self) -> *const i8 { (*this).resource_name }

    #[inline]
    pub unsafe fn line_and_column(this: *const Self) -> LineAndColumn { (*this).line_and_column }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn line_info(this: *const Self) -> *const SourcePositionTable { (*this).line_info.get() }

    #[inline]
    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).script_id }

    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, script_id: i32) { (*this).script_id = script_id; }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position }

    #[inline]
    pub unsafe fn set_position(this: *mut Self, position: i32) { (*this).position = position; }

    #[inline]
    pub unsafe fn set_bailout_reason(this: *mut Self, bailout_reason: *const i8) {
        (*Self::ensure_rare_data(this)).bailout_reason = bailout_reason;
    }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> *const i8 {
        if (*this).rare_data.to_bool() {
            (*(*this).rare_data.arrow()).bailout_reason
        } else {
            *EMPTY_BAILOUT_REASON.p()
        }
    }

    #[inline]
    pub unsafe fn has_deopt_info(this: *const Self) -> bool {
        (*this).rare_data.to_bool() && (*(*this).rare_data.arrow()).deopt_id != NO_DEOPTIMIZATION_ID
    }

    #[inline]
    pub unsafe fn clear_deopt_info(this: *mut Self) {
        if !(*this).rare_data.to_bool() {
            return;
        }
        // TODO(alph): Clear rare_data if that was the only field in use.
        (*(*this).rare_data.arrow()).deopt_reason = *NO_DEOPT_REASON.p();
        (*(*this).rare_data.arrow()).deopt_id = NO_DEOPTIMIZATION_ID;
    }

    #[inline]
    pub unsafe fn code_type_string(this: *const Self) -> *const i8 {
        match <BitField<CodeEntryCodeType, 29, 2>>::decode((*this).bit_field) {
            CodeEntryCodeType::JS => c"JS".as_ptr(),
            CodeEntryCodeType::WASM => c"wasm".as_ptr(),
            CodeEntryCodeType::OTHER => c"other".as_ptr(),
        }
    }

    /// Returns the start address of the instruction segment represented by this
    /// CodeEntry. Used as a key in the containing InstructionStreamMap.
    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize { (*this).instruction_start }

    #[inline]
    pub unsafe fn set_instruction_start(this: *mut Self, address: usize) { (*this).instruction_start = address; }

    #[inline]
    pub unsafe fn heap_object_location_address(this: *mut Self) -> *mut *mut usize {
        &raw mut (*this).heap_object_location
    }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin {
        <BitField<Builtin, 8, 20>>::decode::<{ <BitField<Builtin, 8, 20>>::MASK_BUILTIN }, { BIT_FIELD_SHIFT_8 }>(
            (*this).bit_field,
        )
    }

    #[inline]
    pub unsafe fn is_shared_cross_origin(this: *const Self) -> bool {
        <BitField<bool, 31, 1>>::decode::<{ <BitField<bool, 31, 1>>::MASK_BOOL }>((*this).bit_field)
    }

    /// Returns whether or not the lifetime of this CodeEntry is reference
    /// counted, and managed by an InstructionStreamMap.
    #[inline]
    pub unsafe fn is_ref_counted(this: *const Self) -> bool {
        <BitField<bool, 28, 1>>::decode::<{ <BitField<bool, 28, 1>>::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn code_tag(this: *const Self) -> CodeTag { <BitField<CodeTag, 0, 4>>::decode((*this).bit_field) }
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
            deopt_inlined_frames: vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::destroy(&raw mut (*this).deopt_inlined_frames);
        UnorderedSetCodeEntryEquals::destroy(&raw mut (*this).inline_entries);
        UnorderedMapProfileStackTrace::destroy_2(&raw mut (*this).inline_stacks);
    }
}

impl CodeEntry {
    #[inline]
    pub unsafe fn mark_ref_counted(this: *mut Self) {
        (*this).bit_field = <BitField<bool, 28, 1>>::update::<
            { <BitField<bool, 28, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_28 },
            0,
        >((*this).bit_field, true);
        atomic::<usize, AtomicBaseTrue<usize>>::assign(&raw mut (*this).ref_count, 1);
    }

    #[inline]
    pub unsafe fn add_ref(this: *mut Self) -> usize { AtomicBaseTrue::<usize>::inc(&raw mut (*this).ref_count.base) }

    #[inline]
    pub unsafe fn dec_ref(this: *mut Self) -> usize { AtomicBaseTrue::<usize>::dec(&raw mut (*this).ref_count.base) }
}

impl rt::Destroy for CodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntry) { CodeEntry::destroy(this) }
}

rt::forward!(CodeEntryRareData as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryAndPosition {
    pub code_entry: *mut CodeEntry,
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
    pub unsafe fn set_native_context_address(this: *mut Self, address: usize) {
        (*this).native_context_address = address;
    }

    #[inline]
    pub unsafe fn native_context_address(self) -> usize { self.native_context_address }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub tree: *mut ProfileTree,
    pub entry: *mut CodeEntry,
    pub self_ticks: u32,
    pub children: unordered_map<CodeEntryAndPosition, *mut ProfileNode, ProfileNodeHasher, ProfileNodeEquals>,
    pub line_and_column: LineAndColumn,
    pub children_list: vector<*mut ProfileNode, allocator<*mut ProfileNode>>,
    pub parent: *mut ProfileNode,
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
        CodeEntry::is_same_function_as(lhs.code_entry, rhs.code_entry)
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
        let mut hasher = Hasher::with_seed(CodeEntry::get_hash(pair.code_entry));
        Hasher::add_i32(&raw mut hasher, pair.line_and_column.line);
        Hasher::add_i32(&raw mut hasher, pair.line_and_column.column);
        hasher.hash()
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn increment_self_ticks(this: *mut Self) { (*this).self_ticks = (*this).self_ticks.wrapping_add(1); }

    #[inline]
    pub unsafe fn entry(this: *const Self) -> *mut CodeEntry { (*this).entry }

    #[inline]
    pub unsafe fn self_ticks(this: *const Self) -> u32 { (*this).self_ticks }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const vector<*mut Self, allocator<*mut Self>> {
        &raw const (*this).children_list
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent }

    #[inline]
    pub unsafe fn line_and_column(this: *const Self) -> LineAndColumn {
        if (*this).line_and_column.line != 0 {
            (*this).line_and_column
        } else {
            CodeEntry::line_and_column((*this).entry)
        }
    }

    #[inline]
    pub unsafe fn get_hit_line_count(this: *const Self) -> u32 {
        UnorderedMapI32I32Pair::size(&raw const (*this).line_and_column_ticks) as u32
    }

    #[inline]
    pub unsafe fn deopt_infos(this: *const Self) -> *const vector<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>> {
        &raw const (*this).deopt_infos
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTree {
    pub pending_nodes: vector<*const ProfileNode, allocator<*const ProfileNode>>,
    pub next_node_id: u32,
    pub isolate: *mut Isolate,
    pub code_entries: *mut CodeEntryStorage,
    pub root: *mut ProfileNode,
}

impl ProfileTree {
    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut ProfileNode { (*this).root }

    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        let v = (*this).next_node_id;
        (*this).next_node_id = v.wrapping_add(1);
        v
    }

    #[inline]
    pub unsafe fn print(this: *const Self) { ProfileNode::print((*this).root, 0); }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn enqueue_node(this: *mut Self, node: *const ProfileNode) {
        vector::<*const ProfileNode, allocator<*const ProfileNode>>::push_back_copy(
            &raw mut (*this).pending_nodes,
            node,
        );
    }

    #[inline]
    pub unsafe fn pending_nodes_count(this: *const Self) -> usize {
        vector::<*const ProfileNode, allocator<*const ProfileNode>>::size(&raw const (*this).pending_nodes)
    }

    #[inline]
    pub unsafe fn take_pending_nodes(
        ret: *mut vector<*const ProfileNode, allocator<*const ProfileNode>>,
        this: *mut Self,
    ) {
        *ret = vector::<*const ProfileNode, allocator<*const ProfileNode>>::new_move(&raw mut (*this).pending_nodes);
    }

    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { (*this).code_entries }
}

impl rt::Destroy for ProfileTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileTree) { ProfileTree::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile {
    pub title: *const i8,
    pub options: CpuProfilingOptions,
    pub delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    pub context_filter: ContextFilter,
    pub start_time: TimeTicks,
    pub end_time: TimeTicks,
    pub samples: deque<CpuProfileSampleInfo>,
    pub top_down: ProfileTree,
    pub profiler: *mut CpuProfiler,
    pub streaming_next_sample: usize,
    pub id: u32,
    /// Number of microseconds worth of profiler ticks that should elapse before
    /// the next sample is recorded.
    pub next_sample_delta: TimeDelta,
}

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ProfileTree::destroy(&raw mut (*this).top_down);
        deque::<CpuProfileSampleInfo>::destroy::<9, 9>(&raw mut (*this).samples);
        unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::destroy::<(), (), ()>(
            &raw mut (*this).delegate,
        );
        CpuProfilingOptions::destroy(&raw mut (*this).options);
    }
}

rt::forward!(CpuProfile as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileSampleInfo {
    pub node: *mut ProfileNode,
    pub timestamp: TimeTicks,
    pub line_and_column: LineAndColumn,
    pub state_tag: StateTag,
    pub embedder_state_tag: EmbedderStateTag,
    pub trace_id: optional<usize>,
    pub sample_context: *mut rt::c_void,
}

impl CpuProfile {
    #[inline]
    pub unsafe fn title(this: *const Self) -> *const i8 { (*this).title }

    #[inline]
    pub unsafe fn top_down(this: *const Self) -> *const ProfileTree { &raw const (*this).top_down }

    #[inline]
    pub unsafe fn samples_count(this: *const Self) -> i32 {
        deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) as i32
    }

    #[inline]
    pub unsafe fn sample(this: *const Self, index: i32) -> *const CpuProfileSampleInfo {
        deque::<CpuProfileSampleInfo>::index::<9>(&raw const (*this).samples, index as usize)
    }

    #[inline]
    pub unsafe fn sampling_interval_us(this: *const Self) -> isize {
        CpuProfilingOptions::sampling_interval_us(&raw const (*this).options) as isize
    }

    #[inline]
    pub unsafe fn start_time(this: *const Self) -> TimeTicks { (*this).start_time }

    #[inline]
    pub unsafe fn end_time(this: *const Self) -> TimeTicks { (*this).end_time }

    #[inline]
    pub unsafe fn cpu_profiler(this: *const Self) -> *mut CpuProfiler { (*this).profiler }

    #[inline]
    pub unsafe fn context_filter(this: *mut Self) -> *mut ContextFilter { &raw mut (*this).context_filter }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id }
}

impl rt::Destroy for CpuProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfile) { CpuProfile::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTask {
    pub base: Task,
    pub delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
}

#[cfg(not(feature = "libv8.so"))]
impl CpuProfileMaxSamplesCallbackTask {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const CpuProfileMaxSamplesCallbackTaskVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE);
        unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::destroy::<(), (), ()>(
            &raw mut (*this).delegate,
        );
        Task::destroy(this as *mut Task);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(CpuProfileMaxSamplesCallbackTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl CpuProfileMaxSamplesCallbackTask {
    #[inline]
    pub unsafe fn new(
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> Self {
        let _delegate = rt::guard(&raw mut delegate);
        let mut this = Self {
            base: Task::new(),
            delegate: unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                &raw mut delegate,
            ),
        };
        this.base.vptr = rt::table!(CPU_PROFILE_MAX_SAMPLES_CALLBACK_TASK_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn run(this: *mut Self) { DiscardedSamplesDelegate::notify((*this).delegate.arrow()); }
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
    type_info: std::ptr::null(),
    slots: CpuProfileMaxSamplesCallbackTaskVtable {
        destroy: CpuProfileMaxSamplesCallbackTask::destroy,
        delete: |p0| unsafe {
            CpuProfileMaxSamplesCallbackTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: CpuProfileMaxSamplesCallbackTask::run,
    },
},));

rt::forward!(CpuProfileMaxSamplesCallbackTask as NewWithNativeModule<unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>>: new(delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamMap {
    pub code_map: MultimapCodeEntryMapInfo,
    pub code_entries: *mut CodeEntryStorage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryMapInfo {
    pub entry: *mut CodeEntry,
    pub size: u32,
}

#[cfg(not(feature = "libv8.so"))]
impl InstructionStreamMap {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { MultimapCodeEntryMapInfo::size(&raw const (*this).code_map) }
}

impl rt::Destroy for InstructionStreamMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStreamMap) { InstructionStreamMap::destroy(this) }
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
    pub unsafe fn construct(this: *mut Self) {
        StringsStorage::construct(
            &raw mut (*this).function_and_resource_names,
            V8_FLAGS.heap_snapshot_string_limit.value(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringsStorage::destroy(&raw mut (*this).function_and_resource_names); }

    #[inline]
    pub unsafe fn create_bool_ref_ref(
        args: CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
        args_6: *mut bool,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                *args_6,
                CodeEntryCodeType::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn create_bool(
        args: CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
        args_6: *mut bool,
        args_7: *mut CodeEntryCodeType,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                *args_6,
                *args_7,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn create_2(
        args: CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn create<const N: usize>(args: CodeTag, args_2: *const [i8; N]) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2 as *const i8,
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn create_bool_ref(
        args: CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>,
        args_6: *mut bool,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::new_move(args_5),
                *args_6,
                CodeEntryCodeType::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn create_str(args: CodeTag, args_2: *const i8) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                false,
                CodeEntryCodeType::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn strings(this: *mut Self) -> *mut StringsStorage { &raw mut (*this).function_and_resource_names }
}

impl rt::Destroy for CodeEntryStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntryStorage) { CodeEntryStorage::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection {
    pub resource_names: StringsStorage,
    pub finished_profiles: VectorCpuProfile,
    pub profiler: *mut CpuProfiler,
    /// Accessed by VM thread and profile generator thread.
    pub current_profiles: VectorCpuProfile,
    pub current_profiles_mutex: RecursiveMutex,
    pub isolate: *mut Isolate,
}

impl CpuProfilesCollection {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        RecursiveMutex::destroy(&raw mut (*this).current_profiles_mutex);
        VectorCpuProfile::destroy_5(&raw mut (*this).current_profiles);
        VectorCpuProfile::destroy_5(&raw mut (*this).finished_profiles);
        StringsStorage::destroy(&raw mut (*this).resource_names);
    }
}

rt::forward!(CpuProfilesCollection as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CpuProfilesCollection {
    #[inline]
    pub unsafe fn set_cpu_profiler(this: *mut Self, profiler: *mut CpuProfiler) { (*this).profiler = profiler; }

    #[inline]
    pub unsafe fn profiles(this: *mut Self) -> *mut VectorCpuProfile { &raw mut (*this).finished_profiles }

    #[inline]
    pub unsafe fn get_name(this: *mut Self, name: Tagged<Name>) -> *const i8 {
        StringsStorage::get_name(&raw mut (*this).resource_names, name)
    }

    /// Limits the number of profiles that can be simultaneously collected.
    pub const MAX_SIMULTANEOUS_PROFILES: i32 = 100;
}

impl rt::Destroy for CpuProfilesCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfilesCollection) { CpuProfilesCollection::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileJSONSerializer {
    pub profile: *mut CpuProfile,
    pub writer: *mut OutputStreamWriter,
}

impl CpuProfileJSONSerializer {
    #[inline]
    pub unsafe fn new(profile: *mut CpuProfile) -> Self {
        Self { profile, writer: std::ptr::null_mut::<OutputStreamWriter>() }
    }
}

impl CodeEntry {
    // Include the non-inl header before the rest of the headers.

    /// CodeEntry may reference strings (|name|, |resource_name|) managed by a
    /// StringsStorage instance. These must be freed via release_strings.
    #[inline]
    pub unsafe fn new(
        tag: CodeTag,
        name: *const i8,
        resource_name: *const i8,
        line_and_column: LineAndColumn,
        mut line_info: unique_ptr<SourcePositionTable, default_delete<SourcePositionTable>>,
        is_shared_cross_origin: bool,
        code_type: CodeEntryCodeType,
    ) -> Self {
        let _line_info = rt::guard(&raw mut line_info);
        Self {
            bit_field: <BitField<CodeTag, 0, 4>>::encode(tag)
                | <BitField<Builtin, 8, 20>>::encode_builtin(builtin::Illegal)
                | <BitField<CodeEntryCodeType, 29, 2>>::encode(code_type)
                | <BitField<bool, 31, 1>>::encode::<{ BIT_FIELD_SHIFT_31 }>(is_shared_cross_origin),
            ref_count: atomic::<usize, AtomicBaseTrue<usize>>::from_d(0),
            name,
            resource_name,
            line_and_column,
            script_id: UnboundScript::NO_SCRIPT_ID,
            position: 0,
            line_info: unique_ptr::<SourcePositionTable, default_delete<SourcePositionTable>>::new_move(
                &raw mut line_info,
            ),
            rare_data: unique_ptr::<CodeEntryRareData, default_delete<CodeEntryRareData>>::new(),
            instruction_start: NULL_ADDRESS,
            heap_object_location: std::ptr::null_mut::<usize>(),
        }
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        tree: *mut ProfileTree,
        entry: *mut CodeEntry,
        parent: *mut Self,
        line_and_column: LineAndColumn,
    ) {
        (*this).tree = tree;
        (*this).entry = entry;
        (*this).self_ticks = 0;
        (*this).children =
            unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::new();
        (*this).line_and_column = line_and_column;
        (*this).children_list = vector::<*mut Self, allocator<*mut Self>>::new();
        (*this).parent = parent;
        (*this).id = ProfileTree::next_node_id(tree);
        (*this).line_and_column_ticks = UnorderedMapI32I32Pair::new();
        (*this).deopt_infos = vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::new();
        ProfileTree::enqueue_node((*this).tree, this);
        if !ProfileTree::code_entries((*this).tree).is_null() {
            CodeEntryStorage::add_ref(ProfileTree::code_entries((*this).tree), (*this).entry);
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { ProfileTree::isolate((*this).tree) }
}

impl SourcePositionTable {
    pub unsafe fn set_position(this: *mut Self, pc_offset: i32, pos: LineAndColumn, inlining_id: i32) {
        // It's possible that we map multiple source positions to a pc_offset in
        // optimized code. Usually these map to the same line, so there is no
        // difference here as we only store line number and not line/col in the form
        // of a script offset. Ignore any subsequent sets to the same offset.
        if !vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::empty(&raw const (*this).pc_offsets_to_lines)
            && (*vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::back_mut(
                &raw mut (*this).pc_offsets_to_lines,
            ))
            .pc_offset
                == pc_offset
        {
            return;
        }
        // Check that we are inserting in ascending order, so that the vector remains
        // sorted.
        if vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::empty(&raw const (*this).pc_offsets_to_lines)
            || (*vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::back_mut(
                &raw mut (*this).pc_offsets_to_lines,
            ))
            .line_number
                != pos.line
            || (*vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::back_mut(
                &raw mut (*this).pc_offsets_to_lines,
            ))
            .column_number
                != pos.column
            || (*vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::back_mut(
                &raw mut (*this).pc_offsets_to_lines,
            ))
            .inlining_id
                != inlining_id
        {
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::push_back_move(
                &raw mut (*this).pc_offsets_to_lines,
                SourcePositionTuple { pc_offset, line_number: pos.line, column_number: pos.column, inlining_id },
            );
        }
    }

    pub unsafe fn get_source_line_number(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::get_tuple(this, pc_offset)).line_number
    }

    pub unsafe fn get_source_column_number(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::get_tuple(this, pc_offset)).column_number
    }

    pub unsafe fn get_source_line_and_column(this: *const Self, pc_offset: i32) -> LineAndColumn {
        let tuple = Self::get_tuple(this, pc_offset);
        LineAndColumn { line: (*tuple).line_number, column: (*tuple).column_number }
    }

    pub unsafe fn get_inlining_id(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::get_tuple(this, pc_offset)).inlining_id
    }

    pub unsafe fn get_tuple(this: *const Self, pc_offset: i32) -> *const SourcePositionTuple {
        if vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::empty(&raw const (*this).pc_offsets_to_lines)
        {
            return EMPTY_TUPLE_STATIC.p();
        }
        let mut it = lower_bound::<__wrap_iter<*const SourcePositionTuple>, SourcePositionTuple>(
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::begin(
                &raw const (*this).pc_offsets_to_lines,
            ),
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::end(&raw const (*this).pc_offsets_to_lines),
            &SourcePositionTuple {
                pc_offset,
                line_number: 0,
                column_number: 0,
                inlining_id: SourcePosition::NOT_INLINED,
            },
        );
        if !eq_wrap_iter_wrap_iter::<SourcePositionTuple>(
            it,
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::begin(
                &raw const (*this).pc_offsets_to_lines,
            ),
        ) {
            __wrap_iter::<*const SourcePositionTuple>::dec(&raw mut it);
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
    pub unsafe fn size(this: *const Self) -> usize {
        size_of::<Self>().wrapping_add(
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::capacity(
                &raw const (*this).pc_offsets_to_lines,
            )
            .wrapping_mul(size_of::<SourcePositionTuple>()),
        )
    }

    pub unsafe fn print(this: *const Self) {
        OS::print(c" - source position table at %p\n".as_ptr(), rt::va!(this));
        for pos_info in rt::each(
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::begin(
                &raw const (*this).pc_offsets_to_lines,
            )
            .__i,
            vector::<SourcePositionTuple, allocator<SourcePositionTuple>>::end(&raw const (*this).pc_offsets_to_lines)
                .__i,
        ) {
            OS::print(
                c"    %d --> line_number: %d inlining_id: %d\n".as_ptr(),
                rt::va!((*pos_info).pc_offset, (*pos_info).line_number, (*pos_info).inlining_id),
            );
        }
    }
}

pub static EMPTY_RESOURCE_NAME: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static EMPTY_BAILOUT_REASON: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static NO_DEOPT_REASON: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static PROGRAM_ENTRY_NAME: rt::Const<*const i8> = rt::Const::new(c"(program)".as_ptr());

pub static IDLE_ENTRY_NAME: rt::Const<*const i8> = rt::Const::new(c"(idle)".as_ptr());

pub static GARBAGE_COLLECTOR_ENTRY_NAME: rt::Const<*const i8> = rt::Const::new(c"(garbage collector)".as_ptr());

pub static UNRESOLVED_FUNCTION_NAME: rt::Const<*const i8> = rt::Const::new(c"(unresolved function)".as_ptr());

pub static ROOT_ENTRY_NAME: rt::Const<*const i8> = rt::Const::new(c"(root)".as_ptr());

impl CodeEntry {
    pub unsafe fn program_entry() -> *mut Self {
        if PROGRAM_ENTRY_GUARD.begin() {
            LeakyObject::<Self>::construct_code_tag(
                PROGRAM_ENTRY.p(),
                CodeTag::Function,
                *PROGRAM_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut CodeEntryCodeType::OTHER,
            );
            PROGRAM_ENTRY_GUARD.end();
        }
        LeakyObject::<Self>::get(PROGRAM_ENTRY.p())
    }
}

pub static PROGRAM_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static PROGRAM_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn idle_entry() -> *mut Self {
        if IDLE_ENTRY_GUARD.begin() {
            LeakyObject::<Self>::construct_code_tag(
                IDLE_ENTRY.p(),
                CodeTag::Function,
                *IDLE_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut CodeEntryCodeType::OTHER,
            );
            IDLE_ENTRY_GUARD.end();
        }
        LeakyObject::<Self>::get(IDLE_ENTRY.p())
    }
}

pub static IDLE_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static IDLE_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn gc_entry() -> *mut Self {
        if GC_ENTRY_GUARD.begin() {
            LeakyObject::<Self>::construct_code_tag(
                GC_ENTRY.p(),
                CodeTag::Builtin,
                *GARBAGE_COLLECTOR_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut CodeEntryCodeType::OTHER,
            );
            GC_ENTRY_GUARD.end();
        }
        LeakyObject::<Self>::get(GC_ENTRY.p())
    }
}

pub static GC_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static GC_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn unresolved_entry() -> *mut Self {
        if UNRESOLVED_ENTRY_GUARD.begin() {
            LeakyObject::<Self>::construct_code_tag(
                UNRESOLVED_ENTRY.p(),
                CodeTag::Function,
                *UNRESOLVED_FUNCTION_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut CodeEntryCodeType::OTHER,
            );
            UNRESOLVED_ENTRY_GUARD.end();
        }
        LeakyObject::<Self>::get(UNRESOLVED_ENTRY.p())
    }
}

pub static UNRESOLVED_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static UNRESOLVED_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn root_entry() -> *mut Self {
        if ROOT_ENTRY_GUARD.begin() {
            LeakyObject::<Self>::construct_code_tag(
                ROOT_ENTRY.p(),
                CodeTag::Function,
                *ROOT_ENTRY_NAME.p(),
                *EMPTY_RESOURCE_NAME.p(),
                LineAndColumn {
                    line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                    column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut CodeEntryCodeType::OTHER,
            );
            ROOT_ENTRY_GUARD.end();
        }
        LeakyObject::<Self>::get(ROOT_ENTRY.p())
    }
}

pub static ROOT_ENTRY: rt::Global<LeakyObject<CodeEntry>> = rt::Global::zeroed();

pub static ROOT_ENTRY_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn get_hash(this: *const Self) -> usize {
        let mut hasher = Hasher::new();
        if (*this).script_id != UnboundScript::NO_SCRIPT_ID {
            Hasher::add_i32(&raw mut hasher, (*this).script_id);
            Hasher::add_i32(&raw mut hasher, (*this).position);
        } else {
            Hasher::add_2::<*const i8, i8>(&raw mut hasher, (*this).name);
            Hasher::add_2::<*const i8, i8>(&raw mut hasher, (*this).resource_name);
            Hasher::add_i32(&raw mut hasher, (*this).position);
        }
        hasher.hash()
    }

    pub unsafe fn is_same_function_as(this: *const Self, entry: *const Self) -> bool {
        if this == entry {
            return true;
        }
        if (*this).script_id != UnboundScript::NO_SCRIPT_ID {
            return (*this).script_id == (*entry).script_id && (*this).position == (*entry).position;
        }
        (*this).name == (*entry).name
            && (*this).resource_name == (*entry).resource_name
            && (*this).line_and_column.line == (*entry).line_and_column.line
            && (*this).line_and_column.column == (*entry).line_and_column.column
    }

    pub unsafe fn set_builtin_id(this: *mut Self, id: Builtin) {
        (*this).bit_field = <BitField<CodeTag, 0, 4>>::update::<{ <BitField<CodeTag, 0, 4>>::MASK_CODE_TAG }, 0, 0>(
            (*this).bit_field,
            CodeTag::Builtin,
        );
        (*this).bit_field = <BitField<Builtin, 8, 20>>::update::<{ <BitField<Builtin, 8, 20>>::MASK_BUILTIN }, 0, 0>(
            (*this).bit_field,
            id,
        );
    }

    pub unsafe fn get_source_position(this: *const Self, pc_offset: i32) -> LineAndColumn {
        if (*this).line_info.to_bool() {
            return SourcePositionTable::get_source_line_and_column((*this).line_info.arrow(), pc_offset);
        }
        LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO }
    }

    pub unsafe fn set_inline_stacks(
        this: *mut Self,
        inline_entries: *mut UnorderedSetCodeEntryEquals,
        inline_stacks: *mut UnorderedMapProfileStackTrace,
    ) {
        UnorderedSetCodeEntryEquals::assign_move(
            &raw mut (*Self::ensure_rare_data(this)).inline_entries,
            inline_entries,
        );
        UnorderedMapProfileStackTrace::assign_move(&raw mut (*(*this).rare_data.arrow()).inline_stacks, inline_stacks);
    }

    pub unsafe fn get_inline_stack(this: *const Self, pc_offset: i32) -> *const ProfileStackTrace {
        if !(*this).line_info.to_bool() {
            return std::ptr::null::<ProfileStackTrace>();
        }
        let inlining_id = SourcePositionTable::get_inlining_id((*this).line_info.arrow(), pc_offset);
        if inlining_id == SourcePosition::NOT_INLINED {
            return std::ptr::null::<ProfileStackTrace>();
        }
        let it = UnorderedMapProfileStackTrace::find_mut(
            &raw mut (*(*this).rare_data.arrow()).inline_stacks,
            &raw const inlining_id,
        );
        if !eq::<i32, ProfileStackTrace>(
            it,
            UnorderedMapProfileStackTrace::end_mut(&raw mut (*(*this).rare_data.arrow()).inline_stacks),
        ) {
            &raw mut (*it.arrow()).second
        } else {
            std::ptr::null_mut::<ProfileStackTrace>()
        }
    }

    pub unsafe fn set_deopt_info(
        this: *mut Self,
        deopt_reason: *const i8,
        deopt_id: i32,
        inlined_frames: *mut vector<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>,
    ) {
        let rare_data = Self::ensure_rare_data(this);
        (*rare_data).deopt_reason = deopt_reason;
        (*rare_data).deopt_id = deopt_id;
        vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::assign_move(
            &raw mut (*rare_data).deopt_inlined_frames,
            inlined_frames,
        );
    }

    pub unsafe fn fill_function_info(this: *mut Self, shared: Tagged<SharedFunctionInfo>) {
        if !is_script_heap_object(SharedFunctionInfo::script(shared.arrow())) {
            return;
        }
        let script =
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(shared.arrow()));
        Self::set_script_id(this, Script::id(script.arrow()));
        Self::set_position(this, SharedFunctionInfo::start_position(shared.arrow()));
        if SharedFunctionInfo::all_optimization_disabled(shared.arrow()) {
            Self::set_bailout_reason(
                this,
                get_bailout_reason(SharedFunctionInfo::disabled_optimization_reason(shared.arrow())),
            );
        }
    }

    pub unsafe fn estimated_size(this: *const Self) -> usize {
        let mut estimated_size: usize = 0;
        if (*this).rare_data.to_bool() {
            estimated_size = estimated_size.wrapping_add(size_of::<*mut CodeEntryRareData>());
            let range = &raw mut (*(*this).rare_data.arrow()).inline_entries;
            let mut begin = UnorderedSetCodeEntryEquals::begin_mut(range);
            let end = UnorderedSetCodeEntryEquals::end_mut(range);
            while ne_hash_const_iterator::<*mut Self, *mut Self>(begin, end) {
                let inline_entry = begin.deref();
                estimated_size = estimated_size.wrapping_add(Self::estimated_size(*inline_entry));
                __hash_const_iterator::<*mut __hash_node<*mut Self, *mut Self>>::inc(&raw mut begin);
            }
            estimated_size = estimated_size.wrapping_add(
                UnorderedSetCodeEntryEquals::size(&raw const (*(*this).rare_data.arrow()).inline_entries)
                    .wrapping_mul(size_of::<*mut Self>()),
            );
            let range_2 = &raw mut (*(*this).rare_data.arrow()).inline_stacks;
            let mut begin_2 = UnorderedMapProfileStackTrace::begin_mut(range_2);
            let end_2 = UnorderedMapProfileStackTrace::end_mut(range_2);
            while !eq::<i32, ProfileStackTrace>(begin_2, end_2) {
                let inline_stack_pair = begin_2.deref() as *const pair<i32, ProfileStackTrace>;
                estimated_size = estimated_size.wrapping_add(
                    ProfileStackTrace::size(&raw const (*inline_stack_pair).second)
                        .wrapping_mul(size_of::<CodeEntryAndPosition>()),
                );
                __hash_map_iterator::<__hash_iterator<*mut HashNodeProfileStackTrace>>::inc(&raw mut begin_2);
            }
            estimated_size = estimated_size.wrapping_add(
                UnorderedMapProfileStackTrace::size(&raw const (*(*this).rare_data.arrow()).inline_stacks)
                    .wrapping_mul(size_of::<i32>() + size_of::<pair<i32, ProfileStackTrace>>()),
            );
            estimated_size = estimated_size.wrapping_add(
                vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::capacity(
                    &raw const (*(*this).rare_data.arrow()).deopt_inlined_frames,
                )
                .wrapping_mul(size_of::<CpuProfileDeoptFrame>()),
            );
        }
        if (*this).line_info.to_bool() {
            estimated_size = estimated_size.wrapping_add(SourcePositionTable::size((*this).line_info.arrow()));
        }
        size_of::<Self>().wrapping_add(estimated_size)
    }

    pub unsafe fn get_deopt_info(ret: *mut CpuProfileDeoptInfo, this: *mut Self) {
        *ret = CpuProfileDeoptInfo::new();
        let _info = rt::guard(ret);
        (*ret).deopt_reason = (*(*this).rare_data.arrow()).deopt_reason;
        if vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::empty(
            &raw const (*(*this).rare_data.arrow()).deopt_inlined_frames,
        ) {
            vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::push_back_move(
                &raw mut (*ret).stack,
                CpuProfileDeoptFrame { script_id: (*this).script_id, position: Self::position(this).max(0) as usize },
            );
        } else {
            vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::assign_x(
                &raw mut (*ret).stack,
                &raw const (*(*this).rare_data.arrow()).deopt_inlined_frames,
            );
        }
        core::mem::forget(_info);
    }

    pub unsafe fn ensure_rare_data(this: *mut Self) -> *mut CodeEntryRareData {
        if !(*this).rare_data.to_bool() {
            // On platforms with store-store reordering, we need to ensure that the
            // field initializations in RareData complete before the pointer (in the
            // std::unique_ptr) becomes visible. Using an std::atomic for rare_data
            // would also work, but would penalize every read, also on platforms with
            // no store-store reordering (like x64).
            // See http://crbug.com/513435594 for additional details.
            let rare_data = rt::new_at(
                rt::operator_new(size_of::<CodeEntryRareData>()) as *mut CodeEntryRareData,
                CodeEntryRareData::new(),
            );
            atomic_thread_fence(MEMORY_ORDER_RELEASE);
            unique_ptr::<CodeEntryRareData, default_delete<CodeEntryRareData>>::reset::<()>(
                &raw mut (*this).rare_data,
                rare_data,
            );
        }
        (*this).rare_data.get()
    }

    /// Releases strings owned by this CodeEntry, which may be allocated in the
    /// provided StringsStorage instance. This instance is not stored directly
    /// with the CodeEntry in order to reduce memory footprint.
    /// Called before every destruction.
    pub unsafe fn release_strings(this: *mut Self, strings: *mut StringsStorage) {
        if !(*this).name.is_null() {
            StringsStorage::release(strings, (*this).name);
            (*this).name = std::ptr::null::<i8>();
        }
        if !(*this).resource_name.is_null() {
            StringsStorage::release(strings, (*this).resource_name);
            (*this).resource_name = std::ptr::null::<i8>();
        }
    }

    pub unsafe fn print(this: *const Self) {
        OS::print(c"CodeEntry: at %p\n".as_ptr(), rt::va!(this));
        OS::print(c" - name: %s\n".as_ptr(), rt::va!((*this).name));
        OS::print(c" - resource_name: %s\n".as_ptr(), rt::va!((*this).resource_name));
        OS::print(c" - line_number: %d\n".as_ptr(), rt::va!((*this).line_and_column.line));
        OS::print(c" - column_number: %d\n".as_ptr(), rt::va!((*this).line_and_column.column));
        OS::print(c" - script_id: %d\n".as_ptr(), rt::va!((*this).script_id));
        OS::print(c" - position: %d\n".as_ptr(), rt::va!((*this).position));
        if (*this).line_info.to_bool() {
            SourcePositionTable::print((*this).line_info.arrow());
        }
        if (*this).rare_data.to_bool() {
            OS::print(c" - deopt_reason: %s\n".as_ptr(), rt::va!((*(*this).rare_data.arrow()).deopt_reason));
            OS::print(c" - bailout_reason: %s\n".as_ptr(), rt::va!((*(*this).rare_data.arrow()).bailout_reason));
            OS::print(c" - deopt_id: %d\n".as_ptr(), rt::va!((*(*this).rare_data.arrow()).deopt_id));
            if !UnorderedMapProfileStackTrace::empty(&raw const (*(*this).rare_data.arrow()).inline_stacks) {
                OS::print(c" - inline stacks:\n".as_ptr(), rt::va!());
                let mut it =
                    UnorderedMapProfileStackTrace::begin_mut(&raw mut (*(*this).rare_data.arrow()).inline_stacks);
                while !eq::<i32, ProfileStackTrace>(
                    it,
                    UnorderedMapProfileStackTrace::end_mut(&raw mut (*(*this).rare_data.arrow()).inline_stacks),
                ) {
                    OS::print(c"    inlining_id: [%d]\n".as_ptr(), rt::va!((*it.arrow()).first));
                    let range = &raw mut (*it.arrow()).second;
                    for e in rt::each(ProfileStackTrace::begin_mut(range).__i, ProfileStackTrace::end_mut(range).__i) {
                        OS::print(
                            c"     %s --> %d:%d\n".as_ptr(),
                            rt::va!(
                                Self::name((*e).code_entry),
                                (*e).line_and_column.line,
                                (*e).line_and_column.column
                            ),
                        );
                    }
                    __hash_map_iterator::<__hash_iterator<*mut HashNodeProfileStackTrace>>::post_inc(&raw mut it, 0);
                }
            } else {
                OS::print(c" - inline stacks: (empty)\n".as_ptr(), rt::va!());
            }
            if !vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::empty(
                &raw const (*(*this).rare_data.arrow()).deopt_inlined_frames,
            ) {
                OS::print(c" - deopt inlined frames:\n".as_ptr(), rt::va!());
                let range = &raw mut (*(*this).rare_data.arrow()).deopt_inlined_frames;
                for frame in rt::each(
                    vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::begin_mut(range).__i,
                    vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::end_mut(range).__i,
                ) {
                    OS::print(
                        c"script_id: %d position: %zu\n".as_ptr(),
                        rt::va!((*frame).script_id, (*frame).position),
                    );
                }
            } else {
                OS::print(c" - deopt inlined frames: (empty)\n".as_ptr(), rt::va!());
            }
        }
        OS::print(c"\n".as_ptr(), rt::va!());
    }
}

impl ProfileNode {
    pub unsafe fn destroy(this: *mut Self) {
        if !ProfileTree::code_entries((*this).tree).is_null() {
            CodeEntryStorage::dec_ref(ProfileTree::code_entries((*this).tree), (*this).entry);
        }
        vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::destroy_2(&raw mut (*this).deopt_infos);
        UnorderedMapI32I32Pair::destroy(&raw mut (*this).line_and_column_ticks);
        vector::<*mut Self, allocator<*mut Self>>::destroy(&raw mut (*this).children_list);
        unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::destroy(
            &raw mut (*this).children,
        );
    }

    pub unsafe fn source_type(this: *const Self) -> CpuProfileNodeSourceType {
        // Handle metadata and VM state code entry types.
        if (*this).entry == CodeEntry::program_entry()
            || (*this).entry == CodeEntry::idle_entry()
            || (*this).entry == CodeEntry::gc_entry()
            || (*this).entry == CodeEntry::root_entry()
        {
            return CpuProfileNodeSourceType::Internal;
        }
        if (*this).entry == CodeEntry::unresolved_entry() {
            return CpuProfileNodeSourceType::Unresolved;
        }
        // Otherwise, resolve based on logger tag.
        match CodeEntry::code_tag((*this).entry) {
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

    pub unsafe fn collect_deopt_info(this: *mut Self, entry: *mut CodeEntry) {
        {
            rt::temp!(t, CpuProfileDeoptInfo);
            CodeEntry::get_deopt_info(t.p(), entry);
            vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::push_back_move_6(
                &raw mut (*this).deopt_infos,
                t.live(),
            );
        }
        CodeEntry::clear_deopt_info(entry);
    }

    pub unsafe fn find_child(this: *mut Self, entry: *mut CodeEntry, line_and_column: LineAndColumn) -> *mut Self {
        let map_entry =
            unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::find_mut(
                &raw mut (*this).children,
                &CodeEntryAndPosition { code_entry: entry, line_and_column },
            );
        if !eq::<CodeEntryAndPosition, *mut Self>(
            map_entry,
            unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::end_mut(
                &raw mut (*this).children,
            ),
        ) {
            (*map_entry.arrow()).second
        } else {
            std::ptr::null_mut::<Self>()
        }
    }

    pub unsafe fn find_or_add_child(
        this: *mut Self,
        entry: *mut CodeEntry,
        line_and_column: LineAndColumn,
    ) -> *mut Self {
        let map_entry =
            unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::find_mut(
                &raw mut (*this).children,
                &CodeEntryAndPosition { code_entry: entry, line_and_column },
            );
        if eq::<CodeEntryAndPosition, *mut Self>(
            map_entry,
            unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::end_mut(
                &raw mut (*this).children,
            ),
        ) {
            let node = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(node, (*this).tree, entry, this, line_and_column);
            *unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::index_move_3(
                &raw mut (*this).children,
                &mut CodeEntryAndPosition { code_entry: entry, line_and_column },
            ) = node;
            vector::<*mut Self, allocator<*mut Self>>::push_back_copy(&raw mut (*this).children_list, node);
            node
        } else {
            (*map_entry.arrow()).second
        }
    }

    pub unsafe fn increment_line_and_column_ticks(this: *mut Self, line_and_column: LineAndColumn) {
        if line_and_column.line == CpuProfileNode::NO_LINE_NUMBER_INFO {
            return;
        }
        // Increment a hit counter of a certain source line.
        // Adds a new source line if not found.
        let mut t = pair::<i32, i32>::with_u1(line_and_column.line, line_and_column.column);
        let p = UnorderedMapI32I32Pair::index_move_3(&raw mut (*this).line_and_column_ticks, &raw mut t);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn get_line_ticks(this: *const Self, entries: *mut LineTick, length: u32) -> bool {
        if entries.is_null() || length == 0 {
            return false;
        }
        let line_count = UnorderedMapI32I32Pair::size(&raw const (*this).line_and_column_ticks) as u32;
        if line_count == 0 {
            return true;
        }
        if length < line_count {
            return false;
        }
        let mut entry = entries;
        let mut p = UnorderedMapI32I32Pair::begin(&raw const (*this).line_and_column_ticks);
        while !eq_hash_const_iterator::<pair<i32, i32>, i32>(
            p,
            UnorderedMapI32I32Pair::end(&raw const (*this).line_and_column_ticks),
        ) {
            (*entry).line = (*p.arrow()).first.first;
            (*entry).column = (*p.arrow()).first.second;
            (*entry).hit_count = (*p.arrow()).second as u32;
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeI32I32Pair>>::post_inc(&raw mut p, 0);
            entry = entry.add(1);
        }
        true
    }

    pub unsafe fn print(this: *const Self, indent: i32) {
        let line_and_column = Self::line_and_column(this);
        OS::print(
            c"%5u %*s %s:%d:%d %d %d #%d".as_ptr(),
            rt::va!(
                (*this).self_ticks,
                indent,
                rt::EMPTY.as_ptr(),
                CodeEntry::name((*this).entry),
                line_and_column.line,
                line_and_column.column,
                Self::source_type(this) as i32,
                CodeEntry::script_id((*this).entry),
                Self::id(this)
            ),
        );
        if *CodeEntry::resource_name((*this).entry).add(0) != 0 {
            OS::print(
                c" %s:%d:%d".as_ptr(),
                rt::va!(
                    CodeEntry::resource_name((*this).entry),
                    CodeEntry::line_and_column((*this).entry).line,
                    CodeEntry::line_and_column((*this).entry).column
                ),
            );
        }
        OS::print(c"\n".as_ptr(), rt::va!());
        for info in rt::each(
            vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::begin(&raw const (*this).deopt_infos).__i,
            vector::<CpuProfileDeoptInfo, allocator<CpuProfileDeoptInfo>>::end(&raw const (*this).deopt_infos).__i,
        ) {
            OS::print(
                c"%*s;;; deopted at script_id: %d position: %zu with reason '%s'.\n".as_ptr(),
                rt::va!(
                    indent.wrapping_add(10),
                    rt::EMPTY.as_ptr(),
                    (*vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::index(
                        &raw const (*info).stack,
                        0
                    ))
                    .script_id,
                    (*vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::index(
                        &raw const (*info).stack,
                        0
                    ))
                    .position,
                    (*info).deopt_reason
                ),
            );
            let mut index: usize = 1;
            while index
                < vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::size(&raw const (*info).stack)
            {
                OS::print(
                    c"%*s;;;     Inline point: script_id %d position: %zu.\n".as_ptr(),
                    rt::va!(
                        indent.wrapping_add(10),
                        rt::EMPTY.as_ptr(),
                        (*vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::index(
                            &raw const (*info).stack,
                            index
                        ))
                        .script_id,
                        (*vector::<CpuProfileDeoptFrame, allocator<CpuProfileDeoptFrame>>::index(
                            &raw const (*info).stack,
                            index
                        ))
                        .position
                    ),
                );
                index += 1;
            }
        }
        let bailout_reason = CodeEntry::bailout_reason((*this).entry);
        if bailout_reason != get_bailout_reason(BailoutReason::NoReason) && bailout_reason != *EMPTY_BAILOUT_REASON.p()
        {
            OS::print(
                c"%*s bailed out due to '%s'\n".as_ptr(),
                rt::va!(indent.wrapping_add(10), rt::EMPTY.as_ptr(), bailout_reason),
            );
        }
        let mut begin = unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::begin(
            &raw const (*this).children,
        );
        let end = unordered_map::<CodeEntryAndPosition, *mut Self, ProfileNodeHasher, ProfileNodeEquals>::end(
            &raw const (*this).children,
        );
        while !eq_hash_const_iterator::<CodeEntryAndPosition, *mut Self>(begin, end) {
            let child = *begin.deref();
            Self::print(child.second, indent.wrapping_add(2));
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeProfileNode>>::inc(&raw mut begin);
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
    pub unsafe fn before_traversing_child(this: *mut Self, p1: *mut ProfileNode, p2: *mut ProfileNode) {}

    #[inline]
    pub unsafe fn after_all_children_traversed(this: *mut Self, node: *mut ProfileNode) {
        if !node.is_null() {
            ProfileNode::destroy(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
    }
}

impl ProfileTree {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, storage: *mut CodeEntryStorage) {
        (*this).pending_nodes = vector::<*const ProfileNode, allocator<*const ProfileNode>>::new();
        (*this).next_node_id = 1;
        (*this).isolate = isolate;
        (*this).code_entries = storage;
        let p = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::construct(
            p,
            this,
            CodeEntry::root_entry(),
            std::ptr::null_mut::<ProfileNode>(),
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO },
        );
        (*this).root = p;
    }

    pub unsafe fn destroy(this: *mut Self) {
        {
            let mut cb = rt::room!(DeleteNodesCallback);
            Self::traverse_depth_first(this, &raw mut cb);
        }
        vector::<*const ProfileNode, allocator<*const ProfileNode>>::destroy(&raw mut (*this).pending_nodes);
    }

    pub unsafe fn add_path_from_end(
        this: *mut Self,
        path: *const vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        pos: LineAndColumn,
        update_stats: bool,
    ) -> *mut ProfileNode {
        let mut node = (*this).root;
        let mut last_entry: *mut CodeEntry = std::ptr::null_mut::<CodeEntry>();
        let range = reversed::<
            *const vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
            reverse_iterator<__wrap_iter<*const *mut CodeEntry>>,
            vector<*mut CodeEntry, allocator<*mut CodeEntry>>,
        >(path);
        let mut begin = range.begin();
        let end = range.end();
        while ne_wrap_iter::<*const *mut CodeEntry>(begin, end) {
            'next: {
                let entry = *begin.deref();
                if entry.is_null() {
                    break 'next;
                }
                last_entry = entry;
                node = ProfileNode::find_or_add_child(
                    node,
                    entry,
                    LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    },
                );
            }
            reverse_iterator::<__wrap_iter<*const *mut CodeEntry>>::inc_2(&raw mut begin);
        }
        if !last_entry.is_null() && CodeEntry::has_deopt_info(last_entry) {
            ProfileNode::collect_deopt_info(node, last_entry);
        }
        if update_stats {
            ProfileNode::increment_self_ticks(node);
            if pos.line != CpuProfileNode::NO_LINE_NUMBER_INFO {
                ProfileNode::increment_line_and_column_ticks(node, pos);
            }
        }
        node
    }

    pub unsafe fn add_path_from_end_profile_stack_trace(
        this: *mut Self,
        path: *const ProfileStackTrace,
        pos: LineAndColumn,
        update_stats: bool,
        mode: CpuProfilingMode,
    ) -> *mut ProfileNode {
        let mut node = (*this).root;
        let mut last_entry: *mut CodeEntry = std::ptr::null_mut::<CodeEntry>();
        let mut parent_pos =
            LineAndColumn { line: CpuProfileNode::NO_LINE_NUMBER_INFO, column: CpuProfileNode::NO_COLUMN_NUMBER_INFO };
        let range = reversed::<
            *const ProfileStackTrace,
            reverse_iterator<__wrap_iter<*const CodeEntryAndPosition>>,
            ProfileStackTrace,
        >(path);
        let mut begin = range.begin();
        let end = range.end();
        while ne_wrap_iter::<*const CodeEntryAndPosition>(begin, end) {
            'next: {
                let parts = begin.deref();
                if (*parts).code_entry.is_null() {
                    break 'next;
                }
                last_entry = (*parts).code_entry;
                node = ProfileNode::find_or_add_child(node, (*parts).code_entry, parent_pos);
                parent_pos = if matches!(mode, CpuProfilingMode::CallerLineNumbers) {
                    (*parts).line_and_column
                } else {
                    LineAndColumn {
                        line: CpuProfileNode::NO_LINE_NUMBER_INFO,
                        column: CpuProfileNode::NO_COLUMN_NUMBER_INFO,
                    }
                };
            }
            reverse_iterator::<__wrap_iter<*const CodeEntryAndPosition>>::inc_2(&raw mut begin);
        }
        if !last_entry.is_null() && CodeEntry::has_deopt_info(last_entry) {
            ProfileNode::collect_deopt_info(node, last_entry);
        }
        if update_stats {
            ProfileNode::increment_self_ticks(node);
            if pos.line != CpuProfileNode::NO_LINE_NUMBER_INFO {
                ProfileNode::increment_line_and_column_ticks(node, pos);
            }
        }
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Position {
    pub node: *mut ProfileNode,
    pub child_idx: i32,
}

impl Position {
    #[inline]
    pub unsafe fn new(node: *mut ProfileNode) -> Self { Self { node, child_idx: 0 } }

    #[inline(always)]
    pub unsafe fn current_child(this: *mut Self) -> *mut ProfileNode {
        *vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::at(
            ProfileNode::children((*this).node),
            (*this).child_idx as usize,
        )
    }

    #[inline(always)]
    pub unsafe fn has_current_child(this: *mut Self) -> bool {
        (*this).child_idx
            < vector::<*mut ProfileNode, allocator<*mut ProfileNode>>::size(ProfileNode::children((*this).node)) as i32
    }

    #[inline(always)]
    pub unsafe fn next_child(this: *mut Self) { (*this).child_idx = (*this).child_idx.wrapping_add(1); }
}

rt::forward!(Position as NewWithZone<*mut ProfileNode, (), false, (), (), false>: new(node: *mut ProfileNode) -> Self = Self::new);

impl ProfileTree {
    /// Non-recursive implementation of a depth-first post-order tree traversal.
    pub unsafe fn traverse_depth_first(this: *mut Self, callback: *mut DeleteNodesCallback) {
        rt::scoped!(vector<Position, allocator<Position>>, stack = vector::<Position, allocator<Position>>::new());
        vector::<Position, allocator<Position>>::emplace_back_10::<*mut ProfileNode>(&raw mut stack, (*this).root);
        while !vector::<Position, allocator<Position>>::empty(&raw const stack) {
            let current = vector::<Position, allocator<Position>>::back_mut(&raw mut stack);
            if Position::has_current_child(current) {
                DeleteNodesCallback::before_traversing_child(
                    callback,
                    (*current).node,
                    Position::current_child(current),
                );
                vector::<Position, allocator<Position>>::emplace_back_10::<*mut ProfileNode>(
                    &raw mut stack,
                    Position::current_child(current),
                );
            } else {
                DeleteNodesCallback::after_all_children_traversed(callback, (*current).node);
                if vector::<Position, allocator<Position>>::size(&raw const stack) > 1 {
                    let parent = vector::<Position, allocator<Position>>::index_mut(
                        &raw mut stack,
                        vector::<Position, allocator<Position>>::size(&raw const stack).wrapping_sub(2),
                    );
                    Position::next_child(parent);
                }
                // Remove child from the stack.
                vector::<Position, allocator<Position>>::pop_back(&raw mut stack);
            }
        }
    }
}

impl ContextFilter {
    /// Invoked when a native context has changed address.
    pub unsafe fn on_move_event(this: *mut Self, from_address: usize, to_address: usize) {
        if (*this).native_context_address() != from_address {
            return;
        }
        Self::set_native_context_address(this, to_address);
    }
}

#[inline]
pub unsafe fn to_string(source: CpuProfileSource) -> *const i8 {
    match source {
        CpuProfileSource::Unspecified => c"Unspecified".as_ptr(),
        CpuProfileSource::Inspector => c"Inspector".as_ptr(),
        CpuProfileSource::SelfProfiling => c"SelfProfiling".as_ptr(),
        CpuProfileSource::Internal => c"Internal".as_ptr(),
    }
}

pub static LAST_ID: rt::Global<atomic<u32, AtomicBaseTrue<u32>>> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn construct(
        this: *mut Self,
        profiler: *mut CpuProfiler,
        id: u32,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) {
        let _delegate = rt::guard(&raw mut delegate);
        (*this).title = title;
        CpuProfilingOptions::construct_move(&raw mut (*this).options, options);
        (*this).delegate = unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
            &raw mut delegate,
        );
        (*this).context_filter = ContextFilter::new(NULL_ADDRESS);
        (*this).start_time = TimeTicks::now();
        (*this).end_time = TimeTicks::new();
        (*this).samples = deque::<CpuProfileSampleInfo>::new();
        ProfileTree::construct(
            &raw mut (*this).top_down,
            CpuProfiler::isolate(profiler),
            CpuProfiler::code_entries(profiler),
        );
        (*this).profiler = profiler;
        (*this).streaming_next_sample = 0;
        (*this).id = id;
        (*this).next_sample_delta = TimeDelta::new();
        // The startTime timestamp is not converted to Perfetto's clock domain and
        // will get out of sync with other timestamps Perfetto knows about, including
        // the automatic trace event "ts" timestamp. startTime is included for
        // backward compatibility with the tracing protocol but the value of "ts"
        // should be used instead (it is recorded nearly immediately after).
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_double(
            value.arrow(),
            c"startTime".as_ptr(),
            TimeDelta::in_microseconds(&(*this).start_time.base.since_origin()) as f64,
        );
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC625.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC625.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"Profile".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
        if (*this).delegate.to_bool() {
            DiscardedSamplesDelegate::set_id((*this).delegate.arrow(), (*this).id);
        }
        if CpuProfilingOptions::has_filter_context(&raw const (*this).options) {
            let raw_filter_context = CpuProfilingOptions::raw_filter_context(&raw const (*this).options) as usize;
            ContextFilter::set_native_context_address(&raw mut (*this).context_filter, raw_filter_context);
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC625: rt::Global<isize> = rt::Global::new(0);

impl CpuProfile {
    pub unsafe fn check_subsample(this: *mut Self, source_sampling_interval: TimeDelta) -> bool {
        // If the sampling source's sampling interval is 0, record as many samples
        // are possible irrespective of the profile's sampling interval. Manually
        // taken samples (via collect_sample) fall into this case as well.
        if source_sampling_interval.is_zero() {
            return true;
        }
        TimeDelta::sub_assign(&raw mut (*this).next_sample_delta, source_sampling_interval);
        if le_2((*this).next_sample_delta.cmp(TimeDelta::new()), CmpUnspecifiedParam { _empty: 0 }) {
            (*this).next_sample_delta = TimeDelta::from_microseconds(CpuProfilingOptions::sampling_interval_us(
                &raw const (*this).options,
            ) as isize);
            return true;
        }
        false
    }

    /// Add pc -> ... -> main() call path to the profile.
    pub unsafe fn add_path(
        this: *mut Self,
        timestamp: TimeTicks,
        path: *const ProfileStackTrace,
        src_pos: LineAndColumn,
        update_stats: bool,
        sampling_interval: TimeDelta,
        state_tag: StateTag,
        embedder_state_tag: EmbedderStateTag,
        trace_id: optional<usize>,
        sample_context: *mut rt::c_void,
    ) {
        if !Self::check_subsample(this, sampling_interval) {
            return;
        }
        let top_frame_node = ProfileTree::add_path_from_end_profile_stack_trace(
            &raw mut (*this).top_down,
            path,
            src_pos,
            update_stats,
            CpuProfilingOptions::mode(&raw const (*this).options),
        );
        let is_buffer_full = CpuProfilingOptions::max_samples(&raw const (*this).options)
            != CpuProfilingOptions::NO_SAMPLE_LIMIT
            && deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples)
                >= CpuProfilingOptions::max_samples(&raw const (*this).options) as usize;
        let should_record_sample = !timestamp.base.is_null()
            && ge(timestamp.base.cmp((*this).start_time.base), CmpUnspecifiedParam { _empty: 0 })
            && !is_buffer_full;
        if should_record_sample {
            deque::<CpuProfileSampleInfo>::push_back_move_2::<9>(
                &raw mut (*this).samples,
                &mut CpuProfileSampleInfo {
                    node: top_frame_node,
                    timestamp,
                    line_and_column: src_pos,
                    state_tag,
                    embedder_state_tag,
                    trace_id,
                    sample_context,
                },
            );
        } else if is_buffer_full
            && !eq_unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>(
                (*this).delegate,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            rt::scoped!(
                shared_ptr<TaskRunner>,
                task_runner = Platform::get_foreground_task_runner(
                    V8::get_current_platform(),
                    CpuProfiler::isolate((*this).profiler) as *mut v8_isolate::Isolate
                )
            );
            TaskRunner::post_task(
                task_runner.arrow(),
                unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                    unique_ptr<CpuProfileMaxSamplesCallbackTask, default_delete<CpuProfileMaxSamplesCallbackTask>>,
                    CpuProfileMaxSamplesCallbackTask,
                >(
                    &mut rt::scoped(make_unique_with_args_2::<
                        *mut unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
                        CpuProfileMaxSamplesCallbackTask,
                        unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
                    >(&raw mut (*this).delegate))
                    .0,
                ),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_80_VALUE.p() }),
            );
            // std::move ensures that the delegate will be null on the next sample,
            // so we don't post a task multiple times.
        }
        let samples_flush_count: i32 = 100;
        let nodes_flush_count: i32 = 10;
        if deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples).wrapping_sub((*this).streaming_next_sample)
            >= samples_flush_count as usize
            || ProfileTree::pending_nodes_count(&raw const (*this).top_down) >= nodes_flush_count as usize
        {
            Self::stream_pending_trace_events(this);
        }
    }
}

pub unsafe fn build_node_value(node: *const ProfileNode, value: *mut TracedValue) {
    let entry = ProfileNode::entry(node) as *const CodeEntry;
    TracedValue::begin_dictionary_with_name(value, c"callFrame".as_ptr());
    TracedValue::set_string_str(value, c"functionName".as_ptr(), CodeEntry::name(entry));
    if *CodeEntry::resource_name(entry) != 0 {
        TracedValue::set_string_str(value, c"url".as_ptr(), CodeEntry::resource_name(entry));
    }
    TracedValue::set_integer(value, c"scriptId".as_ptr(), CodeEntry::script_id(entry));
    if CodeEntry::line_and_column(entry).line != 0 {
        TracedValue::set_integer(value, c"lineNumber".as_ptr(), CodeEntry::line_and_column(entry).line.wrapping_sub(1));
    }
    if CodeEntry::line_and_column(entry).line != 0 {
        TracedValue::set_integer(
            value,
            c"columnNumber".as_ptr(),
            CodeEntry::line_and_column(entry).column.wrapping_sub(1),
        );
    }
    TracedValue::set_string_str(value, c"codeType".as_ptr(), CodeEntry::code_type_string(entry));
    TracedValue::end_dictionary(value);
    TracedValue::set_integer(value, c"id".as_ptr(), ProfileNode::id(node) as i32);
    if !ProfileNode::parent(node).is_null() {
        TracedValue::set_integer(value, c"parent".as_ptr(), ProfileNode::id(ProfileNode::parent(node)) as i32);
    }
    let deopt_reason = CodeEntry::bailout_reason(entry);
    if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason, c"no reason".as_ptr()) != 0 {
        TracedValue::set_string_str(value, c"deoptReason".as_ptr(), deopt_reason);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn stream_pending_trace_events(this: *mut Self) {
        let mut pending_nodes = rt::room!(vector<*const ProfileNode, allocator<*const ProfileNode>>);
        ProfileTree::take_pending_nodes(&raw mut pending_nodes, &raw mut (*this).top_down);
        let _pending_nodes = rt::guard(&raw mut pending_nodes);
        if vector::<*const ProfileNode, allocator<*const ProfileNode>>::empty(&raw const pending_nodes)
            && deque::<CpuProfileSampleInfo>::empty(&raw const (*this).samples)
        {
            return;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        if !vector::<*const ProfileNode, allocator<*const ProfileNode>>::empty(&raw const pending_nodes)
            || (*this).streaming_next_sample != deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples)
        {
            TracedValue::begin_dictionary_with_name(value.arrow(), c"cpuProfile".as_ptr());
            if !vector::<*const ProfileNode, allocator<*const ProfileNode>>::empty(&raw const pending_nodes) {
                TracedValue::begin_array_with_name(value.arrow(), c"nodes".as_ptr());
                for node in rt::values(
                    vector::<*const ProfileNode, allocator<*const ProfileNode>>::begin_mut(&raw mut pending_nodes).__i,
                    vector::<*const ProfileNode, allocator<*const ProfileNode>>::end_mut(&raw mut pending_nodes).__i,
                ) {
                    TracedValue::begin_dictionary(value.arrow());
                    build_node_value(node, value.get());
                    TracedValue::end_dictionary(value.arrow());
                }
                TracedValue::end_array(value.arrow());
            }
            if (*this).streaming_next_sample != deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                TracedValue::begin_array_with_name(value.arrow(), c"samples".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        ProfileNode::id(
                            (*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i)).node,
                        ) as i32,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
                TracedValue::begin_dictionary_with_name(value.arrow(), c"trace_ids".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                    'next: {
                        if !(*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i))
                            .trace_id
                            .base
                            .base
                            .base
                            .base
                            .base
                            .has_value()
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t, string);
                            TracedValue::set_unsigned_integer(
                                value.arrow(),
                                string::c_str({
                                    to_string_usize(
                                        t.p(),
                                        *optional::<usize>::value(
                                            &raw const (*deque::<CpuProfileSampleInfo>::index_mut::<9>(
                                                &raw mut (*this).samples,
                                                i,
                                            ))
                                            .trace_id,
                                        ),
                                    );
                                    t.live()
                                }),
                                ProfileNode::id(
                                    (*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i)).node,
                                ) as usize,
                            );
                        }
                    }
                    i += 1;
                }
                TracedValue::end_dictionary(value.arrow());
            }
            TracedValue::end_dictionary(value.arrow());
        }
        if (*this).streaming_next_sample != deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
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
            TracedValue::begin_array_with_name(value.arrow(), c"timeDeltas".as_ptr());
            let mut last_timestamp: TimeTicks = if (*this).streaming_next_sample != 0 {
                (*deque::<CpuProfileSampleInfo>::index_mut::<9>(
                    &raw mut (*this).samples,
                    (*this).streaming_next_sample.wrapping_sub(1),
                ))
                .timestamp
            } else {
                Self::start_time(this)
            };
            let mut i = (*this).streaming_next_sample;
            while i < deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                TracedValue::append_integer(
                    value.arrow(),
                    TimeDelta::in_microseconds(
                        &(*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i))
                            .timestamp
                            .base
                            .sub(last_timestamp),
                    ) as i32,
                );
                last_timestamp =
                    (*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i)).timestamp;
                i += 1;
            }
            TracedValue::end_array(value.arrow());
            let has_non_zero_lines = any_of_sample_info(
                deque::<CpuProfileSampleInfo>::begin_mut::<9>(&raw mut (*this).samples)
                    .add::<9>((*this).streaming_next_sample as isize),
                deque::<CpuProfileSampleInfo>::end_mut::<9>(&raw mut (*this).samples),
                |sample: *const CpuProfileSampleInfo| (*sample).line_and_column.line != 0,
            );
            if has_non_zero_lines {
                TracedValue::begin_array_with_name(value.arrow(), c"lines".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        (*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i))
                            .line_and_column
                            .line,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
                TracedValue::begin_array_with_name(value.arrow(), c"columns".as_ptr());
                let mut i = (*this).streaming_next_sample;
                while i < deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples) {
                    TracedValue::append_integer(
                        value.arrow(),
                        (*deque::<CpuProfileSampleInfo>::index_mut::<9>(&raw mut (*this).samples, i))
                            .line_and_column
                            .column,
                    );
                    i += 1;
                }
                TracedValue::end_array(value.arrow());
            }
            (*this).streaming_next_sample = deque::<CpuProfileSampleInfo>::size(&raw const (*this).samples);
        }
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC802.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC802.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC802: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
impl CpuProfile {
    pub unsafe fn finish_profile(this: *mut Self) {
        (*this).end_time = TimeTicks::now();
        // Stop tracking context movements after profiling stops.
        ContextFilter::set_native_context_address(&raw mut (*this).context_filter, NULL_ADDRESS);
        Self::stream_pending_trace_events(this);
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(
            value.arrow(),
            c"source".as_ptr(),
            to_string(CpuProfilingOptions::profile_source(&raw const (*this).options)),
        );
        // The endTime timestamp is not converted to Perfetto's clock domain and will
        // get out of sync with other timestamps Perfetto knows about, including the
        // automatic trace event "ts" timestamp. endTime is included for backward
        // compatibility with the tracing protocol: its presence in "data" is used by
        // devtools to identify the last ProfileChunk but the value of "ts" should be
        // used instead (it is recorded nearly immediately after).
        TracedValue::set_double(
            value.arrow(),
            c"endTime".as_ptr(),
            TimeDelta::in_microseconds(&(*this).end_time.base.since_origin()) as f64,
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC820.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC820.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id, &raw mut trace_event_flags);
            add_trace_event_with_arg1_name_traced_value(
                b'P' as i8,
                trace_event_unique_category_group_enabled,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                NO_ID,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC820: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn flatten_nodes_tree(
    node: *const CpuProfileNode,
    nodes: *mut vector<*const CpuProfileNode, allocator<*const CpuProfileNode>>,
) {
    vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::emplace_back_13(nodes, node);
    let children_count = CpuProfileNode::get_children_count(node);
    for i in 0..children_count {
        flatten_nodes_tree(CpuProfileNode::get_child(node, i), nodes);
    }
}

impl CpuProfileJSONSerializer {
    pub unsafe fn serialize(this: *mut Self, stream: *mut OutputStream) {
        (*this).writer = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()) as *mut OutputStreamWriter,
            OutputStreamWriter::new(stream),
        );
        Self::serialize_impl(this);
        if !(*this).writer.is_null() {
            OutputStreamWriter::destroy((*this).writer);
            rt::operator_delete((*this).writer as *mut rt::c_void);
        }
        (*this).writer = std::ptr::null_mut::<OutputStreamWriter>();
    }

    pub unsafe fn serialize_position_ticks(this: *mut Self, node: *const CpuProfileNode, line_count: i32) {
        rt::scoped!(vector<LineTick, allocator<LineTick>>, entries = vector::<LineTick, allocator<LineTick>>::with_n(line_count as usize));
        if CpuProfileNode::get_line_ticks(
            node,
            vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, 0),
            line_count as u32,
        ) {
            for i in 0..line_count {
                OutputStreamWriter::add_character((*this).writer, b'{' as i8);
                OutputStreamWriter::add_string((*this).writer, c"\"line\":".as_ptr());
                OutputStreamWriter::add_number::<i32>(
                    (*this).writer,
                    (*vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, i as usize)).line,
                );
                OutputStreamWriter::add_string((*this).writer, c",\"ticks\":".as_ptr());
                OutputStreamWriter::add_number::<u32>(
                    (*this).writer,
                    (*vector::<LineTick, allocator<LineTick>>::index_mut(&raw mut entries, i as usize)).hit_count,
                );
                OutputStreamWriter::add_character((*this).writer, b'}' as i8);
                if i != line_count - 1 {
                    OutputStreamWriter::add_character((*this).writer, b',' as i8);
                }
            }
        }
    }

    pub unsafe fn serialize_call_frame(this: *mut Self, node: *const CpuProfileNode) {
        OutputStreamWriter::add_string((*this).writer, c"\"functionName\":".as_ptr());
        OutputStreamWriter::add_json_escaped_string(
            (*this).writer,
            CpuProfileNode::get_function_name_str(node) as *const u8,
        );
        OutputStreamWriter::add_string((*this).writer, c",\"lineNumber\":".as_ptr());
        OutputStreamWriter::add_number::<i32>((*this).writer, CpuProfileNode::get_line_number(node).wrapping_sub(1));
        OutputStreamWriter::add_string((*this).writer, c",\"columnNumber\":".as_ptr());
        OutputStreamWriter::add_number::<i32>((*this).writer, CpuProfileNode::get_column_number(node).wrapping_sub(1));
        OutputStreamWriter::add_string((*this).writer, c",\"scriptId\":".as_ptr());
        OutputStreamWriter::add_number::<i32>((*this).writer, CpuProfileNode::get_script_id(node));
        OutputStreamWriter::add_string((*this).writer, c",\"url\":".as_ptr());
        OutputStreamWriter::add_json_escaped_string(
            (*this).writer,
            CpuProfileNode::get_script_resource_name_str(node) as *const u8,
        );
    }

    pub unsafe fn serialize_children(this: *mut Self, node: *const CpuProfileNode, children_count: i32) {
        for i in 0..children_count {
            OutputStreamWriter::add_number::<u32>(
                (*this).writer,
                CpuProfileNode::get_node_id(CpuProfileNode::get_child(node, i)),
            );
            if i != children_count - 1 {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
        }
    }

    pub unsafe fn serialize_node(this: *mut Self, node: *const CpuProfileNode) {
        OutputStreamWriter::add_character((*this).writer, b'{' as i8);
        OutputStreamWriter::add_string((*this).writer, c"\"id\":".as_ptr());
        OutputStreamWriter::add_number::<u32>((*this).writer, CpuProfileNode::get_node_id(node));
        OutputStreamWriter::add_string((*this).writer, c",\"hitCount\":".as_ptr());
        OutputStreamWriter::add_number::<u32>((*this).writer, CpuProfileNode::get_hit_count(node));
        OutputStreamWriter::add_string((*this).writer, c",\"callFrame\":{".as_ptr());
        Self::serialize_call_frame(this, node);
        OutputStreamWriter::add_character((*this).writer, b'}' as i8);
        let children_count = CpuProfileNode::get_children_count(node);
        if children_count != 0 {
            OutputStreamWriter::add_string((*this).writer, c",\"children\":[".as_ptr());
            Self::serialize_children(this, node, children_count);
            OutputStreamWriter::add_character((*this).writer, b']' as i8);
        }
        let deopt_reason = CpuProfileNode::get_bailout_reason(node);
        if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason, c"no reason".as_ptr()) != 0 {
            OutputStreamWriter::add_string((*this).writer, c",\"deoptReason\":".as_ptr());
            OutputStreamWriter::add_json_escaped_string((*this).writer, deopt_reason as *const u8);
        }
        let line_count = CpuProfileNode::get_hit_line_count(node);
        if line_count != 0 {
            OutputStreamWriter::add_string((*this).writer, c",\"positionTicks\":[".as_ptr());
            Self::serialize_position_ticks(this, node, line_count as i32);
            OutputStreamWriter::add_character((*this).writer, b']' as i8);
        }
        OutputStreamWriter::add_character((*this).writer, b'}' as i8);
    }

    pub unsafe fn serialize_nodes(this: *mut Self) {
        rt::scoped!(
            vector<*const CpuProfileNode, allocator<*const CpuProfileNode>>,
            nodes = vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::new()
        );
        flatten_nodes_tree(
            ProfileTree::root(CpuProfile::top_down((*this).profile)) as *const CpuProfileNode,
            &raw mut nodes,
        );
        let mut i: usize = 0;
        while i < vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::size(&raw const nodes) {
            Self::serialize_node(
                this,
                *vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::at_mut(&raw mut nodes, i),
            );
            if OutputStreamWriter::aborted((*this).writer) {
                return;
            }
            if i != vector::<*const CpuProfileNode, allocator<*const CpuProfileNode>>::size(&raw const nodes)
                .wrapping_sub(1)
            {
                OutputStreamWriter::add_character((*this).writer, b',' as i8);
            }
            i += 1;
        }
    }

    pub unsafe fn serialize_time_deltas(this: *mut Self) {
        let count = CpuProfile::samples_count((*this).profile);
        let mut last_time =
            TimeDelta::in_microseconds(&CpuProfile::start_time((*this).profile).base.since_origin()) as usize;
        for i in 0..count {
            let ts =
                TimeDelta::in_microseconds(&(*CpuProfile::sample((*this).profile, i)).timestamp.base.since_origin())
                    as usize;
            OutputStreamWriter::add_number::<i32>((*this).writer, ts.wrapping_sub(last_time) as i32);
            if i != count - 1 {
                OutputStreamWriter::add_string((*this).writer, c",".as_ptr());
            }
            last_time = ts;
        }
    }

    pub unsafe fn serialize_samples(this: *mut Self) {
        let count = CpuProfile::samples_count((*this).profile);
        for i in 0..count {
            OutputStreamWriter::add_number::<u32>(
                (*this).writer,
                ProfileNode::id((*CpuProfile::sample((*this).profile, i)).node),
            );
            if i != count - 1 {
                OutputStreamWriter::add_string((*this).writer, c",".as_ptr());
            }
        }
    }

    pub unsafe fn serialize_impl(this: *mut Self) {
        OutputStreamWriter::add_character((*this).writer, b'{' as i8);
        OutputStreamWriter::add_string((*this).writer, c"\"nodes\":[".as_ptr());
        Self::serialize_nodes(this);
        OutputStreamWriter::add_string((*this).writer, c"]".as_ptr());
        OutputStreamWriter::add_string((*this).writer, c",\"startTime\":".as_ptr());
        OutputStreamWriter::add_number::<u32>(
            (*this).writer,
            TimeDelta::in_microseconds(&CpuProfile::start_time((*this).profile).base.since_origin()) as u32,
        );
        OutputStreamWriter::add_string((*this).writer, c",\"endTime\":".as_ptr());
        OutputStreamWriter::add_number::<u32>(
            (*this).writer,
            TimeDelta::in_microseconds(&CpuProfile::end_time((*this).profile).base.since_origin()) as u32,
        );
        OutputStreamWriter::add_string((*this).writer, c",\"samples\":[".as_ptr());
        Self::serialize_samples(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_character((*this).writer, b']' as i8);
        OutputStreamWriter::add_string((*this).writer, c",\"timeDeltas\":[".as_ptr());
        Self::serialize_time_deltas(this);
        if OutputStreamWriter::aborted((*this).writer) {
            return;
        }
        OutputStreamWriter::add_string((*this).writer, c"]".as_ptr());
        OutputStreamWriter::add_character((*this).writer, b'}' as i8);
        OutputStreamWriter::finalize((*this).writer);
    }
}

impl CpuProfile {
    pub unsafe fn print(this: *const Self) {
        OS::print(c"[Top down]:\n".as_ptr(), rt::va!());
        ProfileTree::print(&raw const (*this).top_down);
        ProfilerStats::print(ProfilerStats::instance());
        ProfilerStats::clear(ProfilerStats::instance());
    }
}

impl CodeEntryStorage {
    pub unsafe fn add_ref(this: *mut Self, entry: *mut CodeEntry) {
        if CodeEntry::is_ref_counted(entry) {
            CodeEntry::add_ref(entry);
        }
    }

    pub unsafe fn dec_ref(this: *mut Self, entry: *mut CodeEntry) {
        if CodeEntry::is_ref_counted(entry) && CodeEntry::dec_ref(entry) == 0 {
            if (*entry).rare_data.to_bool() {
                let range = &raw mut (*(*entry).rare_data.arrow()).inline_entries;
                let mut begin = UnorderedSetCodeEntryEquals::begin_mut(range);
                let end = UnorderedSetCodeEntryEquals::end_mut(range);
                while ne_hash_const_iterator::<*mut CodeEntry, *mut CodeEntry>(begin, end) {
                    let inline_entry = *begin.deref();
                    Self::dec_ref(this, inline_entry);
                    __hash_const_iterator::<*mut __hash_node<*mut CodeEntry, *mut CodeEntry>>::inc(&raw mut begin);
                }
            }
            CodeEntry::release_strings(entry, &raw mut (*this).function_and_resource_names);
            if !entry.is_null() {
                CodeEntry::destroy(entry);
                rt::operator_delete(entry as *mut rt::c_void);
            }
        }
    }
}

impl InstructionStreamMap {
    pub unsafe fn construct(this: *mut Self, storage: *mut CodeEntryStorage) {
        MultimapCodeEntryMapInfo::construct(&raw mut (*this).code_map);
        (*this).code_entries = storage;
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        MultimapCodeEntryMapInfo::destroy_2(&raw mut (*this).code_map);
    }

    pub unsafe fn clear(this: *mut Self) {
        let mut begin = MultimapCodeEntryMapInfo::begin_mut(&raw mut (*this).code_map);
        let end = MultimapCodeEntryMapInfo::end_mut(&raw mut (*this).code_map);
        while ne::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(begin, end) {
            let slot = MapIteratorCodeEntryMapInfo::deref(&raw const begin);
            let entry = (*slot).second.entry;
            if !entry.is_null() {
                CodeEntryStorage::dec_ref((*this).code_entries, entry);
            } else {
                // We expect all entries in the code mapping to contain a CodeEntry.
                unreachable!();
            }
            MapIteratorCodeEntryMapInfo::inc(&raw mut begin);
        }
        MultimapCodeEntryMapInfo::clear(&raw mut (*this).code_map);
    }

    /// Adds the given CodeEntry to the InstructionStreamMap. The
    /// InstructionStreamMap takes ownership of the CodeEntry.
    pub unsafe fn add_code(this: *mut Self, addr: usize, entry: *mut CodeEntry, size: u32) {
        MultimapCodeEntryMapInfo::emplace::<usize, CodeEntryMapInfo, CodeEntryMapInfo>(
            &raw mut (*this).code_map,
            addr,
            CodeEntryMapInfo { entry, size },
        );
        CodeEntry::set_instruction_start(entry, addr);
    }

    /// Attempts to remove the given CodeEntry from the InstructionStreamMap.
    /// Returns true iff the entry was found and removed.
    pub unsafe fn remove_code(this: *mut Self, entry: *mut CodeEntry) -> bool {
        let range =
            MultimapCodeEntryMapInfo::equal_range(&raw mut (*this).code_map, &CodeEntry::instruction_start(entry));
        let mut i = range.first;
        while ne::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(i, range.second) {
            if (*MapIteratorCodeEntryMapInfo::arrow(&raw const i)).second.entry == entry {
                CodeEntryStorage::dec_ref((*this).code_entries, entry);
                MultimapCodeEntryMapInfo::erase::<allocator<TreeNodeCodeEntryMapInfo>>(&raw mut (*this).code_map, i);
                return true;
            }
            MapIteratorCodeEntryMapInfo::inc(&raw mut i);
        }
        false
    }

    pub unsafe fn clear_codes_in_range(this: *mut Self, start: usize, end: usize) {
        let mut left = MultimapCodeEntryMapInfo::upper_bound(&raw mut (*this).code_map, &raw const start);
        if ne::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(
            left,
            MultimapCodeEntryMapInfo::begin_mut(&raw mut (*this).code_map),
        ) {
            MapIteratorCodeEntryMapInfo::dec(&raw mut left);
            if (*MapIteratorCodeEntryMapInfo::arrow(&raw const left))
                .first
                .wrapping_add((*MapIteratorCodeEntryMapInfo::arrow(&raw const left)).second.size as usize)
                <= start
            {
                MapIteratorCodeEntryMapInfo::inc(&raw mut left);
            }
        }
        let mut right = left;
        while ne::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(
            right,
            MultimapCodeEntryMapInfo::end_mut(&raw mut (*this).code_map),
        ) && (*MapIteratorCodeEntryMapInfo::arrow(&raw const right)).first < end
        {
            CodeEntryStorage::dec_ref(
                (*this).code_entries,
                (*MapIteratorCodeEntryMapInfo::arrow(&raw const right)).second.entry,
            );
            MapIteratorCodeEntryMapInfo::inc(&raw mut right);
        }
        MultimapCodeEntryMapInfo::erase_usize(
            &raw mut (*this).code_map,
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(left),
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(right),
        );
    }

    pub unsafe fn find_entry(this: *mut Self, addr: usize, out_instruction_start: *mut usize) -> *mut CodeEntry {
        // Note that an address may correspond to multiple CodeEntry objects. An
        // arbitrary selection is made (as per multimap spec) in the event of a
        // collision.
        let mut it = MultimapCodeEntryMapInfo::upper_bound(&raw mut (*this).code_map, &raw const addr);
        if map::eq::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(
            it,
            MultimapCodeEntryMapInfo::begin_mut(&raw mut (*this).code_map),
        ) {
            return std::ptr::null_mut::<CodeEntry>();
        }
        MapIteratorCodeEntryMapInfo::dec(&raw mut it);
        let start_address = (*MapIteratorCodeEntryMapInfo::arrow(&raw const it)).first;
        let end_address =
            start_address.wrapping_add((*MapIteratorCodeEntryMapInfo::arrow(&raw const it)).second.size as usize);
        let ret_: *mut CodeEntry = if addr < end_address {
            (*MapIteratorCodeEntryMapInfo::arrow(&raw const it)).second.entry
        } else {
            std::ptr::null_mut::<CodeEntry>()
        };
        if !ret_.is_null() && !out_instruction_start.is_null() {
            *out_instruction_start = start_address;
        }
        ret_
    }

    pub unsafe fn move_code(this: *mut Self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let range = MultimapCodeEntryMapInfo::equal_range(&raw mut (*this).code_map, &raw const from);
        // Instead of iterating until |range.second|, iterate the number of elements.
        // This is because the |range.second| may no longer be the element past the
        // end of the equal elements range after insertions.
        let mut distance = distance_4::<
            MapIteratorCodeEntryMapInfo,
            __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>,
        >(range.first, range.second) as usize;
        let mut it = range.first;
        while {
            let v = distance;
            distance = v.wrapping_sub(1);
            v
        } != 0
        {
            let info = &raw mut (*MapIteratorCodeEntryMapInfo::arrow(&raw const it)).second;
            CodeEntry::set_instruction_start((*info).entry, to);
            MultimapCodeEntryMapInfo::emplace::<usize, CodeEntryMapInfo, *mut CodeEntryMapInfo>(
                &raw mut (*this).code_map,
                to,
                *info,
            );
            MapIteratorCodeEntryMapInfo::post_inc(&raw mut it, 0);
        }
        MultimapCodeEntryMapInfo::erase_usize(
            &raw mut (*this).code_map,
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(range.first),
            MapConstIteratorCodeEntryMapInfo::from___value_type_tree_iterator(it),
        );
    }

    pub unsafe fn print(this: *mut Self) {
        let mut begin = MultimapCodeEntryMapInfo::begin_mut(&raw mut (*this).code_map);
        let end = MultimapCodeEntryMapInfo::end_mut(&raw mut (*this).code_map);
        while ne::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(begin, end) {
            let pair = MapIteratorCodeEntryMapInfo::deref(&raw const begin) as *const pair<usize, CodeEntryMapInfo>;
            OS::print(
                c"%p %5d %s\n".as_ptr(),
                rt::va!((*pair).first as *mut rt::c_void, (*pair).second.size, CodeEntry::name((*pair).second.entry)),
            );
            MapIteratorCodeEntryMapInfo::inc(&raw mut begin);
        }
    }

    pub unsafe fn get_estimated_memory_usage(this: *const Self) -> usize {
        let mut map_size: usize = 0;
        let mut begin = MultimapCodeEntryMapInfo::begin(&raw const (*this).code_map);
        let end = MultimapCodeEntryMapInfo::end(&raw const (*this).code_map);
        while ne_tree_const_iterator::<usize, CodeEntryMapInfo, TreeNodeCodeEntryMapInfo>(begin, end) {
            let pair = MapConstIteratorCodeEntryMapInfo::deref(&raw const begin);
            map_size = map_size.wrapping_add(
                (size_of::<usize>() + size_of::<CodeEntryMapInfo>())
                    .wrapping_add(CodeEntry::estimated_size((*pair).second.entry)),
            );
            MapConstIteratorCodeEntryMapInfo::inc(&raw mut begin);
        }
        size_of::<Self>().wrapping_add(map_size)
    }
}

impl CpuProfilesCollection {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        StringsStorage::construct(&raw mut (*this).resource_names, V8_FLAGS.heap_snapshot_string_limit.value());
        (*this).finished_profiles = VectorCpuProfile::new();
        (*this).profiler = std::ptr::null_mut::<CpuProfiler>();
        (*this).current_profiles = VectorCpuProfile::new();
        (*this).current_profiles_mutex = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::construct(&raw mut (*this).current_profiles_mutex);
        (*this).isolate = isolate;
    }

    /// This Method is only visible for testing
    pub unsafe fn start_profiling_for_testing(this: *mut Self, id: u32) -> CpuProfilingResult {
        rt::temp!(t, CpuProfilingOptions);
        CpuProfilingOptions::construct(
            t.p(),
            CpuProfilingMode::LeafNodeLineNumbers,
            CpuProfilingOptions::NO_SAMPLE_LIMIT,
            0,
            MaybeLocal::<Context>::new(),
            CpuProfileSource::Unspecified,
        );
        Self::start_profiling_u32(
            this,
            id,
            std::ptr::null::<i8>(),
            t.live(),
            unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                std::ptr::null_mut::<rt::c_void>(),
            ),
        )
    }

    pub unsafe fn start_profiling(
        this: *mut Self,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t, CpuProfilingOptions);
            Self::start_profiling_u32(
                this,
                AtomicBaseTrue::<u32>::inc(LAST_ID.p() as *mut AtomicBaseTrue<u32>),
                title,
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            )
        }
    }

    pub unsafe fn start_profiling_u32(
        this: *mut Self,
        id: u32,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        if VectorCpuProfile::size(&raw const (*this).current_profiles) as i32 >= Self::MAX_SIMULTANEOUS_PROFILES {
            return CpuProfilingResult { id: 0, status: CpuProfilingStatus::ErrorTooManyProfilers };
        }
        for profile in rt::each(
            VectorCpuProfile::begin_mut(&raw mut (*this).current_profiles).__i,
            VectorCpuProfile::end_mut(&raw mut (*this).current_profiles).__i,
        ) {
            if (!CpuProfile::title((*profile).arrow()).is_null()
                && !title.is_null()
                && strcmp(CpuProfile::title((*profile).arrow()), title) == 0)
                || CpuProfile::id((*profile).arrow()) == id
            {
                // Ignore attempts to start profile with the same title or id
                // ... though return AlreadyStarted to force it collect a sample.
                return CpuProfilingResult {
                    id: CpuProfile::id((*profile).arrow()),
                    status: CpuProfilingStatus::AlreadyStarted,
                };
            }
        }
        let mut profile: *mut CpuProfile = {
            rt::temp!(t, CpuProfilingOptions);
            let p = rt::operator_new(size_of::<CpuProfile>()) as *mut CpuProfile;
            CpuProfile::construct(
                p,
                (*this).profiler,
                id,
                title,
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            );
            p
        };
        VectorCpuProfile::emplace_back_14::<CpuProfile, default_delete<CpuProfile>, (), ()>(
            &raw mut (*this).current_profiles,
            &raw mut profile,
        );
        CpuProfilingResult { id: CpuProfile::id(profile), status: CpuProfilingStatus::Started }
    }

    pub unsafe fn stop_profiling(this: *mut Self, id: u32) -> *mut CpuProfile {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        let mut profile: *mut CpuProfile = std::ptr::null_mut::<CpuProfile>();
        let it = find_if_cpu_profile_reverse_iterator(
            VectorCpuProfile::rbegin_mut(&raw mut (*this).current_profiles),
            VectorCpuProfile::rend_mut(&raw mut (*this).current_profiles),
            move |p: unique_ptr<CpuProfile, default_delete<CpuProfile>>| id == CpuProfile::id(p.arrow()),
        );
        if ne_wrap_iter::<*mut unique_ptr<CpuProfile, default_delete<CpuProfile>>>(
            it,
            VectorCpuProfile::rend_mut(&raw mut (*this).current_profiles),
        ) {
            CpuProfile::finish_profile((*it.deref()).arrow());
            profile = (*it.arrow()).get();
            VectorCpuProfile::push_back(&raw mut (*this).finished_profiles, it.deref());
            // Convert reverse iterator to matching forward iterator.
            VectorCpuProfile::erase_unique_ptr(
                &raw mut (*this).current_profiles,
                __wrap_iter::<*const unique_ptr<CpuProfile, default_delete<CpuProfile>>>::from_ptr(*__wrap_iter::<
                    *mut unique_ptr<CpuProfile, default_delete<CpuProfile>>,
                >::dec(
                    &mut it.base()
                )),
            );
        }
        profile
    }

    pub unsafe fn lookup(this: *mut Self, title: *const i8) -> *mut CpuProfile {
        if title.is_null() {
            return std::ptr::null_mut::<CpuProfile>();
        }
        // http://crbug/51594, edge case console.profile may provide an empty title
        // and must not crash
        let empty_title = *title.add(0) == 0;
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        let it = find_if_cpu_profile_reverse_iterator_2(
            VectorCpuProfile::rbegin_mut(&raw mut (*this).current_profiles),
            VectorCpuProfile::rend_mut(&raw mut (*this).current_profiles),
            move |p: *const unique_ptr<CpuProfile, default_delete<CpuProfile>>| {
                empty_title
                    || (!CpuProfile::title((*p).arrow()).is_null()
                        && strcmp(CpuProfile::title((*p).arrow()), title) == 0)
            },
        );
        if ne_wrap_iter::<*mut unique_ptr<CpuProfile, default_delete<CpuProfile>>>(
            it,
            VectorCpuProfile::rend_mut(&raw mut (*this).current_profiles),
        ) {
            return (*it.arrow()).get();
        }
        std::ptr::null_mut::<CpuProfile>()
    }

    pub unsafe fn is_last_profile_left(this: *mut Self, id: u32) -> bool {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        if VectorCpuProfile::size(&raw const (*this).current_profiles) != 1 {
            return false;
        }
        id == CpuProfile::id((*VectorCpuProfile::index_mut(&raw mut (*this).current_profiles, 0)).arrow())
    }

    pub unsafe fn remove_profile(this: *mut Self, profile: *mut CpuProfile) {
        // Called from VM thread for a completed profile.
        let pos = find_if_cpu_profile(
            VectorCpuProfile::begin_mut(&raw mut (*this).finished_profiles),
            VectorCpuProfile::end_mut(&raw mut (*this).finished_profiles),
            move |finished_profile: unique_ptr<CpuProfile, default_delete<CpuProfile>>| {
                finished_profile.get() == profile
            },
        );
        VectorCpuProfile::erase_unique_ptr(
            &raw mut (*this).finished_profiles,
            __wrap_iter::<*const unique_ptr<CpuProfile, default_delete<CpuProfile>>>::from_ptr(pos),
        );
    }
}

pub unsafe fn greatest_common_divisor(a: isize, b: isize) -> isize {
    if b != 0 { greatest_common_divisor(b, rt::rem(a, b)) } else { a }
}

impl CpuProfilesCollection {
    /// Finds a common sampling interval dividing each CpuProfile's interval,
    /// rounded up to the nearest multiple of the CpuProfiler's sampling interval.
    /// Returns 0 if no profiles are attached.
    pub unsafe fn get_common_sampling_interval(this: *mut Self) -> TimeDelta {
        let base_sampling_interval_us = TimeDelta::in_microseconds(&CpuProfiler::sampling_interval((*this).profiler));
        if base_sampling_interval_us == 0 {
            return TimeDelta::new();
        }
        let mut interval_us: isize = 0;
        {
            let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
            for profile in rt::each(
                VectorCpuProfile::begin_mut(&raw mut (*this).current_profiles).__i,
                VectorCpuProfile::end_mut(&raw mut (*this).current_profiles).__i,
            ) {
                // Snap the profile's requested sampling interval to the next multiple of
                // the base sampling interval.
                let profile_interval_us: isize = rt::div(
                    CpuProfile::sampling_interval_us((*profile).arrow())
                        .wrapping_add(base_sampling_interval_us)
                        .wrapping_sub(1),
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
        this: *mut Self,
        timestamp: TimeTicks,
        path: *const ProfileStackTrace,
        src_pos: LineAndColumn,
        update_stats: bool,
        sampling_interval: TimeDelta,
        mut state: StateTag,
        embedder_state_tag: EmbedderStateTag,
        native_context_address: usize,
        embedder_native_context_address: usize,
        trace_id: optional<usize>,
        sample_context: *mut rt::c_void,
    ) {
        // As starting / stopping profiles is rare relatively to this
        // method, we don't bother minimizing the duration of lock holding,
        // e.g. copying contents of the list to a local vector.
        let empty_path = ProfileStackTrace::new();
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        for profile in rt::each(
            VectorCpuProfile::begin_mut(&raw mut (*this).current_profiles).__i,
            VectorCpuProfile::end_mut(&raw mut (*this).current_profiles).__i,
        ) {
            let context_filter = CpuProfile::context_filter((*profile).arrow());
            // If the context filter check failed, omit the contents of the stack.
            let accepts_context = (*context_filter).accept(native_context_address);
            let accepts_embedder_context = (*context_filter).accept(embedder_native_context_address);
            // if FilterContext is set, do not propagate StateTag if not accepted.
            // GC (and LOGGING when during GC) is the exception, because native context
            // address can be empty but we still want to know that this is GC.
            if !accepts_context && !matches!(state, StateTag::GC | StateTag::LOGGING) {
                state = StateTag::IDLE;
            }
            CpuProfile::add_path(
                (*profile).arrow(),
                timestamp,
                if accepts_context { path } else { &raw const empty_path },
                src_pos,
                update_stats,
                sampling_interval,
                state,
                if accepts_embedder_context { embedder_state_tag } else { EmbedderStateTag::EMPTY },
                trace_id,
                sample_context,
            );
        }
    }

    /// Called from profile generator thread.
    pub unsafe fn update_native_context_address_for_current_profiles(this: *mut Self, from: usize, to: usize) {
        let _profiles_guard = rt::scoped(RecursiveMutexGuard::new(&raw mut (*this).current_profiles_mutex));
        for profile in rt::each(
            VectorCpuProfile::begin_mut(&raw mut (*this).current_profiles).__i,
            VectorCpuProfile::end_mut(&raw mut (*this).current_profiles).__i,
        ) {
            ContextFilter::on_move_event(CpuProfile::context_filter((*profile).arrow()), from, to);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/profile_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
