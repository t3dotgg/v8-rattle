// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profile-generator-inl.h, src/profiler/profile-generator.cc, src/profiler/profile-generator.h

use crate::builtin_definitions::builtin;
use crate::imports::strcmp;
use crate::include::v8_context::Context;
use crate::include::v8_embedder_state_scope::{EmbedderStateTag, embedder_state_tag};
use crate::include::v8_internal::{kHeapObjectTag, kNullAddress};
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::{Platform, Task, TaskRunner, TracingController_vtable};
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfileDeoptInfo, CpuProfileNode, CpuProfileNode_LineTick, CpuProfileNode_SourceType,
    CpuProfileSource, CpuProfilingMode, CpuProfilingOptions, CpuProfilingResult, DiscardedSamplesDelegate,
    DiscardedSamplesDelegate_vtable, OutputStream, cpu_profile_source, cpu_profiling_status, kCallerLineNumbers,
    kLeafNodeLineNumbers,
};
use crate::include::v8_script::UnboundScript;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{GC, IDLE, LOGGING, StateTag};
use crate::lib::__algorithm::any_of::any_of_b8cf;
use crate::lib::__algorithm::find_if::{find_if_043f, find_if_123e, find_if_4f8f};
use crate::lib::__algorithm::lower_bound::lower_bound_7c2d;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__atomic::fence::atomic_thread_fence;
use crate::lib::__atomic::memory_order::memory_order_release;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143, op_ge_strong_ordering,
};
use crate::lib::__hash_table::{
    __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_8b50, __hash_const_iterator_f7d7,
    __hash_iterator, __hash_node_9a32, __hash_node_e6e8,
};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_0369b;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, __Cr_op_ne_T_T_222_92fb3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_Task_abff1, op_eq, unique_ptr_CpuProfile,
    unique_ptr_DiscardedSamplesDelegate, unique_ptr_RareData, unique_ptr_SourcePositionTable,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::{__tree_const_iterator_e979, __tree_iterator_8a06, __tree_node_b2bc};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    ProfileStackTrace, vector_CodeEntry_ptr, vector_CpuProfileDeoptFrame, vector_CpuProfileDeoptInfo, vector_LineTick,
    vector_Position, vector_ProfileNode_ptr, vector_SourcePositionTuple, vector_const_CpuProfileNode_ptr,
    vector_const_ProfileNode_ptr, vector_unique_ptr_CpuProfile,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::map::{
    __Cr_op_eq_T_T_414b9, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    multimap_usize_CodeEntryMapInfo,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_f59e3, source_location};
use crate::lib::string::string;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_9ed4,
    unordered_map_i32_ProfileStackTrace, unordered_map_pair_i32_i32_i32_f161,
};
use crate::lib::unordered_set::unordered_set_CodeEntry_ptr_Hasher_Equals;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::bit_field::{
    BitField_Builtin_8_20, BitField_CodeKind_0_4, BitField_CodeType_29_2, BitField_bool_28_1, BitField_bool_31_1,
    base_kShift_185f4, base_kShift_20d63, base_kShift_445f6, base_kShift_b0fcb, base_kShift_c1c55,
};
use crate::src::base::hashing::Hasher;
use crate::src::base::iterator::base_Reversed_T_104_62a3b;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, RecursiveMutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::{GetBailoutReason, bailout_reason};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::kNoDeoptimizationId;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_e2b0;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::init::v8::V8;
use crate::src::logging::code_events::{LogEventListener_CodeTag, log_event_listener_code_tag};
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::heap_object::IsScript_Tagged_HeapObject;
use crate::src::objects::name::Name;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::profiler::output_stream_writer::OutputStreamWriter;
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::tracing::trace_event::{
    AddTraceEvent_unique_ptr_TracedValue, TraceEventHelper, TraceID,
    kEnabledForEventCallback_CategoryGroupEnabledFlags, kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::tracing::traced_value::TracedValue;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl CodeEntry {
    // Include the non-inl header before the rest of the headers.

    /// CodeEntry may reference strings (|name|, |resource_name|) managed by a
    /// StringsStorage instance. These must be freed via ReleaseStrings.
    #[inline]
    pub unsafe fn new(
        tag: LogEventListener_CodeTag,
        name: *const i8,
        resource_name: *const i8,
        line_and_column: LineAndColumn,
        mut line_info: unique_ptr_SourcePositionTable,
        is_shared_cross_origin: bool,
        code_type: CodeEntry_CodeType,
    ) -> Self {
        let _line_info = rt::guard(&raw mut line_info);
        Self {
            bit_field_: BitField_CodeKind_0_4::base_encode_T_32665::<{ base_kShift_185f4 }>(tag)
                | BitField_Builtin_8_20::base_encode_T_645d9::<{ base_kShift_20d63 }>(builtin::Illegal)
                | BitField_CodeType_29_2::base_encode_T_645d9::<{ base_kShift_445f6 }>(code_type)
                | BitField_bool_31_1::base_encode_bool_2f93b::<{ base_kShift_b0fcb }>(is_shared_cross_origin),
            ref_count_: __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0),
            name_: name,
            resource_name_: resource_name,
            line_and_column_: line_and_column,
            script_id_: UnboundScript::kNoScriptId,
            position_: 0,
            line_info_: unique_ptr_SourcePositionTable::new(&raw mut line_info),
            rare_data_: unique_ptr_RareData::new_157(),
            instruction_start_: kNullAddress,
            heap_object_location_: std::ptr::null_mut::<usize>(),
        }
    }
}

impl ProfileNode {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        tree: *mut ProfileTree,
        entry: *mut CodeEntry,
        parent: *mut Self,
        line_and_column: LineAndColumn,
    ) {
        (*this).tree_ = tree;
        (*this).entry_ = entry;
        (*this).self_ticks_ = 0;
        (*this).children_ = unordered_map_9ed4::new();
        (*this).line_and_column_ = line_and_column;
        (*this).children_list_ = vector_ProfileNode_ptr::new();
        (*this).parent_ = parent;
        (*this).id_ = ProfileTree::next_node_id(tree);
        (*this).line_and_column_ticks_ = unordered_map_pair_i32_i32_i32_f161::new();
        (*this).deopt_infos_ = vector_CpuProfileDeoptInfo::new();
        ProfileTree::EnqueueNode((*this).tree_, this);
        if !ProfileTree::code_entries((*this).tree_).is_null() {
            CodeEntryStorage::AddRef(ProfileTree::code_entries((*this).tree_), (*this).entry_);
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { ProfileTree::isolate((*this).tree_) }
}

impl SourcePositionTable {
    pub unsafe fn SetPosition(this: *mut Self, pc_offset: i32, pos: LineAndColumn, inlining_id: i32) {
        // It's possible that we map multiple source positions to a pc_offset in
        // optimized code. Usually these map to the same line, so there is no
        // difference here as we only store line number and not line/col in the form
        // of a script offset. Ignore any subsequent sets to the same offset.
        if !vector_SourcePositionTuple::empty(&raw const (*this).pc_offsets_to_lines_)
            && (*vector_SourcePositionTuple::back(&raw mut (*this).pc_offsets_to_lines_)).pc_offset == pc_offset
        {
            return;
        }
        // Check that we are inserting in ascending order, so that the vector remains
        // sorted.
        if vector_SourcePositionTuple::empty(&raw const (*this).pc_offsets_to_lines_)
            || (*vector_SourcePositionTuple::back(&raw mut (*this).pc_offsets_to_lines_)).line_number != pos.line
            || (*vector_SourcePositionTuple::back(&raw mut (*this).pc_offsets_to_lines_)).column_number != pos.column
            || (*vector_SourcePositionTuple::back(&raw mut (*this).pc_offsets_to_lines_)).inlining_id != inlining_id
        {
            vector_SourcePositionTuple::__Cr_push_back_T_780bf(
                &raw mut (*this).pc_offsets_to_lines_,
                SourcePositionTable_SourcePositionTuple {
                    pc_offset,
                    line_number: pos.line,
                    column_number: pos.column,
                    inlining_id,
                },
            );
        }
    }

    pub unsafe fn GetSourceLineNumber(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::GetTuple(this, pc_offset)).line_number
    }

    pub unsafe fn GetSourceColumnNumber(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::GetTuple(this, pc_offset)).column_number
    }

    pub unsafe fn GetSourceLineAndColumn(this: *const Self, pc_offset: i32) -> LineAndColumn {
        let tuple = Self::GetTuple(this, pc_offset);
        LineAndColumn { line: (*tuple).line_number, column: (*tuple).column_number }
    }

    pub unsafe fn GetInliningId(this: *const Self, pc_offset: i32) -> i32 {
        (*Self::GetTuple(this, pc_offset)).inlining_id
    }

    pub unsafe fn GetTuple(this: *const Self, pc_offset: i32) -> *const SourcePositionTable_SourcePositionTuple {
        if vector_SourcePositionTuple::empty(&raw const (*this).pc_offsets_to_lines_) {
            return SourcePositionTable_GetTuple_kEmptyTuple_.p();
        }
        let mut it = lower_bound_7c2d(
            vector_SourcePositionTuple::begin_const(&raw const (*this).pc_offsets_to_lines_),
            vector_SourcePositionTuple::end_const(&raw const (*this).pc_offsets_to_lines_),
            &SourcePositionTable_SourcePositionTuple {
                pc_offset,
                line_number: 0,
                column_number: 0,
                inlining_id: SourcePosition::kNotInlined,
            },
        );
        if !__Cr_op_eq_T_T_1f82b::<SourcePositionTable_SourcePositionTuple>(
            it,
            vector_SourcePositionTuple::begin_const(&raw const (*this).pc_offsets_to_lines_),
        ) {
            __wrap_iter::<*const SourcePositionTable_SourcePositionTuple>::__Cr_op_dec_48fad(&raw mut it);
        }
        it.op_deref()
    }
}

pub const SourcePositionTable_GetTuple_kEmptyTuple: SourcePositionTable_SourcePositionTuple =
    SourcePositionTable_SourcePositionTuple {
        pc_offset: -1,
        line_number: CpuProfileNode::kNoLineNumberInfo,
        column_number: CpuProfileNode::kNoColumnNumberInfo,
        inlining_id: SourcePosition::kNotInlined,
    };

pub static SourcePositionTable_GetTuple_kEmptyTuple_: rt::Const<SourcePositionTable_SourcePositionTuple> =
    rt::Const::new(SourcePositionTable_GetTuple_kEmptyTuple);

impl SourcePositionTable {
    pub unsafe fn Size(this: *const Self) -> usize {
        size_of::<Self>().wrapping_add(
            vector_SourcePositionTuple::capacity(&raw const (*this).pc_offsets_to_lines_)
                .wrapping_mul(size_of::<SourcePositionTable_SourcePositionTuple>()),
        )
    }

    pub unsafe fn print(this: *const Self) {
        OS::Print(c" - source position table at %p\n".as_ptr(), rt::va!(this));
        for pos_info in rt::each(
            vector_SourcePositionTuple::begin_const(&raw const (*this).pc_offsets_to_lines_).__i_,
            vector_SourcePositionTuple::end_const(&raw const (*this).pc_offsets_to_lines_).__i_,
        ) {
            OS::Print(
                c"    %d --> line_number: %d inlining_id: %d\n".as_ptr(),
                rt::va!((*pos_info).pc_offset, (*pos_info).line_number, (*pos_info).inlining_id),
            );
        }
    }
}

pub static CodeEntry_kEmptyResourceName: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static CodeEntry_kEmptyBailoutReason: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static CodeEntry_kNoDeoptReason: rt::Const<*const i8> = rt::Const::new(rt::EMPTY.as_ptr());

pub static CodeEntry_kProgramEntryName: rt::Const<*const i8> = rt::Const::new(c"(program)".as_ptr());

pub static CodeEntry_kIdleEntryName: rt::Const<*const i8> = rt::Const::new(c"(idle)".as_ptr());

pub static CodeEntry_kGarbageCollectorEntryName: rt::Const<*const i8> = rt::Const::new(c"(garbage collector)".as_ptr());

pub static CodeEntry_kUnresolvedFunctionName: rt::Const<*const i8> = rt::Const::new(c"(unresolved function)".as_ptr());

pub static CodeEntry_kRootEntryName: rt::Const<*const i8> = rt::Const::new(c"(root)".as_ptr());

impl CodeEntry {
    pub unsafe fn program_entry() -> *mut Self {
        if CodeEntry_program_entry_kProgramEntry_guard.begin() {
            LeakyObject::<Self, 80>::ctor_CodeTag_b1ff(
                CodeEntry_program_entry_kProgramEntry.p(),
                log_event_listener_code_tag::kFunction,
                *CodeEntry_kProgramEntryName.p(),
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut code_entry_code_type::OTHER,
            );
            CodeEntry_program_entry_kProgramEntry_guard.end();
        }
        LeakyObject::<Self, 80>::base_get_79fc9(CodeEntry_program_entry_kProgramEntry.p())
    }
}

pub static CodeEntry_program_entry_kProgramEntry: rt::Global<LeakyObject<CodeEntry, 80>> = rt::Global::zeroed();

pub static CodeEntry_program_entry_kProgramEntry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn idle_entry() -> *mut Self {
        if CodeEntry_idle_entry_kIdleEntry_guard.begin() {
            LeakyObject::<Self, 80>::ctor_CodeTag_b1ff(
                CodeEntry_idle_entry_kIdleEntry.p(),
                log_event_listener_code_tag::kFunction,
                *CodeEntry_kIdleEntryName.p(),
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut code_entry_code_type::OTHER,
            );
            CodeEntry_idle_entry_kIdleEntry_guard.end();
        }
        LeakyObject::<Self, 80>::base_get_79fc9(CodeEntry_idle_entry_kIdleEntry.p())
    }
}

pub static CodeEntry_idle_entry_kIdleEntry: rt::Global<LeakyObject<CodeEntry, 80>> = rt::Global::zeroed();

pub static CodeEntry_idle_entry_kIdleEntry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn gc_entry() -> *mut Self {
        if CodeEntry_gc_entry_kGcEntry_guard.begin() {
            LeakyObject::<Self, 80>::ctor_CodeTag_b1ff(
                CodeEntry_gc_entry_kGcEntry.p(),
                log_event_listener_code_tag::kBuiltin,
                *CodeEntry_kGarbageCollectorEntryName.p(),
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut code_entry_code_type::OTHER,
            );
            CodeEntry_gc_entry_kGcEntry_guard.end();
        }
        LeakyObject::<Self, 80>::base_get_79fc9(CodeEntry_gc_entry_kGcEntry.p())
    }
}

pub static CodeEntry_gc_entry_kGcEntry: rt::Global<LeakyObject<CodeEntry, 80>> = rt::Global::zeroed();

pub static CodeEntry_gc_entry_kGcEntry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn unresolved_entry() -> *mut Self {
        if CodeEntry_unresolved_entry_kUnresolvedEntry_guard.begin() {
            LeakyObject::<Self, 80>::ctor_CodeTag_b1ff(
                CodeEntry_unresolved_entry_kUnresolvedEntry.p(),
                log_event_listener_code_tag::kFunction,
                *CodeEntry_kUnresolvedFunctionName.p(),
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut code_entry_code_type::OTHER,
            );
            CodeEntry_unresolved_entry_kUnresolvedEntry_guard.end();
        }
        LeakyObject::<Self, 80>::base_get_79fc9(CodeEntry_unresolved_entry_kUnresolvedEntry.p())
    }
}

pub static CodeEntry_unresolved_entry_kUnresolvedEntry: rt::Global<LeakyObject<CodeEntry, 80>> = rt::Global::zeroed();

pub static CodeEntry_unresolved_entry_kUnresolvedEntry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn root_entry() -> *mut Self {
        if CodeEntry_root_entry_kRootEntry_guard.begin() {
            LeakyObject::<Self, 80>::ctor_CodeTag_b1ff(
                CodeEntry_root_entry_kRootEntry.p(),
                log_event_listener_code_tag::kFunction,
                *CodeEntry_kRootEntryName.p(),
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut false,
                &mut code_entry_code_type::OTHER,
            );
            CodeEntry_root_entry_kRootEntry_guard.end();
        }
        LeakyObject::<Self, 80>::base_get_79fc9(CodeEntry_root_entry_kRootEntry.p())
    }
}

pub static CodeEntry_root_entry_kRootEntry: rt::Global<LeakyObject<CodeEntry, 80>> = rt::Global::zeroed();

pub static CodeEntry_root_entry_kRootEntry_guard: rt::StaticGuard = rt::StaticGuard::new();

impl CodeEntry {
    pub unsafe fn GetHash(this: *const Self) -> usize {
        let mut hasher = Hasher::new();
        if (*this).script_id_ != UnboundScript::kNoScriptId {
            Hasher::Add_i32(&raw mut hasher, (*this).script_id_);
            Hasher::Add_i32(&raw mut hasher, (*this).position_);
        } else {
            Hasher::base_Add_T_128_02531::<i8>(&raw mut hasher, (*this).name_);
            Hasher::base_Add_T_128_02531::<i8>(&raw mut hasher, (*this).resource_name_);
            Hasher::Add_i32(&raw mut hasher, (*this).position_);
        }
        hasher.hash()
    }

    pub unsafe fn IsSameFunctionAs(this: *const Self, entry: *const Self) -> bool {
        if this == entry {
            return true;
        }
        if (*this).script_id_ != UnboundScript::kNoScriptId {
            return (*this).script_id_ == (*entry).script_id_ && (*this).position_ == (*entry).position_;
        }
        (*this).name_ == (*entry).name_
            && (*this).resource_name_ == (*entry).resource_name_
            && (*this).line_and_column_.line == (*entry).line_and_column_.line
            && (*this).line_and_column_.column == (*entry).line_and_column_.column
    }

    pub unsafe fn SetBuiltinId(this: *mut Self, id: Builtin) {
        (*this).bit_field_ = BitField_CodeKind_0_4::base_update_u32_T_a3d73::<
            { BitField_CodeKind_0_4::base_kMask_a36e6 },
            { base_kShift_185f4 },
        >((*this).bit_field_, log_event_listener_code_tag::kBuiltin);
        (*this).bit_field_ = BitField_Builtin_8_20::base_update_u32_T_5b0e5::<
            { BitField_Builtin_8_20::base_kMask_b185a },
            { base_kShift_20d63 },
        >((*this).bit_field_, id);
    }

    pub unsafe fn GetSourcePosition(this: *const Self, pc_offset: i32) -> LineAndColumn {
        if (*this).line_info_.to_bool() {
            return SourcePositionTable::GetSourceLineAndColumn((*this).line_info_.op_arrow(), pc_offset);
        }
        LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo }
    }

    pub unsafe fn SetInlineStacks(
        this: *mut Self,
        inline_entries: *mut unordered_set_CodeEntry_ptr_Hasher_Equals,
        inline_stacks: *mut unordered_map_i32_ProfileStackTrace,
    ) {
        unordered_set_CodeEntry_ptr_Hasher_Equals::op_assign_unordered_set_CodeEntry_ptr_Hasher_Equals_ref(
            &raw mut (*Self::EnsureRareData(this)).inline_entries_,
            inline_entries,
        );
        unordered_map_i32_ProfileStackTrace::op_assign_unordered_map_i32_ProfileStackTrace_ref(
            &raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_,
            inline_stacks,
        );
    }

    pub unsafe fn GetInlineStack(this: *const Self, pc_offset: i32) -> *const ProfileStackTrace {
        if !(*this).line_info_.to_bool() {
            return std::ptr::null::<ProfileStackTrace>();
        }
        let inlining_id = SourcePositionTable::GetInliningId((*this).line_info_.op_arrow(), pc_offset);
        if inlining_id == SourcePosition::kNotInlined {
            return std::ptr::null::<ProfileStackTrace>();
        }
        let it = unordered_map_i32_ProfileStackTrace::__Cr_find_i32_ref_9cb8f(
            &raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_,
            &raw const inlining_id,
        );
        if !__Cr_op_eq_T_T_95895::<i32, ProfileStackTrace>(
            it,
            unordered_map_i32_ProfileStackTrace::end(&raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_),
        ) {
            &raw mut (*it.op_arrow()).second
        } else {
            std::ptr::null_mut::<ProfileStackTrace>()
        }
    }

    pub unsafe fn set_deopt_info(
        this: *mut Self,
        deopt_reason: *const i8,
        deopt_id: i32,
        inlined_frames: *mut vector_CpuProfileDeoptFrame,
    ) {
        let rare_data = Self::EnsureRareData(this);
        (*rare_data).deopt_reason_ = deopt_reason;
        (*rare_data).deopt_id_ = deopt_id;
        vector_CpuProfileDeoptFrame::__Cr_op_assign_T_3184f(
            &raw mut (*rare_data).deopt_inlined_frames_,
            inlined_frames,
        );
    }

    pub unsafe fn FillFunctionInfo(
        this: *mut Self,
        shared: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) {
        if !IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow())) {
            return;
        }
        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(shared.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        Self::set_script_id(this, Script::id(script.op_arrow()));
        Self::set_position(this, SharedFunctionInfo::StartPosition(shared.op_arrow()));
        if SharedFunctionInfo::all_optimization_disabled(shared.op_arrow()) {
            Self::set_bailout_reason(
                this,
                GetBailoutReason(SharedFunctionInfo::disabled_optimization_reason(shared.op_arrow())),
            );
        }
    }

    pub unsafe fn EstimatedSize(this: *const Self) -> usize {
        let mut estimated_size: usize = 0;
        if (*this).rare_data_.to_bool() {
            estimated_size = estimated_size.wrapping_add(size_of::<*mut CodeEntry_RareData>());
            let range_1 = &raw mut (*(*this).rare_data_.op_arrow()).inline_entries_;
            let mut begin_1 = unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_begin_aca29(range_1);
            let end_1 = unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_end_58833(range_1);
            while __Cr_op_ne_T_T_abc4b::<*mut Self, *mut Self>(begin_1, end_1) {
                let inline_entry = begin_1.op_deref();
                estimated_size = estimated_size.wrapping_add(Self::EstimatedSize(*inline_entry));
                __hash_const_iterator_f7d7::op_inc(&raw mut begin_1);
            }
            estimated_size = estimated_size.wrapping_add(
                unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_size_const_25261(
                    &raw const (*(*this).rare_data_.op_arrow()).inline_entries_,
                )
                .wrapping_mul(size_of::<*mut Self>()),
            );
            let range_2 = &raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_;
            let mut begin_2 = unordered_map_i32_ProfileStackTrace::begin(range_2);
            let end_2 = unordered_map_i32_ProfileStackTrace::end(range_2);
            while !__Cr_op_eq_T_T_95895::<i32, ProfileStackTrace>(begin_2, end_2) {
                let inline_stack_pair = begin_2.op_deref() as *const pair<i32, ProfileStackTrace>;
                estimated_size = estimated_size.wrapping_add(
                    ProfileStackTrace::size(&raw const (*inline_stack_pair).second)
                        .wrapping_mul(size_of::<CodeEntryAndPosition>()),
                );
                __hash_map_iterator::<__hash_iterator<*mut __hash_node_e6e8>>::op_inc(&raw mut begin_2);
            }
            estimated_size = estimated_size.wrapping_add(
                unordered_map_i32_ProfileStackTrace::size(&raw const (*(*this).rare_data_.op_arrow()).inline_stacks_)
                    .wrapping_mul(size_of::<i32>() + size_of::<pair<i32, ProfileStackTrace>>()),
            );
            estimated_size = estimated_size.wrapping_add(
                vector_CpuProfileDeoptFrame::capacity(
                    &raw const (*(*this).rare_data_.op_arrow()).deopt_inlined_frames_,
                )
                .wrapping_mul(size_of::<CpuProfileDeoptFrame>()),
            );
        }
        if (*this).line_info_.to_bool() {
            estimated_size = estimated_size.wrapping_add(SourcePositionTable::Size((*this).line_info_.op_arrow()));
        }
        size_of::<Self>().wrapping_add(estimated_size)
    }

    pub unsafe fn GetDeoptInfo(ret: *mut CpuProfileDeoptInfo, this: *mut Self) {
        *ret = CpuProfileDeoptInfo::new();
        let _info = rt::guard(ret);
        (*ret).deopt_reason = (*(*this).rare_data_.op_arrow()).deopt_reason_;
        if vector_CpuProfileDeoptFrame::empty(&raw const (*(*this).rare_data_.op_arrow()).deopt_inlined_frames_) {
            vector_CpuProfileDeoptFrame::__Cr_push_back_T_780bf(
                &raw mut (*ret).stack,
                CpuProfileDeoptFrame { script_id: (*this).script_id_, position: Self::position(this).max(0) as usize },
            );
        } else {
            vector_CpuProfileDeoptFrame::__Cr_op_assign_T_d372b(
                &raw mut (*ret).stack,
                &raw const (*(*this).rare_data_.op_arrow()).deopt_inlined_frames_,
            );
        }
        core::mem::forget(_info);
    }

    pub unsafe fn EnsureRareData(this: *mut Self) -> *mut CodeEntry_RareData {
        if !(*this).rare_data_.to_bool() {
            // On platforms with store-store reordering, we need to ensure that the
            // field initializations in RareData complete before the pointer (in the
            // std::unique_ptr) becomes visible. Using an std::atomic for rare_data_
            // would also work, but would penalize every read, also on platforms with
            // no store-store reordering (like x64).
            // See http://crbug.com/513435594 for additional details.
            let rare_data = rt::new_at(
                rt::operator_new(size_of::<CodeEntry_RareData>()) as *mut CodeEntry_RareData,
                CodeEntry_RareData::new(),
            );
            atomic_thread_fence(memory_order_release);
            unique_ptr_RareData::reset_RareData_ptr(&raw mut (*this).rare_data_, rare_data);
        }
        (*this).rare_data_.get()
    }

    /// Releases strings owned by this CodeEntry, which may be allocated in the
    /// provided StringsStorage instance. This instance is not stored directly
    /// with the CodeEntry in order to reduce memory footprint.
    /// Called before every destruction.
    pub unsafe fn ReleaseStrings(this: *mut Self, strings: *mut StringsStorage) {
        if !(*this).name_.is_null() {
            StringsStorage::Release(strings, (*this).name_);
            (*this).name_ = std::ptr::null::<i8>();
        }
        if !(*this).resource_name_.is_null() {
            StringsStorage::Release(strings, (*this).resource_name_);
            (*this).resource_name_ = std::ptr::null::<i8>();
        }
    }

    pub unsafe fn print(this: *const Self) {
        OS::Print(c"CodeEntry: at %p\n".as_ptr(), rt::va!(this));
        OS::Print(c" - name: %s\n".as_ptr(), rt::va!((*this).name_));
        OS::Print(c" - resource_name: %s\n".as_ptr(), rt::va!((*this).resource_name_));
        OS::Print(c" - line_number: %d\n".as_ptr(), rt::va!((*this).line_and_column_.line));
        OS::Print(c" - column_number: %d\n".as_ptr(), rt::va!((*this).line_and_column_.column));
        OS::Print(c" - script_id: %d\n".as_ptr(), rt::va!((*this).script_id_));
        OS::Print(c" - position: %d\n".as_ptr(), rt::va!((*this).position_));
        if (*this).line_info_.to_bool() {
            SourcePositionTable::print((*this).line_info_.op_arrow());
        }
        if (*this).rare_data_.to_bool() {
            OS::Print(c" - deopt_reason: %s\n".as_ptr(), rt::va!((*(*this).rare_data_.op_arrow()).deopt_reason_));
            OS::Print(c" - bailout_reason: %s\n".as_ptr(), rt::va!((*(*this).rare_data_.op_arrow()).bailout_reason_));
            OS::Print(c" - deopt_id: %d\n".as_ptr(), rt::va!((*(*this).rare_data_.op_arrow()).deopt_id_));
            if !unordered_map_i32_ProfileStackTrace::empty(&raw const (*(*this).rare_data_.op_arrow()).inline_stacks_) {
                OS::Print(c" - inline stacks:\n".as_ptr(), rt::va!());
                let mut it = unordered_map_i32_ProfileStackTrace::begin(
                    &raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_,
                );
                while !__Cr_op_eq_T_T_95895::<i32, ProfileStackTrace>(
                    it,
                    unordered_map_i32_ProfileStackTrace::end(&raw mut (*(*this).rare_data_.op_arrow()).inline_stacks_),
                ) {
                    OS::Print(c"    inlining_id: [%d]\n".as_ptr(), rt::va!((*it.op_arrow()).first));
                    let range_1 = &raw mut (*it.op_arrow()).second;
                    for e in rt::each(ProfileStackTrace::begin(range_1).__i_, ProfileStackTrace::end(range_1).__i_) {
                        OS::Print(
                            c"     %s --> %d:%d\n".as_ptr(),
                            rt::va!(
                                Self::name((*e).code_entry),
                                (*e).line_and_column.line,
                                (*e).line_and_column.column
                            ),
                        );
                    }
                    __hash_map_iterator::<__hash_iterator<*mut __hash_node_e6e8>>::op_post_inc(&raw mut it, 0);
                }
            } else {
                OS::Print(c" - inline stacks: (empty)\n".as_ptr(), rt::va!());
            }
            if !vector_CpuProfileDeoptFrame::empty(&raw const (*(*this).rare_data_.op_arrow()).deopt_inlined_frames_) {
                OS::Print(c" - deopt inlined frames:\n".as_ptr(), rt::va!());
                let range_2 = &raw mut (*(*this).rare_data_.op_arrow()).deopt_inlined_frames_;
                for frame in rt::each(
                    vector_CpuProfileDeoptFrame::begin(range_2).__i_,
                    vector_CpuProfileDeoptFrame::end(range_2).__i_,
                ) {
                    OS::Print(
                        c"script_id: %d position: %zu\n".as_ptr(),
                        rt::va!((*frame).script_id, (*frame).position),
                    );
                }
            } else {
                OS::Print(c" - deopt inlined frames: (empty)\n".as_ptr(), rt::va!());
            }
        }
        OS::Print(c"\n".as_ptr(), rt::va!());
    }
}

impl ProfileNode {
    pub unsafe fn dtor(this: *mut Self) {
        if !ProfileTree::code_entries((*this).tree_).is_null() {
            CodeEntryStorage::DecRef(ProfileTree::code_entries((*this).tree_), (*this).entry_);
        }
        vector_CpuProfileDeoptInfo::__Cr_dtor_f6df3(&raw mut (*this).deopt_infos_);
        unordered_map_pair_i32_i32_i32_f161::__Cr_dtor_0fbf7(&raw mut (*this).line_and_column_ticks_);
        vector_ProfileNode_ptr::__Cr_dtor_6810b(&raw mut (*this).children_list_);
        unordered_map_9ed4::__Cr_dtor_0fbf7(&raw mut (*this).children_);
    }

    pub unsafe fn source_type(this: *const Self) -> CpuProfileNode_SourceType {
        // Handle metadata and VM state code entry types.
        if (*this).entry_ == CodeEntry::program_entry()
            || (*this).entry_ == CodeEntry::idle_entry()
            || (*this).entry_ == CodeEntry::gc_entry()
            || (*this).entry_ == CodeEntry::root_entry()
        {
            return CpuProfileNode::kInternal;
        }
        if (*this).entry_ == CodeEntry::unresolved_entry() {
            return CpuProfileNode::kUnresolved;
        }
        // Otherwise, resolve based on logger tag.
        match CodeEntry::code_tag((*this).entry_) {
            log_event_listener_code_tag::kEval
            | log_event_listener_code_tag::kScript
            | log_event_listener_code_tag::kFunction => return CpuProfileNode::kScript,
            log_event_listener_code_tag::kBuiltin
            | log_event_listener_code_tag::kHandler
            | log_event_listener_code_tag::kBytecodeHandler
            | log_event_listener_code_tag::kNativeFunction
            | log_event_listener_code_tag::kNativeScript => return CpuProfileNode::kBuiltin,
            log_event_listener_code_tag::kCallback => return CpuProfileNode::kCallback,
            log_event_listener_code_tag::kRegExp
            | log_event_listener_code_tag::kStub
            | log_event_listener_code_tag::kLength => return CpuProfileNode::kInternal,
            _ => {}
        }
        CpuProfileNode::kInternal
    }

    pub unsafe fn CollectDeoptInfo(this: *mut Self, entry: *mut CodeEntry) {
        {
            rt::temp!(t_1, CpuProfileDeoptInfo);
            CodeEntry::GetDeoptInfo(t_1.p(), entry);
            vector_CpuProfileDeoptInfo::push_back_CpuProfileDeoptInfo_ref(&raw mut (*this).deopt_infos_, t_1.live());
        }
        CodeEntry::clear_deopt_info(entry);
    }

    pub unsafe fn FindChild(this: *mut Self, entry: *mut CodeEntry, line_and_column: LineAndColumn) -> *mut Self {
        let map_entry = unordered_map_9ed4::find_CodeEntryAndPosition_ref(
            &raw mut (*this).children_,
            &CodeEntryAndPosition { code_entry: entry, line_and_column },
        );
        if !__Cr_op_eq_T_T_95895::<CodeEntryAndPosition, *mut Self>(
            map_entry,
            unordered_map_9ed4::end(&raw mut (*this).children_),
        ) {
            (*map_entry.op_arrow()).second
        } else {
            std::ptr::null_mut::<Self>()
        }
    }

    pub unsafe fn FindOrAddChild(this: *mut Self, entry: *mut CodeEntry, line_and_column: LineAndColumn) -> *mut Self {
        let map_entry = unordered_map_9ed4::find_CodeEntryAndPosition_ref(
            &raw mut (*this).children_,
            &CodeEntryAndPosition { code_entry: entry, line_and_column },
        );
        if __Cr_op_eq_T_T_95895::<CodeEntryAndPosition, *mut Self>(
            map_entry,
            unordered_map_9ed4::end(&raw mut (*this).children_),
        ) {
            let node = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(node, (*this).tree_, entry, this, line_and_column);
            *unordered_map_9ed4::op_index_CodeEntryAndPosition_ref(
                &raw mut (*this).children_,
                &mut CodeEntryAndPosition { code_entry: entry, line_and_column },
            ) = node;
            vector_ProfileNode_ptr::__Cr_push_back_T_7444b(&raw mut (*this).children_list_, node);
            node
        } else {
            (*map_entry.op_arrow()).second
        }
    }

    pub unsafe fn IncrementLineAndColumnTicks(this: *mut Self, line_and_column: LineAndColumn) {
        if line_and_column.line == CpuProfileNode::kNoLineNumberInfo {
            return;
        }
        // Increment a hit counter of a certain source line.
        // Adds a new source line if not found.
        let mut t_2 = pair::<i32, i32>::__Cr_new_T_T_155_a811d(line_and_column.line, line_and_column.column);
        let p_1 = unordered_map_pair_i32_i32_i32_f161::op_index_pair_i32_i32_ref(
            &raw mut (*this).line_and_column_ticks_,
            &raw mut t_2,
        );
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn GetLineTicks(this: *const Self, entries: *mut CpuProfileNode_LineTick, length: u32) -> bool {
        if entries.is_null() || length == 0 {
            return false;
        }
        let line_count = unordered_map_pair_i32_i32_i32_f161::size(&raw const (*this).line_and_column_ticks_) as u32;
        if line_count == 0 {
            return true;
        }
        if length < line_count {
            return false;
        }
        let mut entry = entries;
        let mut p = unordered_map_pair_i32_i32_i32_f161::begin_const(&raw const (*this).line_and_column_ticks_);
        while !__Cr_op_eq_T_T_7a4cb::<pair<i32, i32>, i32>(
            p,
            unordered_map_pair_i32_i32_i32_f161::end_const(&raw const (*this).line_and_column_ticks_),
        ) {
            (*entry).line = (*p.op_arrow()).first.first;
            (*entry).column = (*p.op_arrow()).first.second;
            (*entry).hit_count = (*p.op_arrow()).second as u32;
            __hash_map_const_iterator::<__hash_const_iterator_8b50>::op_post_inc(&raw mut p, 0);
            entry = entry.add(1);
        }
        true
    }

    pub unsafe fn Print(this: *const Self, indent: i32) {
        let line_and_column = Self::line_and_column(this);
        OS::Print(
            c"%5u %*s %s:%d:%d %d %d #%d".as_ptr(),
            rt::va!(
                (*this).self_ticks_,
                indent,
                rt::EMPTY.as_ptr(),
                CodeEntry::name((*this).entry_),
                line_and_column.line,
                line_and_column.column,
                Self::source_type(this) as i32,
                CodeEntry::script_id((*this).entry_),
                Self::id(this)
            ),
        );
        if *CodeEntry::resource_name((*this).entry_).add(0) != 0 {
            OS::Print(
                c" %s:%d:%d".as_ptr(),
                rt::va!(
                    CodeEntry::resource_name((*this).entry_),
                    CodeEntry::line_and_column((*this).entry_).line,
                    CodeEntry::line_and_column((*this).entry_).column
                ),
            );
        }
        OS::Print(c"\n".as_ptr(), rt::va!());
        for info in rt::each(
            vector_CpuProfileDeoptInfo::begin_const(&raw const (*this).deopt_infos_).__i_,
            vector_CpuProfileDeoptInfo::end_const(&raw const (*this).deopt_infos_).__i_,
        ) {
            OS::Print(
                c"%*s;;; deopted at script_id: %d position: %zu with reason '%s'.\n".as_ptr(),
                rt::va!(
                    indent.wrapping_add(10),
                    rt::EMPTY.as_ptr(),
                    (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).script_id,
                    (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, 0)).position,
                    (*info).deopt_reason
                ),
            );
            let mut index: usize = 1;
            while index < vector_CpuProfileDeoptFrame::size(&raw const (*info).stack) {
                OS::Print(
                    c"%*s;;;     Inline point: script_id %d position: %zu.\n".as_ptr(),
                    rt::va!(
                        indent.wrapping_add(10),
                        rt::EMPTY.as_ptr(),
                        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, index)).script_id,
                        (*vector_CpuProfileDeoptFrame::op_index_const(&raw const (*info).stack, index)).position
                    ),
                );
                index = index.wrapping_add(1);
            }
        }
        let bailout_reason = CodeEntry::bailout_reason((*this).entry_);
        if bailout_reason != GetBailoutReason(bailout_reason::kNoReason)
            && bailout_reason != *CodeEntry_kEmptyBailoutReason.p()
        {
            OS::Print(
                c"%*s bailed out due to '%s'\n".as_ptr(),
                rt::va!(indent.wrapping_add(10), rt::EMPTY.as_ptr(), bailout_reason),
            );
        }
        let mut begin_2 = unordered_map_9ed4::begin_const(&raw const (*this).children_);
        let end_2 = unordered_map_9ed4::end_const(&raw const (*this).children_);
        while !__Cr_op_eq_T_T_7a4cb::<CodeEntryAndPosition, *mut Self>(begin_2, end_2) {
            let child = *begin_2.op_deref();
            Self::Print(child.second, indent.wrapping_add(2));
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_9a32>>::op_inc(&raw mut begin_2);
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
    pub unsafe fn BeforeTraversingChild(this: *mut Self, p1: *mut ProfileNode, p2: *mut ProfileNode) {}

    #[inline]
    pub unsafe fn AfterAllChildrenTraversed(this: *mut Self, node: *mut ProfileNode) {
        if !node.is_null() {
            ProfileNode::dtor(node);
            rt::operator_delete(node as *mut rt::c_void);
        }
    }
}

impl ProfileTree {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, storage: *mut CodeEntryStorage) {
        (*this).pending_nodes_ = vector_const_ProfileNode_ptr::new();
        (*this).next_node_id_ = 1;
        (*this).isolate_ = isolate;
        (*this).code_entries_ = storage;
        let p_1 = rt::operator_new(size_of::<ProfileNode>()) as *mut ProfileNode;
        ProfileNode::ctor(
            p_1,
            this,
            CodeEntry::root_entry(),
            std::ptr::null_mut::<ProfileNode>(),
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
        );
        (*this).root_ = p_1;
    }

    pub unsafe fn dtor(this: *mut Self) {
        {
            let mut cb = rt::room!(DeleteNodesCallback);
            Self::TraverseDepthFirst_DeleteNodesCallback(this, &raw mut cb);
        }
        vector_const_ProfileNode_ptr::__Cr_dtor_6810b(&raw mut (*this).pending_nodes_);
    }

    pub unsafe fn AddPathFromEnd(
        this: *mut Self,
        path: *const vector_CodeEntry_ptr,
        pos: LineAndColumn,
        update_stats: bool,
    ) -> *mut ProfileNode {
        let mut node = (*this).root_;
        let mut last_entry: *mut CodeEntry = std::ptr::null_mut::<CodeEntry>();
        let range_1 = base_Reversed_T_104_62a3b::<*mut CodeEntry>(path);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_92fb3::<*mut CodeEntry>(begin_1, end_1) {
            'next: {
                let entry = *begin_1.__Cr_op_deref_const_74643();
                if entry.is_null() {
                    break 'next;
                }
                last_entry = entry;
                node = ProfileNode::FindOrAddChild(
                    node,
                    entry,
                    LineAndColumn {
                        line: CpuProfileNode::kNoLineNumberInfo,
                        column: CpuProfileNode::kNoColumnNumberInfo,
                    },
                );
            }
            reverse_iterator::<__wrap_iter<*const *mut CodeEntry>>::__Cr_op_inc_51e05(&raw mut begin_1);
        }
        if !last_entry.is_null() && CodeEntry::has_deopt_info(last_entry) {
            ProfileNode::CollectDeoptInfo(node, last_entry);
        }
        if update_stats {
            ProfileNode::IncrementSelfTicks(node);
            if pos.line != CpuProfileNode::kNoLineNumberInfo {
                ProfileNode::IncrementLineAndColumnTicks(node, pos);
            }
        }
        node
    }

    pub unsafe fn AddPathFromEnd_ProfileStackTrace_ref(
        this: *mut Self,
        path: *const ProfileStackTrace,
        pos: LineAndColumn,
        update_stats: bool,
        mode: CpuProfilingMode,
    ) -> *mut ProfileNode {
        let mut node = (*this).root_;
        let mut last_entry: *mut CodeEntry = std::ptr::null_mut::<CodeEntry>();
        let mut parent_pos =
            LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo };
        let range_1 = base_Reversed_T_104_62a3b::<CodeEntryAndPosition>(path);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_92fb3::<CodeEntryAndPosition>(begin_1, end_1) {
            'next: {
                let parts = begin_1.__Cr_op_deref_const_74643();
                if (*parts).code_entry.is_null() {
                    break 'next;
                }
                last_entry = (*parts).code_entry;
                node = ProfileNode::FindOrAddChild(node, (*parts).code_entry, parent_pos);
                parent_pos = if mode == kCallerLineNumbers {
                    (*parts).line_and_column
                } else {
                    LineAndColumn {
                        line: CpuProfileNode::kNoLineNumberInfo,
                        column: CpuProfileNode::kNoColumnNumberInfo,
                    }
                };
            }
            reverse_iterator::<__wrap_iter<*const CodeEntryAndPosition>>::__Cr_op_inc_51e05(&raw mut begin_1);
        }
        if !last_entry.is_null() && CodeEntry::has_deopt_info(last_entry) {
            ProfileNode::CollectDeoptInfo(node, last_entry);
        }
        if update_stats {
            ProfileNode::IncrementSelfTicks(node);
            if pos.line != CpuProfileNode::kNoLineNumberInfo {
                ProfileNode::IncrementLineAndColumnTicks(node, pos);
            }
        }
        node
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Position {
    pub node: *mut ProfileNode,
    pub child_idx_: i32,
}

impl Position {
    #[inline]
    pub unsafe fn new(node: *mut ProfileNode) -> Self { Self { node, child_idx_: 0 } }

    #[inline(always)]
    pub unsafe fn current_child(this: *mut Self) -> *mut ProfileNode {
        *vector_ProfileNode_ptr::__Cr_at_usize_const_2bde3(
            ProfileNode::children((*this).node),
            (*this).child_idx_ as usize,
        )
    }

    #[inline(always)]
    pub unsafe fn has_current_child(this: *mut Self) -> bool {
        (*this).child_idx_ < vector_ProfileNode_ptr::size(ProfileNode::children((*this).node)) as i32
    }

    #[inline(always)]
    pub unsafe fn next_child(this: *mut Self) { (*this).child_idx_ = (*this).child_idx_.wrapping_add(1); }
}

impl ProfileTree {
    /// Non-recursive implementation of a depth-first post-order tree traversal.
    pub unsafe fn TraverseDepthFirst_DeleteNodesCallback(this: *mut Self, callback: *mut DeleteNodesCallback) {
        let mut stack = vector_Position::new();
        let _stack = rt::guard(&raw mut stack);
        vector_Position::emplace_back_ProfileNode_ptr_ref(&raw mut stack, (*this).root_);
        while !vector_Position::empty(&raw const stack) {
            let current = vector_Position::back(&raw mut stack);
            if Position::has_current_child(current) {
                DeleteNodesCallback::BeforeTraversingChild(callback, (*current).node, Position::current_child(current));
                vector_Position::emplace_back_ProfileNode_ptr_ref(&raw mut stack, Position::current_child(current));
            } else {
                DeleteNodesCallback::AfterAllChildrenTraversed(callback, (*current).node);
                if vector_Position::size(&raw const stack) > 1 {
                    let parent = vector_Position::op_index(
                        &raw mut stack,
                        vector_Position::size(&raw const stack).wrapping_sub(2),
                    );
                    Position::next_child(parent);
                }
                // Remove child from the stack.
                vector_Position::__Cr_pop_back_a6347(&raw mut stack);
            }
        }
    }
}

impl ContextFilter {
    /// Invoked when a native context has changed address.
    pub unsafe fn OnMoveEvent(this: *mut Self, from_address: usize, to_address: usize) {
        if (*this).native_context_address() != from_address {
            return;
        }
        Self::set_native_context_address(this, to_address);
    }
}

#[inline]
pub unsafe fn ToString(source: CpuProfileSource) -> *const i8 {
    match source {
        cpu_profile_source::kUnspecified => return c"Unspecified".as_ptr(),
        cpu_profile_source::kInspector => return c"Inspector".as_ptr(),
        cpu_profile_source::kSelfProfiling => return c"SelfProfiling".as_ptr(),
        cpu_profile_source::kInternal => return c"Internal".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub static CpuProfilesCollection_last_id_: rt::Global<__Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>> =
    rt::Global::zeroed();

impl CpuProfile {
    pub unsafe fn ctor(
        this: *mut Self,
        profiler: *mut CpuProfiler,
        id: u32,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) {
        let _delegate = rt::guard(&raw mut delegate);
        (*this).title_ = title;
        CpuProfilingOptions::ctor(&raw mut (*this).options_, options);
        (*this).delegate_ = unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate);
        (*this).context_filter_ = ContextFilter::new(kNullAddress);
        (*this).start_time_ = TimeTicks::Now();
        (*this).end_time_ = TimeTicks::new();
        (*this).samples_ = __Cr_deque_04573::<CpuProfile_SampleInfo>::new();
        ProfileTree::ctor(
            &raw mut (*this).top_down_,
            CpuProfiler::isolate(profiler),
            CpuProfiler::code_entries(profiler),
        );
        (*this).profiler_ = profiler;
        (*this).streaming_next_sample_ = 0;
        (*this).id_ = id;
        (*this).next_sample_delta_ = TimeDelta::new();
        // The startTime timestamp is not converted to Perfetto's clock domain and
        // will get out of sync with other timestamps Perfetto knows about, including
        // the automatic trace event "ts" timestamp. startTime is included for
        // backward compatibility with the tracing protocol but the value of "ts"
        // should be used instead (it is recorded nearly immediately after).
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetDouble(
            value.op_arrow(),
            c"startTime".as_ptr(),
            TimeDelta::InMicroseconds(&(*this).start_time_.base.since_origin()) as f64,
        );
        TracedValue::SetString(
            value.op_arrow(),
            c"source".as_ptr(),
            ToString(CpuProfilingOptions::profile_source(&raw const (*this).options_)),
        );
        let mut trace_event_unique_category_group_enabled625 =
            Acquire_Load_isize(CpuProfile_ctor_trace_event_unique_atomic625.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled625.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled625 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            Release_Store_isize(
                CpuProfile_ctor_trace_event_unique_atomic625.p(),
                trace_event_unique_category_group_enabled625 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled625 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id_, &raw mut trace_event_flags);
            AddTraceEvent_unique_ptr_TracedValue(
                b'P' as i8,
                trace_event_unique_category_group_enabled625,
                c"Profile".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                kNoId,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
        if (*this).delegate_.to_bool() {
            DiscardedSamplesDelegate::SetId((*this).delegate_.op_arrow(), (*this).id_);
        }
        if CpuProfilingOptions::has_filter_context(&raw const (*this).options_) {
            let raw_filter_context = CpuProfilingOptions::raw_filter_context(&raw const (*this).options_) as usize;
            ContextFilter::set_native_context_address(&raw mut (*this).context_filter_, raw_filter_context);
        }
    }
}

pub static CpuProfile_ctor_trace_event_unique_atomic625: rt::Global<isize> = rt::Global::new(0);

impl CpuProfile {
    pub unsafe fn CheckSubsample(this: *mut Self, source_sampling_interval: TimeDelta) -> bool {
        // If the sampling source's sampling interval is 0, record as many samples
        // are possible irrespective of the profile's sampling interval. Manually
        // taken samples (via CollectSample) fall into this case as well.
        if source_sampling_interval.IsZero() {
            return true;
        }
        TimeDelta::op_sub_assign(&raw mut (*this).next_sample_delta_, source_sampling_interval);
        if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            (*this).next_sample_delta_.op_cmp(TimeDelta::new()),
            _CmpUnspecifiedParam { _empty: 0 },
        ) {
            (*this).next_sample_delta_ = TimeDelta::FromMicroseconds(CpuProfilingOptions::sampling_interval_us(
                &raw const (*this).options_,
            ) as isize);
            return true;
        }
        false
    }

    /// Add pc -> ... -> main() call path to the profile.
    pub unsafe fn AddPath(
        this: *mut Self,
        timestamp: TimeTicks,
        path: *const ProfileStackTrace,
        src_pos: LineAndColumn,
        update_stats: bool,
        sampling_interval: TimeDelta,
        state_tag: StateTag,
        embedder_state_tag: EmbedderStateTag,
        trace_id: __Cr_optional_15d95<usize>,
        sample_context: *mut rt::c_void,
    ) {
        if !Self::CheckSubsample(this, sampling_interval) {
            return;
        }
        let top_frame_node = ProfileTree::AddPathFromEnd_ProfileStackTrace_ref(
            &raw mut (*this).top_down_,
            path,
            src_pos,
            update_stats,
            CpuProfilingOptions::mode(&raw const (*this).options_),
        );
        let is_buffer_full = CpuProfilingOptions::max_samples(&raw const (*this).options_)
            != CpuProfilingOptions::kNoSampleLimit
            && __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_)
                >= CpuProfilingOptions::max_samples(&raw const (*this).options_) as usize;
        let should_record_sample = !timestamp.base.IsNull()
            && op_ge_strong_ordering(
                timestamp.base.op_cmp((*this).start_time_.base),
                _CmpUnspecifiedParam { _empty: 0 },
            )
            && !is_buffer_full;
        if should_record_sample {
            __Cr_deque_04573::<CpuProfile_SampleInfo>::__Cr_push_back_T_27f41::<9>(
                &raw mut (*this).samples_,
                &mut CpuProfile_SampleInfo {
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
            && !op_eq::<DiscardedSamplesDelegate, __Cr_default_delete_b7b17<DiscardedSamplesDelegate>>(
                (*this).delegate_,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            let mut task_runner = Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                CpuProfiler::isolate((*this).profiler_) as *mut crate::include::v8_isolate::Isolate,
            );
            let _task_runner = rt::guard(&raw mut task_runner);
            TaskRunner::PostTask(
                task_runner.op_arrow(),
                __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<CpuProfileMaxSamplesCallbackTask>(
                    &mut rt::scoped(make_unique_e2b0(&raw mut (*this).delegate_)).0,
                ),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f59e3.p() }),
            );
            // std::move ensures that the delegate_ will be null on the next sample,
            // so we don't post a task multiple times.
        }
        let kSamplesFlushCount: i32 = 100;
        let kNodesFlushCount: i32 = 10;
        if __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_)
            .wrapping_sub((*this).streaming_next_sample_)
            >= kSamplesFlushCount as usize
            || ProfileTree::pending_nodes_count(&raw const (*this).top_down_) >= kNodesFlushCount as usize
        {
            Self::StreamPendingTraceEvents(this);
        }
    }
}

pub unsafe fn BuildNodeValue(node: *const ProfileNode, value: *mut TracedValue) {
    let entry = ProfileNode::entry(node) as *const CodeEntry;
    TracedValue::BeginDictionary_i8_ptr(value, c"callFrame".as_ptr());
    TracedValue::SetString(value, c"functionName".as_ptr(), CodeEntry::name(entry));
    if *CodeEntry::resource_name(entry) != 0 {
        TracedValue::SetString(value, c"url".as_ptr(), CodeEntry::resource_name(entry));
    }
    TracedValue::SetInteger(value, c"scriptId".as_ptr(), CodeEntry::script_id(entry));
    if CodeEntry::line_and_column(entry).line != 0 {
        TracedValue::SetInteger(value, c"lineNumber".as_ptr(), CodeEntry::line_and_column(entry).line.wrapping_sub(1));
    }
    if CodeEntry::line_and_column(entry).line != 0 {
        TracedValue::SetInteger(
            value,
            c"columnNumber".as_ptr(),
            CodeEntry::line_and_column(entry).column.wrapping_sub(1),
        );
    }
    TracedValue::SetString(value, c"codeType".as_ptr(), CodeEntry::code_type_string(entry));
    TracedValue::EndDictionary(value);
    TracedValue::SetInteger(value, c"id".as_ptr(), ProfileNode::id(node) as i32);
    if !ProfileNode::parent(node).is_null() {
        TracedValue::SetInteger(value, c"parent".as_ptr(), ProfileNode::id(ProfileNode::parent(node)) as i32);
    }
    let deopt_reason = CodeEntry::bailout_reason(entry);
    if !deopt_reason.is_null() && *deopt_reason.add(0) != 0 && strcmp(deopt_reason, c"no reason".as_ptr()) != 0 {
        TracedValue::SetString(value, c"deoptReason".as_ptr(), deopt_reason);
    }
}

impl CpuProfile {
    pub unsafe fn StreamPendingTraceEvents(this: *mut Self) {
        let mut pending_nodes = rt::room!(vector_const_ProfileNode_ptr);
        ProfileTree::TakePendingNodes(&raw mut pending_nodes, &raw mut (*this).top_down_);
        let _pending_nodes = rt::guard(&raw mut pending_nodes);
        if vector_const_ProfileNode_ptr::empty(&raw const pending_nodes)
            && __Cr_deque_04573::<CpuProfile_SampleInfo>::empty(&raw const (*this).samples_)
        {
            return;
        }
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetString(
            value.op_arrow(),
            c"source".as_ptr(),
            ToString(CpuProfilingOptions::profile_source(&raw const (*this).options_)),
        );
        if !vector_const_ProfileNode_ptr::empty(&raw const pending_nodes)
            || (*this).streaming_next_sample_
                != __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_)
        {
            TracedValue::BeginDictionary_i8_ptr(value.op_arrow(), c"cpuProfile".as_ptr());
            if !vector_const_ProfileNode_ptr::empty(&raw const pending_nodes) {
                TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"nodes".as_ptr());
                for node in rt::values(
                    vector_const_ProfileNode_ptr::begin(&raw mut pending_nodes).__i_,
                    vector_const_ProfileNode_ptr::end(&raw mut pending_nodes).__i_,
                ) {
                    TracedValue::BeginDictionary(value.op_arrow());
                    BuildNodeValue(node, value.get());
                    TracedValue::EndDictionary(value.op_arrow());
                }
                TracedValue::EndArray(value.op_arrow());
            }
            if (*this).streaming_next_sample_
                != __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_)
            {
                TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"samples".as_ptr());
                let mut i = (*this).streaming_next_sample_;
                while i < __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) {
                    TracedValue::AppendInteger(
                        value.op_arrow(),
                        ProfileNode::id(
                            (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i))
                                .node,
                        ) as i32,
                    );
                    i = i.wrapping_add(1);
                }
                TracedValue::EndArray(value.op_arrow());
                TracedValue::BeginDictionary_i8_ptr(value.op_arrow(), c"trace_ids".as_ptr());
                let mut i = (*this).streaming_next_sample_;
                while i < __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) {
                    'next: {
                        if !(*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i))
                            .trace_id
                            .base
                            .base
                            .base
                            .base
                            .base
                            .__Cr_has_value_const_bef97()
                        {
                            break 'next;
                        }
                        {
                            rt::temp!(t_1, string);
                            TracedValue::SetUnsignedInteger(
                                value.op_arrow(),
                                string::__Cr_c_str_const_e0295({
                                    to_string_usize(
                                        t_1.p(),
                                        *__Cr_optional_15d95::<usize>::__Cr_value_const_f94f7(
                                            &raw const (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(
                                                &raw mut (*this).samples_,
                                                i,
                                            ))
                                            .trace_id,
                                        ),
                                    );
                                    t_1.live()
                                }),
                                ProfileNode::id(
                                    (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(
                                        &raw mut (*this).samples_,
                                        i,
                                    ))
                                    .node,
                                ) as usize,
                            );
                        }
                    }
                    i = i.wrapping_add(1);
                }
                TracedValue::EndDictionary(value.op_arrow());
            }
            TracedValue::EndDictionary(value.op_arrow());
        }
        if (*this).streaming_next_sample_
            != __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_)
        {
            // timeDeltas are computed within CLOCK_MONOTONIC. However, trace event
            // "ts" timestamps are converted to CLOCK_BOOTTIME by Perfetto. To get
            // absolute timestamps in CLOCK_BOOTTIME from timeDeltas, add them to
            // the "ts" timestamp from the initial "Profile" trace event sent by
            // CpuProfile::CpuProfile().
            //
            // Note that if the system is suspended and resumed while samples_ is
            // captured, timeDeltas derived after resume will not be convertible to
            // correct CLOCK_BOOTTIME time values (for instance, producing
            // CLOCK_BOOTTIME time values in the middle of the suspended period).
            TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"timeDeltas".as_ptr());
            let mut lastTimestamp: TimeTicks = if (*this).streaming_next_sample_ != 0 {
                (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(
                    &raw mut (*this).samples_,
                    (*this).streaming_next_sample_.wrapping_sub(1),
                ))
                .timestamp
            } else {
                Self::start_time(this)
            };
            let mut i = (*this).streaming_next_sample_;
            while i < __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) {
                TracedValue::AppendInteger(
                    value.op_arrow(),
                    TimeDelta::InMicroseconds(
                        &(*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i))
                            .timestamp
                            .base
                            .op_sub_TimeTicks(lastTimestamp),
                    ) as i32,
                );
                lastTimestamp =
                    (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i)).timestamp;
                i = i.wrapping_add(1);
            }
            TracedValue::EndArray(value.op_arrow());
            let has_non_zero_lines = any_of_b8cf(
                __Cr_deque_04573::<CpuProfile_SampleInfo>::__Cr_begin_a401d::<9>(&raw mut (*this).samples_)
                    .op_add::<9>((*this).streaming_next_sample_ as isize),
                __Cr_deque_04573::<CpuProfile_SampleInfo>::__Cr_end_062c3::<9>(&raw mut (*this).samples_),
                CpuProfile_StreamPendingTraceEvents_Lambda { _empty: 0 },
            );
            if has_non_zero_lines {
                TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"lines".as_ptr());
                let mut i = (*this).streaming_next_sample_;
                while i < __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) {
                    TracedValue::AppendInteger(
                        value.op_arrow(),
                        (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i))
                            .line_and_column
                            .line,
                    );
                    i = i.wrapping_add(1);
                }
                TracedValue::EndArray(value.op_arrow());
                TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"columns".as_ptr());
                let mut i = (*this).streaming_next_sample_;
                while i < __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) {
                    TracedValue::AppendInteger(
                        value.op_arrow(),
                        (*__Cr_deque_04573::<CpuProfile_SampleInfo>::op_index::<9>(&raw mut (*this).samples_, i))
                            .line_and_column
                            .column,
                    );
                    i = i.wrapping_add(1);
                }
                TracedValue::EndArray(value.op_arrow());
            }
            (*this).streaming_next_sample_ =
                __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_);
        }
        let mut trace_event_unique_category_group_enabled802 =
            Acquire_Load_isize(CpuProfile_StreamPendingTraceEvents_trace_event_unique_atomic802.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled802.is_null() {
            let this_2 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled802 = ((**(this_2 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_2, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            Release_Store_isize(
                CpuProfile_StreamPendingTraceEvents_trace_event_unique_atomic802.p(),
                trace_event_unique_category_group_enabled802 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled802 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id_, &raw mut trace_event_flags);
            AddTraceEvent_unique_ptr_TracedValue(
                b'P' as i8,
                trace_event_unique_category_group_enabled802,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                kNoId,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile_StreamPendingTraceEvents_Lambda {
    pub _empty: u8,
}

impl CpuProfile_StreamPendingTraceEvents_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, sample: *const CpuProfile_SampleInfo) -> bool {
        (*sample).line_and_column.line != 0
    }
}

pub static CpuProfile_StreamPendingTraceEvents_trace_event_unique_atomic802: rt::Global<isize> = rt::Global::new(0);

impl CpuProfile {
    pub unsafe fn FinishProfile(this: *mut Self) {
        (*this).end_time_ = TimeTicks::Now();
        // Stop tracking context movements after profiling stops.
        ContextFilter::set_native_context_address(&raw mut (*this).context_filter_, kNullAddress);
        Self::StreamPendingTraceEvents(this);
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetString(
            value.op_arrow(),
            c"source".as_ptr(),
            ToString(CpuProfilingOptions::profile_source(&raw const (*this).options_)),
        );
        // The endTime timestamp is not converted to Perfetto's clock domain and will
        // get out of sync with other timestamps Perfetto knows about, including the
        // automatic trace event "ts" timestamp. endTime is included for backward
        // compatibility with the tracing protocol: its presence in "data" is used by
        // devtools to identify the last ProfileChunk but the value of "ts" should be
        // used instead (it is recorded nearly immediately after).
        TracedValue::SetDouble(
            value.op_arrow(),
            c"endTime".as_ptr(),
            TimeDelta::InMicroseconds(&(*this).end_time_.base.since_origin()) as f64,
        );
        let mut trace_event_unique_category_group_enabled820 =
            Acquire_Load_isize(CpuProfile_FinishProfile_trace_event_unique_atomic820.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled820.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled820 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            Release_Store_isize(
                CpuProfile_FinishProfile_trace_event_unique_atomic820.p(),
                trace_event_unique_category_group_enabled820 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled820 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 0 | (1 << 1);
            let trace_event_trace_id = TraceID::new_u32((*this).id_, &raw mut trace_event_flags);
            AddTraceEvent_unique_ptr_TracedValue(
                b'P' as i8,
                trace_event_unique_category_group_enabled820,
                c"ProfileChunk".as_ptr(),
                trace_event_trace_id.scope(),
                trace_event_trace_id.raw_id(),
                kNoId,
                trace_event_flags,
                c"data".as_ptr(),
                &raw mut value,
            );
        }
    }
}

pub static CpuProfile_FinishProfile_trace_event_unique_atomic820: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn FlattenNodesTree(node: *const CpuProfileNode, nodes: *mut vector_const_CpuProfileNode_ptr) {
    vector_const_CpuProfileNode_ptr::__Cr_emplace_back_T_1091_2584d(nodes, node);
    let childrenCount = CpuProfileNode::GetChildrenCount(node);
    for i in 0..childrenCount {
        FlattenNodesTree(CpuProfileNode::GetChild(node, i), nodes);
    }
}

impl CpuProfileJSONSerializer {
    pub unsafe fn Serialize(this: *mut Self, stream: *mut OutputStream) {
        (*this).writer_ = rt::new_at(
            rt::operator_new(size_of::<OutputStreamWriter>()) as *mut OutputStreamWriter,
            OutputStreamWriter::new(stream),
        );
        Self::SerializeImpl(this);
        if !(*this).writer_.is_null() {
            OutputStreamWriter::dtor((*this).writer_);
            rt::operator_delete((*this).writer_ as *mut rt::c_void);
        }
        (*this).writer_ = std::ptr::null_mut::<OutputStreamWriter>();
    }

    pub unsafe fn SerializePositionTicks(this: *mut Self, node: *const CpuProfileNode, lineCount: i32) {
        rt::local!(entries, vector_LineTick);
        vector_LineTick::__Cr_ctor_usize_7e17f(entries, lineCount as usize);
        let _entries = rt::guard(entries);
        if CpuProfileNode::GetLineTicks(node, vector_LineTick::op_index(entries, 0), lineCount as u32) {
            for i in 0..lineCount {
                OutputStreamWriter::AddCharacter((*this).writer_, b'{' as i8);
                OutputStreamWriter::AddString((*this).writer_, c"\"line\":".as_ptr());
                OutputStreamWriter::AddNumber_i32(
                    (*this).writer_,
                    (*vector_LineTick::op_index(entries, i as usize)).line,
                );
                OutputStreamWriter::AddString((*this).writer_, c",\"ticks\":".as_ptr());
                OutputStreamWriter::AddNumber_u32(
                    (*this).writer_,
                    (*vector_LineTick::op_index(entries, i as usize)).hit_count,
                );
                OutputStreamWriter::AddCharacter((*this).writer_, b'}' as i8);
                if i != lineCount.wrapping_sub(1) {
                    OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
                }
            }
        }
    }

    pub unsafe fn SerializeCallFrame(this: *mut Self, node: *const CpuProfileNode) {
        OutputStreamWriter::AddString((*this).writer_, c"\"functionName\":".as_ptr());
        OutputStreamWriter::AddJsonEscapedString(
            (*this).writer_,
            CpuProfileNode::GetFunctionNameStr(node) as *const u8,
        );
        OutputStreamWriter::AddString((*this).writer_, c",\"lineNumber\":".as_ptr());
        OutputStreamWriter::AddNumber_i32((*this).writer_, CpuProfileNode::GetLineNumber(node).wrapping_sub(1));
        OutputStreamWriter::AddString((*this).writer_, c",\"columnNumber\":".as_ptr());
        OutputStreamWriter::AddNumber_i32((*this).writer_, CpuProfileNode::GetColumnNumber(node).wrapping_sub(1));
        OutputStreamWriter::AddString((*this).writer_, c",\"scriptId\":".as_ptr());
        OutputStreamWriter::AddNumber_i32((*this).writer_, CpuProfileNode::GetScriptId(node));
        OutputStreamWriter::AddString((*this).writer_, c",\"url\":".as_ptr());
        OutputStreamWriter::AddJsonEscapedString(
            (*this).writer_,
            CpuProfileNode::GetScriptResourceNameStr(node) as *const u8,
        );
    }

    pub unsafe fn SerializeChildren(this: *mut Self, node: *const CpuProfileNode, childrenCount: i32) {
        for i in 0..childrenCount {
            OutputStreamWriter::AddNumber_u32(
                (*this).writer_,
                CpuProfileNode::GetNodeId(CpuProfileNode::GetChild(node, i)),
            );
            if i != childrenCount.wrapping_sub(1) {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
        }
    }

    pub unsafe fn SerializeNode(this: *mut Self, node: *const CpuProfileNode) {
        OutputStreamWriter::AddCharacter((*this).writer_, b'{' as i8);
        OutputStreamWriter::AddString((*this).writer_, c"\"id\":".as_ptr());
        OutputStreamWriter::AddNumber_u32((*this).writer_, CpuProfileNode::GetNodeId(node));
        OutputStreamWriter::AddString((*this).writer_, c",\"hitCount\":".as_ptr());
        OutputStreamWriter::AddNumber_u32((*this).writer_, CpuProfileNode::GetHitCount(node));
        OutputStreamWriter::AddString((*this).writer_, c",\"callFrame\":{".as_ptr());
        Self::SerializeCallFrame(this, node);
        OutputStreamWriter::AddCharacter((*this).writer_, b'}' as i8);
        let childrenCount = CpuProfileNode::GetChildrenCount(node);
        if childrenCount != 0 {
            OutputStreamWriter::AddString((*this).writer_, c",\"children\":[".as_ptr());
            Self::SerializeChildren(this, node, childrenCount);
            OutputStreamWriter::AddCharacter((*this).writer_, b']' as i8);
        }
        let deoptReason = CpuProfileNode::GetBailoutReason(node);
        if !deoptReason.is_null() && *deoptReason.add(0) != 0 && strcmp(deoptReason, c"no reason".as_ptr()) != 0 {
            OutputStreamWriter::AddString((*this).writer_, c",\"deoptReason\":".as_ptr());
            OutputStreamWriter::AddJsonEscapedString((*this).writer_, deoptReason as *const u8);
        }
        let lineCount = CpuProfileNode::GetHitLineCount(node);
        if lineCount != 0 {
            OutputStreamWriter::AddString((*this).writer_, c",\"positionTicks\":[".as_ptr());
            Self::SerializePositionTicks(this, node, lineCount as i32);
            OutputStreamWriter::AddCharacter((*this).writer_, b']' as i8);
        }
        OutputStreamWriter::AddCharacter((*this).writer_, b'}' as i8);
    }

    pub unsafe fn SerializeNodes(this: *mut Self) {
        let mut nodes = vector_const_CpuProfileNode_ptr::new();
        let _nodes = rt::guard(&raw mut nodes);
        FlattenNodesTree(
            ProfileTree::root(CpuProfile::top_down((*this).profile_)) as *const CpuProfileNode,
            &raw mut nodes,
        );
        let mut i: usize = 0;
        while i < vector_const_CpuProfileNode_ptr::size(&raw const nodes) {
            Self::SerializeNode(this, *vector_const_CpuProfileNode_ptr::__Cr_at_usize_ca7ed(&raw mut nodes, i));
            if OutputStreamWriter::aborted((*this).writer_) {
                return;
            }
            if i != vector_const_CpuProfileNode_ptr::size(&raw const nodes).wrapping_sub(1) {
                OutputStreamWriter::AddCharacter((*this).writer_, b',' as i8);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn SerializeTimeDeltas(this: *mut Self) {
        let count = CpuProfile::samples_count((*this).profile_);
        let mut lastTime =
            TimeDelta::InMicroseconds(&CpuProfile::start_time((*this).profile_).base.since_origin()) as usize;
        for i in 0..count {
            let ts =
                TimeDelta::InMicroseconds(&(*CpuProfile::sample((*this).profile_, i)).timestamp.base.since_origin())
                    as usize;
            OutputStreamWriter::AddNumber_i32((*this).writer_, ts.wrapping_sub(lastTime) as i32);
            if i != count.wrapping_sub(1) {
                OutputStreamWriter::AddString((*this).writer_, c",".as_ptr());
            }
            lastTime = ts;
        }
    }

    pub unsafe fn SerializeSamples(this: *mut Self) {
        let count = CpuProfile::samples_count((*this).profile_);
        for i in 0..count {
            OutputStreamWriter::AddNumber_u32(
                (*this).writer_,
                ProfileNode::id((*CpuProfile::sample((*this).profile_, i)).node),
            );
            if i != count.wrapping_sub(1) {
                OutputStreamWriter::AddString((*this).writer_, c",".as_ptr());
            }
        }
    }

    pub unsafe fn SerializeImpl(this: *mut Self) {
        OutputStreamWriter::AddCharacter((*this).writer_, b'{' as i8);
        OutputStreamWriter::AddString((*this).writer_, c"\"nodes\":[".as_ptr());
        Self::SerializeNodes(this);
        OutputStreamWriter::AddString((*this).writer_, c"]".as_ptr());
        OutputStreamWriter::AddString((*this).writer_, c",\"startTime\":".as_ptr());
        OutputStreamWriter::AddNumber_u32(
            (*this).writer_,
            TimeDelta::InMicroseconds(&CpuProfile::start_time((*this).profile_).base.since_origin()) as u32,
        );
        OutputStreamWriter::AddString((*this).writer_, c",\"endTime\":".as_ptr());
        OutputStreamWriter::AddNumber_u32(
            (*this).writer_,
            TimeDelta::InMicroseconds(&CpuProfile::end_time((*this).profile_).base.since_origin()) as u32,
        );
        OutputStreamWriter::AddString((*this).writer_, c",\"samples\":[".as_ptr());
        Self::SerializeSamples(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddCharacter((*this).writer_, b']' as i8);
        OutputStreamWriter::AddString((*this).writer_, c",\"timeDeltas\":[".as_ptr());
        Self::SerializeTimeDeltas(this);
        if OutputStreamWriter::aborted((*this).writer_) {
            return;
        }
        OutputStreamWriter::AddString((*this).writer_, c"]".as_ptr());
        OutputStreamWriter::AddCharacter((*this).writer_, b'}' as i8);
        OutputStreamWriter::Finalize((*this).writer_);
    }
}

impl CpuProfile {
    pub unsafe fn Print(this: *const Self) {
        OS::Print(c"[Top down]:\n".as_ptr(), rt::va!());
        ProfileTree::Print(&raw const (*this).top_down_);
        ProfilerStats::Print(ProfilerStats::Instance());
        ProfilerStats::Clear(ProfilerStats::Instance());
    }
}

impl CodeEntryStorage {
    pub unsafe fn AddRef(this: *mut Self, entry: *mut CodeEntry) {
        if CodeEntry::is_ref_counted(entry) {
            CodeEntry::AddRef(entry);
        }
    }

    pub unsafe fn DecRef(this: *mut Self, entry: *mut CodeEntry) {
        if CodeEntry::is_ref_counted(entry) && CodeEntry::DecRef(entry) == 0 {
            if (*entry).rare_data_.to_bool() {
                let range_1 = &raw mut (*(*entry).rare_data_.op_arrow()).inline_entries_;
                let mut begin_1 = unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_begin_aca29(range_1);
                let end_1 = unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_end_58833(range_1);
                while __Cr_op_ne_T_T_abc4b::<*mut CodeEntry, *mut CodeEntry>(begin_1, end_1) {
                    let inline_entry = *begin_1.op_deref();
                    Self::DecRef(this, inline_entry);
                    __hash_const_iterator_f7d7::op_inc(&raw mut begin_1);
                }
            }
            CodeEntry::ReleaseStrings(entry, &raw mut (*this).function_and_resource_names_);
            if !entry.is_null() {
                CodeEntry::dtor(entry);
                rt::operator_delete(entry as *mut rt::c_void);
            }
        }
    }
}

impl InstructionStreamMap {
    pub unsafe fn ctor(this: *mut Self, storage: *mut CodeEntryStorage) {
        multimap_usize_CodeEntryMapInfo::ctor(&raw mut (*this).code_map_);
        (*this).code_entries_ = storage;
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::Clear(this);
        multimap_usize_CodeEntryMapInfo::__Cr_dtor_3e8bb(&raw mut (*this).code_map_);
    }

    pub unsafe fn Clear(this: *mut Self) {
        let mut begin_1 = multimap_usize_CodeEntryMapInfo::__Cr_begin_3da83(&raw mut (*this).code_map_);
        let end_1 = multimap_usize_CodeEntryMapInfo::__Cr_end_bfaf7(&raw mut (*this).code_map_);
        while __Cr_op_ne_T_T_c0603::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(begin_1, end_1) {
            let slot = __map_iterator::<__tree_iterator_8a06>::__Cr_op_deref_const_c8ca7(&raw const begin_1);
            let entry = (*slot).second.entry;
            if !entry.is_null() {
                CodeEntryStorage::DecRef((*this).code_entries_, entry);
            } else {
                // We expect all entries in the code mapping to contain a CodeEntry.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            __map_iterator::<__tree_iterator_8a06>::op_inc(&raw mut begin_1);
        }
        multimap_usize_CodeEntryMapInfo::__Cr_clear_ae8ed(&raw mut (*this).code_map_);
    }

    /// Adds the given CodeEntry to the InstructionStreamMap. The
    /// InstructionStreamMap takes ownership of the CodeEntry.
    pub unsafe fn AddCode(this: *mut Self, addr: usize, entry: *mut CodeEntry, size: u32) {
        multimap_usize_CodeEntryMapInfo::emplace(
            &raw mut (*this).code_map_,
            addr,
            InstructionStreamMap_CodeEntryMapInfo { entry, size },
        );
        CodeEntry::set_instruction_start(entry, addr);
    }

    /// Attempts to remove the given CodeEntry from the InstructionStreamMap.
    /// Returns true iff the entry was found and removed.
    pub unsafe fn RemoveCode(this: *mut Self, entry: *mut CodeEntry) -> bool {
        let range = multimap_usize_CodeEntryMapInfo::equal_range(
            &raw mut (*this).code_map_,
            &CodeEntry::instruction_start(entry),
        );
        let mut i = range.first;
        while __Cr_op_ne_T_T_c0603::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(i, range.second) {
            if (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const i)).second.entry == entry
            {
                CodeEntryStorage::DecRef((*this).code_entries_, entry);
                multimap_usize_CodeEntryMapInfo::erase(&raw mut (*this).code_map_, i);
                return true;
            }
            __map_iterator::<__tree_iterator_8a06>::op_inc(&raw mut i);
        }
        false
    }

    pub unsafe fn ClearCodesInRange(this: *mut Self, start: usize, end: usize) {
        let mut left = multimap_usize_CodeEntryMapInfo::upper_bound(&raw mut (*this).code_map_, &raw const start);
        if __Cr_op_ne_T_T_c0603::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(
            left,
            multimap_usize_CodeEntryMapInfo::__Cr_begin_3da83(&raw mut (*this).code_map_),
        ) {
            __map_iterator::<__tree_iterator_8a06>::__Cr_op_dec_14cbf(&raw mut left);
            if (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const left)).first.wrapping_add(
                (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const left)).second.size
                    as usize,
            ) <= start
            {
                __map_iterator::<__tree_iterator_8a06>::op_inc(&raw mut left);
            }
        }
        let mut right = left;
        while __Cr_op_ne_T_T_c0603::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(
            right,
            multimap_usize_CodeEntryMapInfo::__Cr_end_bfaf7(&raw mut (*this).code_map_),
        ) && (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const right)).first < end
        {
            CodeEntryStorage::DecRef(
                (*this).code_entries_,
                (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const right)).second.entry,
            );
            __map_iterator::<__tree_iterator_8a06>::op_inc(&raw mut right);
        }
        multimap_usize_CodeEntryMapInfo::erase___map_const_iterator_e3c1(
            &raw mut (*this).code_map_,
            __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_d1179(left),
            __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_d1179(right),
        );
    }

    pub unsafe fn FindEntry(this: *mut Self, addr: usize, out_instruction_start: *mut usize) -> *mut CodeEntry {
        // Note that an address may correspond to multiple CodeEntry objects. An
        // arbitrary selection is made (as per multimap spec) in the event of a
        // collision.
        let mut it = multimap_usize_CodeEntryMapInfo::upper_bound(&raw mut (*this).code_map_, &raw const addr);
        if __Cr_op_eq_T_T_414b9::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(
            it,
            multimap_usize_CodeEntryMapInfo::__Cr_begin_3da83(&raw mut (*this).code_map_),
        ) {
            return std::ptr::null_mut::<CodeEntry>();
        }
        __map_iterator::<__tree_iterator_8a06>::__Cr_op_dec_14cbf(&raw mut it);
        let start_address = (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const it)).first;
        let end_address = start_address.wrapping_add(
            (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const it)).second.size as usize,
        );
        let ret_: *mut CodeEntry = if addr < end_address {
            (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const it)).second.entry
        } else {
            std::ptr::null_mut::<CodeEntry>()
        };
        if !ret_.is_null() && !out_instruction_start.is_null() {
            *out_instruction_start = start_address;
        }
        ret_
    }

    pub unsafe fn MoveCode(this: *mut Self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let range = multimap_usize_CodeEntryMapInfo::equal_range(&raw mut (*this).code_map_, &raw const from);
        // Instead of iterating until |range.second|, iterate the number of elements.
        // This is because the |range.second| may no longer be the element past the
        // end of the equal elements range after insertions.
        let mut distance = __Cr_distance_T_T_73_0369b::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(
            range.first,
            range.second,
        ) as usize;
        let mut it = range.first;
        while {
            let v_1 = distance;
            distance = v_1.wrapping_sub(1);
            v_1
        } != 0
        {
            let info =
                &raw mut (*__map_iterator::<__tree_iterator_8a06>::__Cr_op_arrow_const_f7497(&raw const it)).second;
            CodeEntry::set_instruction_start((*info).entry, to);
            multimap_usize_CodeEntryMapInfo::emplace(&raw mut (*this).code_map_, to, *info);
            __map_iterator::<__tree_iterator_8a06>::op_post_inc(&raw mut it, 0);
        }
        multimap_usize_CodeEntryMapInfo::erase___map_const_iterator_e3c1(
            &raw mut (*this).code_map_,
            __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_d1179(range.first),
            __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_d1179(it),
        );
    }

    pub unsafe fn Print(this: *mut Self) {
        let mut begin_1 = multimap_usize_CodeEntryMapInfo::__Cr_begin_3da83(&raw mut (*this).code_map_);
        let end_1 = multimap_usize_CodeEntryMapInfo::__Cr_end_bfaf7(&raw mut (*this).code_map_);
        while __Cr_op_ne_T_T_c0603::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(begin_1, end_1) {
            let pair = __map_iterator::<__tree_iterator_8a06>::__Cr_op_deref_const_c8ca7(&raw const begin_1)
                as *const pair<usize, InstructionStreamMap_CodeEntryMapInfo>;
            OS::Print(
                c"%p %5d %s\n".as_ptr(),
                rt::va!((*pair).first as *mut rt::c_void, (*pair).second.size, CodeEntry::name((*pair).second.entry)),
            );
            __map_iterator::<__tree_iterator_8a06>::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn GetEstimatedMemoryUsage(this: *const Self) -> usize {
        let mut map_size: usize = 0;
        let mut begin_1 = multimap_usize_CodeEntryMapInfo::__Cr_begin_const_e47ca(&raw const (*this).code_map_);
        let end_1 = multimap_usize_CodeEntryMapInfo::__Cr_end_const_03d4f(&raw const (*this).code_map_);
        while __Cr_op_ne_T_T_02a41::<usize, InstructionStreamMap_CodeEntryMapInfo, __tree_node_b2bc>(begin_1, end_1) {
            let pair =
                __map_const_iterator::<__tree_const_iterator_e979>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            map_size = map_size.wrapping_add(
                (size_of::<usize>() + size_of::<InstructionStreamMap_CodeEntryMapInfo>())
                    .wrapping_add(CodeEntry::EstimatedSize((*pair).second.entry)),
            );
            __map_const_iterator::<__tree_const_iterator_e979>::op_inc(&raw mut begin_1);
        }
        size_of::<Self>().wrapping_add(map_size)
    }
}

impl CpuProfilesCollection {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        StringsStorage::ctor(&raw mut (*this).resource_names_, (*v8_flags.p()).heap_snapshot_string_limit.value());
        (*this).finished_profiles_ = vector_unique_ptr_CpuProfile::new();
        (*this).profiler_ = std::ptr::null_mut::<CpuProfiler>();
        (*this).current_profiles_ = vector_unique_ptr_CpuProfile::new();
        (*this).current_profiles_mutex_ = rt::zeroed!(RecursiveMutex);
        RecursiveMutex::ctor(&raw mut (*this).current_profiles_mutex_);
        (*this).isolate_ = isolate;
    }

    /// This Method is only visible for testing
    pub unsafe fn StartProfilingForTesting(this: *mut Self, id: u32) -> CpuProfilingResult {
        rt::temp!(t_1, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            t_1.p(),
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kUnspecified,
        );
        Self::StartProfiling_u32(
            this,
            id,
            std::ptr::null::<i8>(),
            t_1.live(),
            unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        )
    }

    pub unsafe fn StartProfiling(
        this: *mut Self,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t_1, CpuProfilingOptions);
            Self::StartProfiling_u32(
                this,
                __Cr___atomic_base_b8bb1::<u32>::__Cr_op_inc_dcc9a(
                    CpuProfilesCollection_last_id_.p() as *mut __Cr___atomic_base_b8bb1<u32>
                ),
                title,
                {
                    CpuProfilingOptions::ctor(t_1.p(), options);
                    t_1.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate),
            )
        }
    }

    pub unsafe fn StartProfiling_u32(
        this: *mut Self,
        id: u32,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        if vector_unique_ptr_CpuProfile::size(&raw const (*this).current_profiles_) as i32
            >= Self::kMaxSimultaneousProfiles
        {
            return CpuProfilingResult { id: 0, status: cpu_profiling_status::kErrorTooManyProfilers };
        }
        for profile in rt::each(
            vector_unique_ptr_CpuProfile::begin(&raw mut (*this).current_profiles_).__i_,
            vector_unique_ptr_CpuProfile::end(&raw mut (*this).current_profiles_).__i_,
        ) {
            if (!CpuProfile::title((*profile).op_arrow()).is_null()
                && !title.is_null()
                && strcmp(CpuProfile::title((*profile).op_arrow()), title) == 0)
                || CpuProfile::id((*profile).op_arrow()) == id
            {
                // Ignore attempts to start profile with the same title or id
                // ... though return kAlreadyStarted to force it collect a sample.
                return CpuProfilingResult {
                    id: CpuProfile::id((*profile).op_arrow()),
                    status: cpu_profiling_status::kAlreadyStarted,
                };
            }
        }
        let mut profile: *mut CpuProfile = {
            rt::temp!(t_2, CpuProfilingOptions);
            let p_1 = rt::operator_new(size_of::<CpuProfile>()) as *mut CpuProfile;
            CpuProfile::ctor(
                p_1,
                (*this).profiler_,
                id,
                title,
                {
                    CpuProfilingOptions::ctor(t_2.p(), options);
                    t_2.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate),
            );
            p_1
        };
        vector_unique_ptr_CpuProfile::__Cr_emplace_back_T_1091_d12f9(
            &raw mut (*this).current_profiles_,
            &raw mut profile,
        );
        CpuProfilingResult { id: CpuProfile::id(profile), status: cpu_profiling_status::kStarted }
    }

    pub unsafe fn StopProfiling(this: *mut Self, id: u32) -> *mut CpuProfile {
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        let mut profile: *mut CpuProfile = std::ptr::null_mut::<CpuProfile>();
        let it = find_if_043f(
            vector_unique_ptr_CpuProfile::rbegin(&raw mut (*this).current_profiles_),
            vector_unique_ptr_CpuProfile::rend(&raw mut (*this).current_profiles_),
            CpuProfilesCollection_StopProfiling_Lambda { id },
        );
        if __Cr_op_ne_T_T_222_5f9c1::<unique_ptr_CpuProfile>(
            it,
            vector_unique_ptr_CpuProfile::rend(&raw mut (*this).current_profiles_),
        ) {
            CpuProfile::FinishProfile((*it.__Cr_op_deref_const_390b9()).op_arrow());
            profile = (*it.__Cr_op_arrow_const_5327f()).get();
            vector_unique_ptr_CpuProfile::__Cr_push_back_T_73067(
                &raw mut (*this).finished_profiles_,
                it.__Cr_op_deref_const_390b9(),
            );
            // Convert reverse iterator to matching forward iterator.
            vector_unique_ptr_CpuProfile::erase___wrap_iter_const_unique_ptr_CpuProfile_ptr(
                &raw mut (*this).current_profiles_,
                __wrap_iter::<*const unique_ptr_CpuProfile>::new_T_56(
                    *__wrap_iter::<*mut unique_ptr_CpuProfile>::__Cr_op_dec_62b7f(&mut it.base()),
                ),
            );
        }
        profile
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection_StopProfiling_Lambda {
    pub id: u32,
}

impl CpuProfilesCollection_StopProfiling_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: unique_ptr_CpuProfile) -> bool {
        (*this).id == CpuProfile::id(p.op_arrow())
    }
}

impl CpuProfilesCollection {
    pub unsafe fn Lookup(this: *mut Self, mut title: *const i8) -> *mut CpuProfile {
        if title.is_null() {
            return std::ptr::null_mut::<CpuProfile>();
        }
        // http://crbug/51594, edge case console.profile may provide an empty title
        // and must not crash
        let empty_title = *title.add(0) == 0;
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        let it = find_if_4f8f(
            vector_unique_ptr_CpuProfile::rbegin(&raw mut (*this).current_profiles_),
            vector_unique_ptr_CpuProfile::rend(&raw mut (*this).current_profiles_),
            CpuProfilesCollection_Lookup_Lambda { empty_title: &raw const empty_title, title: &raw mut title },
        );
        if __Cr_op_ne_T_T_222_5f9c1::<unique_ptr_CpuProfile>(
            it,
            vector_unique_ptr_CpuProfile::rend(&raw mut (*this).current_profiles_),
        ) {
            return (*it.__Cr_op_arrow_const_5327f()).get();
        }
        std::ptr::null_mut::<CpuProfile>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection_Lookup_Lambda {
    pub empty_title: *const bool,
    pub title: *mut *const i8,
}

impl CpuProfilesCollection_Lookup_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const unique_ptr_CpuProfile) -> bool {
        *(*this).empty_title
            || (!CpuProfile::title((*p).op_arrow()).is_null()
                && strcmp(CpuProfile::title((*p).op_arrow()), *(*this).title) == 0)
    }
}

impl CpuProfilesCollection {
    pub unsafe fn IsLastProfileLeft(this: *mut Self, id: u32) -> bool {
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        if vector_unique_ptr_CpuProfile::size(&raw const (*this).current_profiles_) != 1 {
            return false;
        }
        id == CpuProfile::id(
            (*vector_unique_ptr_CpuProfile::op_index(&raw mut (*this).current_profiles_, 0)).op_arrow(),
        )
    }

    pub unsafe fn RemoveProfile(this: *mut Self, mut profile: *mut CpuProfile) {
        // Called from VM thread for a completed profile.
        let pos = find_if_123e(
            vector_unique_ptr_CpuProfile::begin(&raw mut (*this).finished_profiles_),
            vector_unique_ptr_CpuProfile::end(&raw mut (*this).finished_profiles_),
            CpuProfilesCollection_RemoveProfile_Lambda { profile: &raw mut profile },
        );
        vector_unique_ptr_CpuProfile::erase___wrap_iter_const_unique_ptr_CpuProfile_ptr(
            &raw mut (*this).finished_profiles_,
            __wrap_iter::<*const unique_ptr_CpuProfile>::new_T_56(pos),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection_RemoveProfile_Lambda {
    pub profile: *mut *mut CpuProfile,
}

impl CpuProfilesCollection_RemoveProfile_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, finished_profile: unique_ptr_CpuProfile) -> bool {
        finished_profile.get() == *(*this).profile
    }
}

pub unsafe fn GreatestCommonDivisor(a: isize, b: isize) -> isize {
    if b != 0 { GreatestCommonDivisor(b, rt::rem(a, b)) } else { a }
}

impl CpuProfilesCollection {
    /// Finds a common sampling interval dividing each CpuProfile's interval,
    /// rounded up to the nearest multiple of the CpuProfiler's sampling interval.
    /// Returns 0 if no profiles are attached.
    pub unsafe fn GetCommonSamplingInterval(this: *mut Self) -> TimeDelta {
        let base_sampling_interval_us = TimeDelta::InMicroseconds(&CpuProfiler::sampling_interval((*this).profiler_));
        if base_sampling_interval_us == 0 {
            return TimeDelta::new();
        }
        let mut interval_us: isize = 0;
        {
            let _profiles_guard = rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(
                &raw mut (*this).current_profiles_mutex_,
            ));
            for profile in rt::each(
                vector_unique_ptr_CpuProfile::begin(&raw mut (*this).current_profiles_).__i_,
                vector_unique_ptr_CpuProfile::end(&raw mut (*this).current_profiles_).__i_,
            ) {
                // Snap the profile's requested sampling interval to the next multiple of
                // the base sampling interval.
                let profile_interval_us: isize = rt::div(
                    CpuProfile::sampling_interval_us((*profile).op_arrow())
                        .wrapping_add(base_sampling_interval_us)
                        .wrapping_sub(1),
                    base_sampling_interval_us,
                )
                .max(1)
                .wrapping_mul(base_sampling_interval_us);
                interval_us = GreatestCommonDivisor(interval_us, profile_interval_us);
            }
        }
        TimeDelta::FromMicroseconds(interval_us)
    }

    /// Called from profile generator thread.
    pub unsafe fn AddPathToCurrentProfiles(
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
        trace_id: __Cr_optional_15d95<usize>,
        sample_context: *mut rt::c_void,
    ) {
        // As starting / stopping profiles is rare relatively to this
        // method, we don't bother minimizing the duration of lock holding,
        // e.g. copying contents of the list to a local vector.
        let empty_path = ProfileStackTrace::new();
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        for profile in rt::each(
            vector_unique_ptr_CpuProfile::begin(&raw mut (*this).current_profiles_).__i_,
            vector_unique_ptr_CpuProfile::end(&raw mut (*this).current_profiles_).__i_,
        ) {
            let context_filter = CpuProfile::context_filter((*profile).op_arrow());
            // If the context filter check failed, omit the contents of the stack.
            let accepts_context = (*context_filter).Accept(native_context_address);
            let accepts_embedder_context = (*context_filter).Accept(embedder_native_context_address);
            // if FilterContext is set, do not propagate StateTag if not accepted.
            // GC (and LOGGING when during GC) is the exception, because native context
            // address can be empty but we still want to know that this is GC.
            if !accepts_context && state != GC && state != LOGGING {
                state = IDLE;
            }
            CpuProfile::AddPath(
                (*profile).op_arrow(),
                timestamp,
                if accepts_context { path } else { &raw const empty_path },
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
    pub unsafe fn UpdateNativeContextAddressForCurrentProfiles(this: *mut Self, from: usize, to: usize) {
        let _profiles_guard =
            rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).current_profiles_mutex_));
        for profile in rt::each(
            vector_unique_ptr_CpuProfile::begin(&raw mut (*this).current_profiles_).__i_,
            vector_unique_ptr_CpuProfile::end(&raw mut (*this).current_profiles_).__i_,
        ) {
            ContextFilter::OnMoveEvent(CpuProfile::context_filter((*profile).op_arrow()), from, to);
        }
    }
}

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
    pub pc_offsets_to_lines_: vector_SourcePositionTuple,
}

impl rt::Destroy for SourcePositionTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourcePositionTable) { SourcePositionTable::dtor(this) }
}

impl SourcePositionTable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_SourcePositionTuple::__Cr_dtor_6810b(&raw mut (*this).pc_offsets_to_lines_);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { pc_offsets_to_lines_: vector_SourcePositionTuple::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionTable_SourcePositionTuple {
    pub pc_offset: i32,
    pub line_number: i32,
    pub column_number: i32,
    pub inlining_id: i32,
}

impl SourcePositionTable_SourcePositionTuple {
    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.pc_offset < other.pc_offset }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry {
    pub bit_field_: u32,
    pub ref_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub name_: *const i8,
    pub resource_name_: *const i8,
    pub line_and_column_: LineAndColumn,
    pub script_id_: i32,
    pub position_: i32,
    pub line_info_: unique_ptr_SourcePositionTable,
    pub rare_data_: unique_ptr_RareData,
    pub instruction_start_: usize,
    pub heap_object_location_: *mut usize,
}

impl rt::Destroy for CodeEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntry) { CodeEntry::dtor(this) }
}

pub type CodeEntry_CodeType = i32;
pub mod code_entry_code_type {
    pub const JS: i32 = 0;
    pub const WASM: i32 = 1;
    pub const OTHER: i32 = 2;
}

impl CodeEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // No alive handles should be associated with the CodeEntry at time of
        // destruction.
        unique_ptr_RareData::__Cr_dtor_8f166(&raw mut (*this).rare_data_);
        unique_ptr_SourcePositionTable::__Cr_dtor_9fe7a(&raw mut (*this).line_info_);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { (*this).name_ }

    #[inline]
    pub unsafe fn resource_name(this: *const Self) -> *const i8 { (*this).resource_name_ }

    #[inline]
    pub unsafe fn line_and_column(this: *const Self) -> LineAndColumn { (*this).line_and_column_ }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn line_info(this: *const Self) -> *const SourcePositionTable { (*this).line_info_.get() }

    #[inline]
    pub unsafe fn script_id(this: *const Self) -> i32 { (*this).script_id_ }

    #[inline]
    pub unsafe fn set_script_id(this: *mut Self, script_id: i32) { (*this).script_id_ = script_id; }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*this).position_ }

    #[inline]
    pub unsafe fn set_position(this: *mut Self, position: i32) { (*this).position_ = position; }

    #[inline]
    pub unsafe fn set_bailout_reason(this: *mut Self, bailout_reason: *const i8) {
        (*Self::EnsureRareData(this)).bailout_reason_ = bailout_reason;
    }

    #[inline]
    pub unsafe fn bailout_reason(this: *const Self) -> *const i8 {
        if (*this).rare_data_.to_bool() {
            (*(*this).rare_data_.op_arrow()).bailout_reason_
        } else {
            *CodeEntry_kEmptyBailoutReason.p()
        }
    }

    #[inline]
    pub unsafe fn has_deopt_info(this: *const Self) -> bool {
        (*this).rare_data_.to_bool() && (*(*this).rare_data_.op_arrow()).deopt_id_ != kNoDeoptimizationId
    }

    #[inline]
    pub unsafe fn clear_deopt_info(this: *mut Self) {
        if !(*this).rare_data_.to_bool() {
            return;
        }
        // TODO(alph): Clear rare_data_ if that was the only field in use.
        (*(*this).rare_data_.op_arrow()).deopt_reason_ = *CodeEntry_kNoDeoptReason.p();
        (*(*this).rare_data_.op_arrow()).deopt_id_ = kNoDeoptimizationId;
    }

    #[inline]
    pub unsafe fn code_type_string(this: *const Self) -> *const i8 {
        match BitField_CodeType_29_2::base_decode_u32_94e85::<
            { BitField_CodeType_29_2::base_kMask_24b26 },
            { base_kShift_445f6 },
        >((*this).bit_field_)
        {
            code_entry_code_type::JS => return c"JS".as_ptr(),
            code_entry_code_type::WASM => return c"wasm".as_ptr(),
            code_entry_code_type::OTHER => return c"other".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Returns the start address of the instruction segment represented by this
    /// CodeEntry. Used as a key in the containing InstructionStreamMap.
    #[inline]
    pub unsafe fn instruction_start(this: *const Self) -> usize { (*this).instruction_start_ }

    #[inline]
    pub unsafe fn set_instruction_start(this: *mut Self, address: usize) { (*this).instruction_start_ = address; }

    #[inline]
    pub unsafe fn heap_object_location_address(this: *mut Self) -> *mut *mut usize {
        &raw mut (*this).heap_object_location_
    }

    #[inline]
    pub unsafe fn builtin(this: *const Self) -> Builtin {
        BitField_Builtin_8_20::base_decode_u32_94e85::<{ BitField_Builtin_8_20::base_kMask_b185a }, { base_kShift_20d63 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn is_shared_cross_origin(this: *const Self) -> bool {
        BitField_bool_31_1::base_decode_u32_37bc9::<{ BitField_bool_31_1::base_kMask_689f1 }>((*this).bit_field_)
    }

    /// Returns whether or not the lifetime of this CodeEntry is reference
    /// counted, and managed by an InstructionStreamMap.
    #[inline]
    pub unsafe fn is_ref_counted(this: *const Self) -> bool {
        BitField_bool_28_1::base_decode_u32_37bc9::<{ BitField_bool_28_1::base_kMask_687a3 }>((*this).bit_field_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry_Equals {
    pub _empty: u8,
}

impl CodeEntry_Equals {
    #[inline]
    pub unsafe fn call(self, lhs: *const CodeEntry, rhs: *const CodeEntry) -> bool {
        CodeEntry::IsSameFunctionAs(lhs, rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry_Hasher {
    pub _empty: u8,
}

impl CodeEntry_Hasher {
    #[inline]
    pub unsafe fn call(self, e: *mut CodeEntry) -> usize { CodeEntry::GetHash(e) }
}

impl CodeEntry {
    #[inline]
    pub unsafe fn code_tag(this: *const Self) -> LogEventListener_CodeTag {
        BitField_CodeKind_0_4::base_decode_u32_b9b77::<{ BitField_CodeKind_0_4::base_kMask_a36e6 }, { base_kShift_185f4 }>(
            (*this).bit_field_,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntry_RareData {
    pub deopt_reason_: *const i8,
    pub bailout_reason_: *const i8,
    pub deopt_id_: i32,
    pub inline_stacks_: unordered_map_i32_ProfileStackTrace,
    pub inline_entries_: unordered_set_CodeEntry_ptr_Hasher_Equals,
    pub deopt_inlined_frames_: vector_CpuProfileDeoptFrame,
}

impl CodeEntry_RareData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            deopt_reason_: *CodeEntry_kNoDeoptReason.p(),
            bailout_reason_: *CodeEntry_kEmptyBailoutReason.p(),
            deopt_id_: kNoDeoptimizationId,
            inline_stacks_: unordered_map_i32_ProfileStackTrace::new(),
            inline_entries_: unordered_set_CodeEntry_ptr_Hasher_Equals::new(),
            deopt_inlined_frames_: vector_CpuProfileDeoptFrame::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CpuProfileDeoptFrame::__Cr_dtor_6810b(&raw mut (*this).deopt_inlined_frames_);
        unordered_set_CodeEntry_ptr_Hasher_Equals::__Cr_dtor_eee2f(&raw mut (*this).inline_entries_);
        unordered_map_i32_ProfileStackTrace::__Cr_dtor_9c003(&raw mut (*this).inline_stacks_);
    }
}

impl CodeEntry {
    #[inline]
    pub unsafe fn mark_ref_counted(this: *mut Self) {
        (*this).bit_field_ = BitField_bool_28_1::update_u32_bool::<
            { BitField_bool_28_1::base_kMask_687a3 },
            { base_kShift_c1c55 },
        >((*this).bit_field_, true);
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(&raw mut (*this).ref_count_, 1);
    }

    #[inline]
    pub unsafe fn AddRef(this: *mut Self) -> usize {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_inc_284ff(&raw mut (*this).ref_count_.base)
    }

    #[inline]
    pub unsafe fn DecRef(this: *mut Self) -> usize {
        __Cr___atomic_base_b8bb1::<usize>::__Cr_op_dec_c1eef(&raw mut (*this).ref_count_.base)
    }
}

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
    pub native_context_address_: usize,
}

impl ContextFilter {
    #[inline]
    pub unsafe fn new(native_context_address: usize) -> Self {
        Self { native_context_address_: native_context_address }
    }

    #[inline]
    pub unsafe fn Accept(self, native_context_address: usize) -> bool {
        if self.native_context_address_ == kNullAddress {
            return true;
        }
        (native_context_address & !kHeapObjectTag as usize) == self.native_context_address_
    }

    /// Update the context's tracked address based on VM-thread events.
    #[inline]
    pub unsafe fn set_native_context_address(this: *mut Self, address: usize) {
        (*this).native_context_address_ = address;
    }

    #[inline]
    pub unsafe fn native_context_address(self) -> usize { self.native_context_address_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode {
    pub tree_: *mut ProfileTree,
    pub entry_: *mut CodeEntry,
    pub self_ticks_: u32,
    pub children_: unordered_map_9ed4,
    pub line_and_column_: LineAndColumn,
    pub children_list_: vector_ProfileNode_ptr,
    pub parent_: *mut ProfileNode,
    pub id_: u32,
    /// maps line and column --> number of ticks
    pub line_and_column_ticks_: unordered_map_pair_i32_i32_i32_f161,
    pub deopt_infos_: vector_CpuProfileDeoptInfo,
}

impl ProfileNode {
    #[inline]
    pub unsafe fn IncrementSelfTicks(this: *mut Self) { (*this).self_ticks_ = (*this).self_ticks_.wrapping_add(1); }

    #[inline]
    pub unsafe fn entry(this: *const Self) -> *mut CodeEntry { (*this).entry_ }

    #[inline]
    pub unsafe fn self_ticks(this: *const Self) -> u32 { (*this).self_ticks_ }

    #[inline]
    pub unsafe fn children(this: *const Self) -> *const vector_ProfileNode_ptr { &raw const (*this).children_list_ }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }

    #[inline]
    pub unsafe fn line_and_column(this: *const Self) -> LineAndColumn {
        if (*this).line_and_column_.line != 0 {
            (*this).line_and_column_
        } else {
            CodeEntry::line_and_column((*this).entry_)
        }
    }

    #[inline]
    pub unsafe fn GetHitLineCount(this: *const Self) -> u32 {
        unordered_map_pair_i32_i32_i32_f161::size(&raw const (*this).line_and_column_ticks_) as u32
    }

    #[inline]
    pub unsafe fn deopt_infos(this: *const Self) -> *const vector_CpuProfileDeoptInfo {
        &raw const (*this).deopt_infos_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_Equals {
    pub _empty: u8,
}

impl ProfileNode_Equals {
    #[inline]
    pub unsafe fn call(self, lhs: CodeEntryAndPosition, rhs: CodeEntryAndPosition) -> bool {
        CodeEntry::IsSameFunctionAs(lhs.code_entry, rhs.code_entry)
            && lhs.line_and_column.line == rhs.line_and_column.line
            && lhs.line_and_column.column == rhs.line_and_column.column
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileNode_Hasher {
    pub _empty: u8,
}

impl ProfileNode_Hasher {
    #[inline]
    pub unsafe fn call(self, pair: CodeEntryAndPosition) -> usize {
        let mut hasher = Hasher::new_usize(CodeEntry::GetHash(pair.code_entry));
        Hasher::Add_i32(&raw mut hasher, pair.line_and_column.line);
        Hasher::Add_i32(&raw mut hasher, pair.line_and_column.column);
        hasher.hash()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileTree {
    pub pending_nodes_: vector_const_ProfileNode_ptr,
    pub next_node_id_: u32,
    pub isolate_: *mut Isolate,
    pub code_entries_: *mut CodeEntryStorage,
    pub root_: *mut ProfileNode,
}

impl rt::Destroy for ProfileTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfileTree) { ProfileTree::dtor(this) }
}

impl ProfileTree {
    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut ProfileNode { (*this).root_ }

    #[inline]
    pub unsafe fn next_node_id(this: *mut Self) -> u32 {
        let v_1 = (*this).next_node_id_;
        (*this).next_node_id_ = v_1.wrapping_add(1);
        v_1
    }

    #[inline]
    pub unsafe fn Print(this: *const Self) { ProfileNode::Print((*this).root_, 0); }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn EnqueueNode(this: *mut Self, node: *const ProfileNode) {
        vector_const_ProfileNode_ptr::__Cr_push_back_T_7444b(&raw mut (*this).pending_nodes_, node);
    }

    #[inline]
    pub unsafe fn pending_nodes_count(this: *const Self) -> usize {
        vector_const_ProfileNode_ptr::size(&raw const (*this).pending_nodes_)
    }

    #[inline]
    pub unsafe fn TakePendingNodes(ret: *mut vector_const_ProfileNode_ptr, this: *mut Self) {
        *ret = vector_const_ProfileNode_ptr::__Cr_new_T_8c437(&raw mut (*this).pending_nodes_);
    }

    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { (*this).code_entries_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile {
    pub title_: *const i8,
    pub options_: CpuProfilingOptions,
    pub delegate_: unique_ptr_DiscardedSamplesDelegate,
    pub context_filter_: ContextFilter,
    pub start_time_: TimeTicks,
    pub end_time_: TimeTicks,
    pub samples_: __Cr_deque_04573<CpuProfile_SampleInfo>,
    pub top_down_: ProfileTree,
    pub profiler_: *mut CpuProfiler,
    pub streaming_next_sample_: usize,
    pub id_: u32,
    /// Number of microseconds worth of profiler ticks that should elapse before
    /// the next sample is recorded.
    pub next_sample_delta_: TimeDelta,
}

impl rt::Destroy for CpuProfile {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfile) { CpuProfile::dtor(this) }
}

impl CpuProfile {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ProfileTree::dtor(&raw mut (*this).top_down_);
        __Cr_deque_04573::<CpuProfile_SampleInfo>::__Cr_dtor_9932f::<9, 9>(&raw mut (*this).samples_);
        unique_ptr_DiscardedSamplesDelegate::__Cr_dtor_397d2(&raw mut (*this).delegate_);
        CpuProfilingOptions::dtor(&raw mut (*this).options_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfile_SampleInfo {
    pub node: *mut ProfileNode,
    pub timestamp: TimeTicks,
    pub line_and_column: LineAndColumn,
    pub state_tag: StateTag,
    pub embedder_state_tag: EmbedderStateTag,
    pub trace_id: __Cr_optional_15d95<usize>,
    pub sample_context: *mut rt::c_void,
}

impl CpuProfile {
    #[inline]
    pub unsafe fn title(this: *const Self) -> *const i8 { (*this).title_ }

    #[inline]
    pub unsafe fn top_down(this: *const Self) -> *const ProfileTree { &raw const (*this).top_down_ }

    #[inline]
    pub unsafe fn samples_count(this: *const Self) -> i32 {
        __Cr_deque_04573::<CpuProfile_SampleInfo>::size(&raw const (*this).samples_) as i32
    }

    #[inline]
    pub unsafe fn sample(this: *const Self, index: i32) -> *const CpuProfile_SampleInfo {
        __Cr_deque_04573::<CpuProfile_SampleInfo>::op_index_const::<9>(&raw const (*this).samples_, index as usize)
    }

    #[inline]
    pub unsafe fn sampling_interval_us(this: *const Self) -> isize {
        CpuProfilingOptions::sampling_interval_us(&raw const (*this).options_) as isize
    }

    #[inline]
    pub unsafe fn start_time(this: *const Self) -> TimeTicks { (*this).start_time_ }

    #[inline]
    pub unsafe fn end_time(this: *const Self) -> TimeTicks { (*this).end_time_ }

    #[inline]
    pub unsafe fn cpu_profiler(this: *const Self) -> *mut CpuProfiler { (*this).profiler_ }

    #[inline]
    pub unsafe fn context_filter(this: *mut Self) -> *mut ContextFilter { &raw mut (*this).context_filter_ }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 { (*this).id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTask {
    pub base: Task,
    pub delegate_: unique_ptr_DiscardedSamplesDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileMaxSamplesCallbackTask_vtable {
    pub destroy: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub delete: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
    pub Run: unsafe fn(*mut CpuProfileMaxSamplesCallbackTask),
}

pub static CpuProfileMaxSamplesCallbackTask_VTABLE: rt::Const<(rt::VTable<CpuProfileMaxSamplesCallbackTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CpuProfileMaxSamplesCallbackTask_vtable {
            destroy: CpuProfileMaxSamplesCallbackTask::dtor,
            delete: |p0| unsafe {
                CpuProfileMaxSamplesCallbackTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: CpuProfileMaxSamplesCallbackTask::Run,
        },
    },));

impl CpuProfileMaxSamplesCallbackTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const CpuProfileMaxSamplesCallbackTask_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_DiscardedSamplesDelegate::__Cr_dtor_397d2(&raw mut (*this).delegate_);
        Task::dtor(this as *mut Task);
    }

    #[inline]
    pub unsafe fn new(mut delegate: unique_ptr_DiscardedSamplesDelegate) -> Self {
        let _delegate = rt::guard(&raw mut delegate);
        let mut this =
            Self { base: Task::new(), delegate_: unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate) };
        this.base.vptr = &raw const CpuProfileMaxSamplesCallbackTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let this_1 = (*this).delegate_.op_arrow();
        ((**(this_1 as *const *const DiscardedSamplesDelegate_vtable)).Notify)(this_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamMap {
    pub code_map_: multimap_usize_CodeEntryMapInfo,
    pub code_entries_: *mut CodeEntryStorage,
}

impl rt::Destroy for InstructionStreamMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionStreamMap) { InstructionStreamMap::dtor(this) }
}

impl InstructionStreamMap {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        multimap_usize_CodeEntryMapInfo::__Cr_size_const_66cf5(&raw const (*this).code_map_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionStreamMap_CodeEntryMapInfo {
    pub entry: *mut CodeEntry,
    pub size: u32,
}

/// Manages the lifetime of CodeEntry objects, and stores shared resources
/// between them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEntryStorage {
    pub function_and_resource_names_: StringsStorage,
}

impl rt::Destroy for CodeEntryStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeEntryStorage) { CodeEntryStorage::dtor(this) }
}

impl CodeEntryStorage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StringsStorage::ctor(
            &raw mut (*this).function_and_resource_names_,
            (*v8_flags.p()).heap_snapshot_string_limit.value(),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringsStorage::dtor(&raw mut (*this).function_and_resource_names_); }

    #[inline]
    pub unsafe fn Create_CodeTag_ref_0711(
        args: LogEventListener_CodeTag,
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
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                *args_6,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn Create_CodeTag_ref_d0cb(
        args: LogEventListener_CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut *mut rt::c_void,
        args_6: *mut bool,
        args_7: *mut CodeEntry_CodeType,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                *args_6,
                *args_7,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn Create_i8_ptr_ref(
        args: LogEventListener_CodeTag,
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
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                false,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn Create<const N: usize>(args: LogEventListener_CodeTag, args_2: *const [i8; N]) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2 as *const i8,
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                false,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn Create_CodeTag_ref_6710(
        args: LogEventListener_CodeTag,
        args_2: *const i8,
        args_3: *const i8,
        args_4: LineAndColumn,
        args_5: *mut unique_ptr_SourcePositionTable,
        args_6: *mut bool,
    ) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                args_3,
                args_4,
                unique_ptr_SourcePositionTable::new(args_5),
                *args_6,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn Create_CodeTag_const_i8_ptr(args: LogEventListener_CodeTag, args_2: *const i8) -> *mut CodeEntry {
        let entry = rt::new_at(
            rt::operator_new(size_of::<CodeEntry>()) as *mut CodeEntry,
            CodeEntry::new(
                args,
                args_2,
                *CodeEntry_kEmptyResourceName.p(),
                LineAndColumn { line: CpuProfileNode::kNoLineNumberInfo, column: CpuProfileNode::kNoColumnNumberInfo },
                unique_ptr_SourcePositionTable::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                false,
                code_entry_code_type::JS,
            ),
        );
        CodeEntry::mark_ref_counted(entry);
        entry
    }

    #[inline]
    pub unsafe fn strings(this: *mut Self) -> *mut StringsStorage { &raw mut (*this).function_and_resource_names_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilesCollection {
    pub resource_names_: StringsStorage,
    pub finished_profiles_: vector_unique_ptr_CpuProfile,
    pub profiler_: *mut CpuProfiler,
    /// Accessed by VM thread and profile generator thread.
    pub current_profiles_: vector_unique_ptr_CpuProfile,
    pub current_profiles_mutex_: RecursiveMutex,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for CpuProfilesCollection {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfilesCollection) { CpuProfilesCollection::dtor(this) }
}

impl CpuProfilesCollection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        RecursiveMutex::dtor(&raw mut (*this).current_profiles_mutex_);
        vector_unique_ptr_CpuProfile::__Cr_dtor_e0bd6(&raw mut (*this).current_profiles_);
        vector_unique_ptr_CpuProfile::__Cr_dtor_e0bd6(&raw mut (*this).finished_profiles_);
        StringsStorage::dtor(&raw mut (*this).resource_names_);
    }

    #[inline]
    pub unsafe fn set_cpu_profiler(this: *mut Self, profiler: *mut CpuProfiler) { (*this).profiler_ = profiler; }

    #[inline]
    pub unsafe fn profiles(this: *mut Self) -> *mut vector_unique_ptr_CpuProfile { &raw mut (*this).finished_profiles_ }

    #[inline]
    pub unsafe fn GetName(this: *mut Self, name: internal_Tagged_c3d49<Name, Tagged_HeapObject>) -> *const i8 {
        StringsStorage::GetName_Tagged_Name(&raw mut (*this).resource_names_, name)
    }

    /// Limits the number of profiles that can be simultaneously collected.
    pub const kMaxSimultaneousProfiles: i32 = 100;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfileJSONSerializer {
    pub profile_: *mut CpuProfile,
    pub writer_: *mut OutputStreamWriter,
}

impl CpuProfileJSONSerializer {
    #[inline]
    pub unsafe fn new(profile: *mut CpuProfile) -> Self {
        Self { profile_: profile, writer_: std::ptr::null_mut::<OutputStreamWriter>() }
    }
}
