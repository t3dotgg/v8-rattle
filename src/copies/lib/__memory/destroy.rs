//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_persistent_handle::{Global_ArrayBuffer, Global_Object, Global_String_, v8_Global_Script_12db9};
use crate::include::v8_profiler::CpuProfileDeoptInfo;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::regex::__state_i8;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::DeferredFinalizationJobData;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Chunk_1ecb3, __Cr_allocator_Chunk_35e99, __Cr_allocator_Chunk_8f89b, __Cr_allocator_Entry_6c963,
    __Cr_allocator_JsonContinuation_113fc, __Cr_allocator_JsonContinuation_82d90, allocator_1ee2, allocator_5d48,
    allocator_772a, allocator_CachedDebuggingCode, allocator_CodeCommentEntry, allocator_CompiledWasmModule,
    allocator_ContextChainElement, allocator_ContextWorklistPair, allocator_CoverageFunction, allocator_CoverageScript,
    allocator_CpuProfileDeoptInfo, allocator_DeferredFinalizationJobData, allocator_DelayedEntry,
    allocator_DeserializationUnit, allocator_DisassemblyChunk, allocator_EntryBuilder, allocator_EntryMirror,
    allocator_ExportData, allocator_Global_ArrayBuffer, allocator_Global_Object, allocator_Global_Script,
    allocator_Global_String_, allocator_InternalPropertyMirror, allocator_Local, allocator_Locale,
    allocator_LoopUsedNodes, allocator_NameMap, allocator_PageStatistics, allocator_Part, allocator_PatternData,
    allocator_PatternItem, allocator_PerClientSafepointData, allocator_PooledPage, allocator_PooledVirtualMemory,
    allocator_PrivatePropertyMirror, allocator_ProfileDescriptor, allocator_PropertyMirror, allocator_SpaceStatistics,
    allocator_StackTraceDebugDetails, allocator_String16, allocator_SweptPageState, allocator_UnicodeString,
    allocator_UniqueArray_i8, allocator_UnpublishedWasmCode, allocator_VirtualMemory, allocator_WasmCompilationResult,
    allocator_WeakScriptHandle, allocator___state_i8, allocator_pair_Global_Context_const_i8_ptr,
    allocator_pair_i32_String16, allocator_pair_u32_CallTargetVector,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Chunk_8fea3, __Cr_allocator_traits_allocator_Chunk_a11ac,
    __Cr_allocator_traits_allocator_Chunk_d3b97, __Cr_allocator_traits_allocator_Entry_384f0,
    __Cr_allocator_traits_allocator_JsonContinuation_050f1, __Cr_allocator_traits_allocator_JsonContinuation_29ba2,
    allocator_traits_07ac, allocator_traits_19f4, allocator_traits_1d0a,
    allocator_traits_allocator_CachedDebuggingCode, allocator_traits_allocator_CodeCommentEntry,
    allocator_traits_allocator_CompiledWasmModule, allocator_traits_allocator_ContextChainElement,
    allocator_traits_allocator_ContextWorklistPair, allocator_traits_allocator_CoverageFunction,
    allocator_traits_allocator_CoverageScript, allocator_traits_allocator_CpuProfileDeoptInfo,
    allocator_traits_allocator_DelayedEntry, allocator_traits_allocator_DeserializationUnit,
    allocator_traits_allocator_DisassemblyChunk, allocator_traits_allocator_EntryBuilder,
    allocator_traits_allocator_EntryMirror, allocator_traits_allocator_ExportData,
    allocator_traits_allocator_Global_ArrayBuffer, allocator_traits_allocator_Global_Object,
    allocator_traits_allocator_Global_Script, allocator_traits_allocator_Global_String_,
    allocator_traits_allocator_InternalPropertyMirror, allocator_traits_allocator_Local,
    allocator_traits_allocator_Locale, allocator_traits_allocator_LoopUsedNodes, allocator_traits_allocator_NameMap,
    allocator_traits_allocator_PageStatistics, allocator_traits_allocator_Part, allocator_traits_allocator_PatternData,
    allocator_traits_allocator_PatternItem, allocator_traits_allocator_PerClientSafepointData,
    allocator_traits_allocator_PooledPage, allocator_traits_allocator_PooledVirtualMemory,
    allocator_traits_allocator_PrivatePropertyMirror, allocator_traits_allocator_ProfileDescriptor,
    allocator_traits_allocator_PropertyMirror, allocator_traits_allocator_SpaceStatistics,
    allocator_traits_allocator_StackTraceDebugDetails, allocator_traits_allocator_String16,
    allocator_traits_allocator_SweptPageState, allocator_traits_allocator_UnicodeString,
    allocator_traits_allocator_UniqueArray_i8, allocator_traits_allocator_UnpublishedWasmCode,
    allocator_traits_allocator_VirtualMemory, allocator_traits_allocator_WasmCompilationResult,
    allocator_traits_allocator_WeakScriptHandle, allocator_traits_allocator___state_i8,
    allocator_traits_allocator_pair_i32_String16, allocator_traits_b77f, allocator_traits_b8eb, allocator_traits_df62,
};
use crate::src::copies::lib::__memory::construct_at::{
    __destroy_at_FrameSummary, __destroy_at_ScriptData, __destroy_at_TranslatedFrame,
};
use crate::src::copies::lib::__utility::pair::{
    pair_Global_Context_const_i8_ptr, pair_String16_5977, pair_i32_String16, pair_u32_CallTargetVector,
};
use crate::src::copies::lib::unordered_map::unordered_map_9342;
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::frames::FrameSummary;
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::{JsonParser_u16_JsonContinuation, JsonParser_u8_JsonContinuation};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::parsing::scanner_character_streams::{
    ChunkedStream_u16_Chunk, ChunkedStream_u8_Chunk, Utf8ExternalStreamingStream_Chunk,
};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry};
use crate::src::wasm::wasm_engine::{WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle};
use crate::src::wasm::wasm_module::NameMap;
use crate::src::wasm::wasm_serialization::DeserializationUnit;

#[inline]
pub unsafe fn __destroy_ScriptData_ptr(
    mut __first: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __last: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    while __first != __last {
        __destroy_at_ScriptData(__first);
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __destroy_FrameSummary_ptr(
    mut __first: *mut FrameSummary,
    __last: *mut FrameSummary,
) -> *mut FrameSummary {
    while __first != __last {
        __destroy_at_FrameSummary(__first);
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __destroy_TranslatedFrame_ptr(
    mut __first: *mut TranslatedFrame,
    __last: *mut TranslatedFrame,
) -> *mut TranslatedFrame {
    while __first != __last {
        __destroy_at_TranslatedFrame(__first);
        __first = __first.add(1);
    }
    __first
}

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_c097(
    __alloc: *mut allocator_StackTraceDebugDetails,
    mut __first: *mut StackTraceDebugDetails,
    __last: *mut StackTraceDebugDetails,
) {
    while __first != __last {
        allocator_traits_allocator_StackTraceDebugDetails::destroy_StackTraceDebugDetails_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2346(
    __alloc: *mut allocator_PageStatistics,
    mut __first: *mut HeapStatistics_PageStatistics,
    __last: *mut HeapStatistics_PageStatistics,
) {
    while __first != __last {
        allocator_traits_allocator_PageStatistics::destroy_PageStatistics_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8e49(
    __alloc: *mut allocator_SpaceStatistics,
    mut __first: *mut HeapStatistics_SpaceStatistics,
    __last: *mut HeapStatistics_SpaceStatistics,
) {
    while __first != __last {
        allocator_traits_allocator_SpaceStatistics::destroy_SpaceStatistics_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5752(
    __alloc: *mut allocator_SweptPageState,
    mut __first: *mut SweepingState_SweptPageState,
    __last: *mut SweepingState_SweptPageState,
) {
    while __first != __last {
        allocator_traits_allocator_SweptPageState::destroy_SweptPageState_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4a14(
    __alloc: *mut allocator_1ee2,
    mut __first: *mut BasicPersistent_MicrotaskQueue_1c92,
    __last: *mut BasicPersistent_MicrotaskQueue_1c92,
) {
    while __first != __last {
        allocator_traits_b8eb::destroy_b9ee(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Local_137a(
    __alloc: *mut allocator_Local,
    mut __first: *mut Worklist_Tagged_HeapObject_64_Local,
    __last: *mut Worklist_Tagged_HeapObject_64_Local,
) {
    while __first != __last {
        allocator_traits_allocator_Local::destroy_Local_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Locale_2c25(
    __alloc: *mut allocator_Locale,
    mut __first: *mut Locale,
    __last: *mut Locale,
) {
    while __first != __last {
        allocator_traits_allocator_Locale::destroy_Locale_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_eb28(
    __alloc: *mut allocator_UnicodeString,
    mut __first: *mut UnicodeString,
    __last: *mut UnicodeString,
) {
    while __first != __last {
        allocator_traits_allocator_UnicodeString::destroy_UnicodeString_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b9b0(
    __alloc: *mut allocator___state_i8,
    mut __first: *mut __state_i8,
    __last: *mut __state_i8,
) {
    while __first != __last {
        allocator_traits_allocator___state_i8::destroy___state_i8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6a66(
    __alloc: *mut allocator_pair_i32_String16,
    mut __first: *mut pair_i32_String16,
    __last: *mut pair_i32_String16,
) {
    while __first != __last {
        allocator_traits_allocator_pair_i32_String16::destroy_pair_i32_String16_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ae90(
    __alloc: *mut allocator_pair_u32_CallTargetVector,
    mut __first: *mut pair_u32_CallTargetVector,
    __last: *mut pair_u32_CallTargetVector,
) {
    while __first != __last {
        allocator_traits_df62::destroy_pair_u32_CallTargetVector_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1c11(
    __alloc: *mut allocator_pair_Global_Context_const_i8_ptr,
    mut __first: *mut pair_Global_Context_const_i8_ptr,
    __last: *mut pair_Global_Context_const_i8_ptr,
) {
    while __first != __last {
        allocator_traits_19f4::destroy_f992(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_35bf(
    __alloc: *mut allocator_772a,
    mut __first: *mut pair_String16_5977,
    __last: *mut pair_String16_5977,
) {
    while __first != __last {
        allocator_traits_1d0a::destroy_7ecc(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c086(
    __alloc: *mut allocator_5d48,
    mut __first: *mut unordered_map_9342,
    __last: *mut unordered_map_9342,
) {
    while __first != __last {
        allocator_traits_07ac::destroy_06e1(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0e04(
    __alloc: *mut allocator_CompiledWasmModule,
    mut __first: *mut CompiledWasmModule,
    __last: *mut CompiledWasmModule,
) {
    while __first != __last {
        allocator_traits_allocator_CompiledWasmModule::destroy_CompiledWasmModule_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6c2e(
    __alloc: *mut allocator_CpuProfileDeoptInfo,
    mut __first: *mut CpuProfileDeoptInfo,
    __last: *mut CpuProfileDeoptInfo,
) {
    while __first != __last {
        allocator_traits_allocator_CpuProfileDeoptInfo::destroy_CpuProfileDeoptInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_efc1(
    __alloc: *mut allocator_Global_ArrayBuffer,
    mut __first: *mut Global_ArrayBuffer,
    __last: *mut Global_ArrayBuffer,
) {
    while __first != __last {
        allocator_traits_allocator_Global_ArrayBuffer::destroy_Global_ArrayBuffer_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_faca(
    __alloc: *mut allocator_Global_Object,
    mut __first: *mut Global_Object,
    __last: *mut Global_Object,
) {
    while __first != __last {
        allocator_traits_allocator_Global_Object::destroy_Global_Object_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_43b8(
    __alloc: *mut allocator_Global_String_,
    mut __first: *mut Global_String_,
    __last: *mut Global_String_,
) {
    while __first != __last {
        allocator_traits_allocator_Global_String_::destroy_Global_String__0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_3bba(
    __alloc: *mut allocator_Global_Script,
    mut __first: *mut v8_Global_Script_12db9,
    __last: *mut v8_Global_Script_12db9,
) {
    while __first != __last {
        allocator_traits_allocator_Global_Script::destroy_Global_Script_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8837(
    __alloc: *mut allocator_UniqueArray_i8,
    mut __first: *mut UniqueArray_i8,
    __last: *mut UniqueArray_i8,
) {
    while __first != __last {
        allocator_traits_allocator_UniqueArray_i8::destroy_UniqueArray_i8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Part_Part_ptr_Part_ptr(
    __alloc: *mut allocator_Part,
    mut __first: *mut Part,
    __last: *mut Part,
) {
    while __first != __last {
        allocator_traits_allocator_Part::destroy_Part_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_3528(
    __alloc: *mut allocator_PatternData,
    mut __first: *mut PatternData,
    __last: *mut PatternData,
) {
    while __first != __last {
        allocator_traits_allocator_PatternData::destroy_PatternData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f124(
    __alloc: *mut allocator_PatternItem,
    mut __first: *mut PatternItem,
    __last: *mut PatternItem,
) {
    while __first != __last {
        allocator_traits_allocator_PatternItem::destroy_PatternItem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_08ee(
    __alloc: *mut __Cr_allocator_Chunk_8f89b,
    mut __first: *mut ChunkedStream_u8_Chunk,
    __last: *mut ChunkedStream_u8_Chunk,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Chunk_d3b97::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_cfd3(
    __alloc: *mut __Cr_allocator_Chunk_35e99,
    mut __first: *mut ChunkedStream_u16_Chunk,
    __last: *mut ChunkedStream_u16_Chunk,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Chunk_a11ac::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9fd7(
    __alloc: *mut allocator_CodeCommentEntry,
    mut __first: *mut CodeCommentEntry,
    __last: *mut CodeCommentEntry,
) {
    while __first != __last {
        allocator_traits_allocator_CodeCommentEntry::destroy_CodeCommentEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ff9b(
    __alloc: *mut allocator_ContextWorklistPair,
    mut __first: *mut ContextWorklistPair,
    __last: *mut ContextWorklistPair,
) {
    while __first != __last {
        allocator_traits_allocator_ContextWorklistPair::destroy_ContextWorklistPair_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8e67(
    __alloc: *mut allocator_CoverageFunction,
    mut __first: *mut CoverageFunction,
    __last: *mut CoverageFunction,
) {
    while __first != __last {
        allocator_traits_allocator_CoverageFunction::destroy_CoverageFunction_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a53f(
    __alloc: *mut allocator_CoverageScript,
    mut __first: *mut CoverageScript,
    __last: *mut CoverageScript,
) {
    while __first != __last {
        allocator_traits_allocator_CoverageScript::destroy_CoverageScript_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a851(
    __alloc: *mut allocator_ContextChainElement,
    mut __first: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) {
    while __first != __last {
        allocator_traits_allocator_ContextChainElement::destroy_ContextChainElement_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5dec(
    __alloc: *mut allocator_DeferredFinalizationJobData,
    mut __first: *mut DeferredFinalizationJobData,
    __last: *mut DeferredFinalizationJobData,
) {
    while __first != __last {
        allocator_traits_b77f::destroy_DeferredFinalizationJobData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d075(
    __alloc: *mut __Cr_allocator_JsonContinuation_113fc,
    mut __first: *mut JsonParser_u8_JsonContinuation,
    __last: *mut JsonParser_u8_JsonContinuation,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_JsonContinuation_29ba2::destroy_JsonContinuation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8226(
    __alloc: *mut __Cr_allocator_JsonContinuation_82d90,
    mut __first: *mut JsonParser_u16_JsonContinuation,
    __last: *mut JsonParser_u16_JsonContinuation,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_JsonContinuation_050f1::destroy_JsonContinuation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6f18(
    __alloc: *mut allocator_PooledVirtualMemory,
    mut __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
) {
    while __first != __last {
        allocator_traits_allocator_PooledVirtualMemory::destroy_PooledVirtualMemory_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1dcd(
    __alloc: *mut allocator_PerClientSafepointData,
    mut __first: *mut PerClientSafepointData,
    __last: *mut PerClientSafepointData,
) {
    while __first != __last {
        allocator_traits_allocator_PerClientSafepointData::destroy_PerClientSafepointData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_271a(
    __alloc: *mut allocator_PooledPage,
    mut __first: *mut PooledPage,
    __last: *mut PooledPage,
) {
    while __first != __last {
        allocator_traits_allocator_PooledPage::destroy_PooledPage_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_d555(
    __alloc: *mut __Cr_allocator_Chunk_1ecb3,
    mut __first: *mut Utf8ExternalStreamingStream_Chunk,
    __last: *mut Utf8ExternalStreamingStream_Chunk,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Chunk_8fea3::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0358(
    __alloc: *mut allocator_VirtualMemory,
    mut __first: *mut VirtualMemory,
    __last: *mut VirtualMemory,
) {
    while __first != __last {
        allocator_traits_allocator_VirtualMemory::destroy_VirtualMemory_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9aaa(
    __alloc: *mut allocator_LoopUsedNodes,
    mut __first: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) {
    while __first != __last {
        allocator_traits_allocator_LoopUsedNodes::destroy_LoopUsedNodes_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_06ea(
    __alloc: *mut allocator_EntryBuilder,
    mut __first: *mut DebugSideTableBuilder_EntryBuilder,
    __last: *mut DebugSideTableBuilder_EntryBuilder,
) {
    while __first != __last {
        allocator_traits_allocator_EntryBuilder::destroy_EntryBuilder_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c882(
    __alloc: *mut allocator_WeakScriptHandle,
    mut __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
) {
    while __first != __last {
        allocator_traits_allocator_WeakScriptHandle::destroy_WeakScriptHandle_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a938(
    __alloc: *mut allocator_NameMap,
    mut __first: *mut NameMap,
    __last: *mut NameMap,
) {
    while __first != __last {
        allocator_traits_allocator_NameMap::destroy_NameMap_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_455e(
    __alloc: *mut allocator_CachedDebuggingCode,
    mut __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    while __first != __last {
        allocator_traits_allocator_CachedDebuggingCode::destroy_CachedDebuggingCode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_ff4c(
    __alloc: *mut __Cr_allocator_Entry_6c963,
    mut __first: *mut DebugSideTable_Entry,
    __last: *mut DebugSideTable_Entry,
) {
    while __first != __last {
        __Cr_allocator_traits_allocator_Entry_384f0::destroy_Entry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_30dd(
    __alloc: *mut allocator_DeserializationUnit,
    mut __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
) {
    while __first != __last {
        allocator_traits_allocator_DeserializationUnit::destroy_DeserializationUnit_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4381(
    __alloc: *mut allocator_UnpublishedWasmCode,
    mut __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
) {
    while __first != __last {
        allocator_traits_allocator_UnpublishedWasmCode::destroy_UnpublishedWasmCode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a797(
    __alloc: *mut allocator_WasmCompilationResult,
    mut __first: *mut WasmCompilationResult,
    __last: *mut WasmCompilationResult,
) {
    while __first != __last {
        allocator_traits_allocator_WasmCompilationResult::destroy_WasmCompilationResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6829(
    __alloc: *mut allocator_ExportData,
    mut __first: *mut ExportData,
    __last: *mut ExportData,
) {
    while __first != __last {
        allocator_traits_allocator_ExportData::destroy_ExportData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_083f(
    __alloc: *mut allocator_DelayedEntry,
    mut __first: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __last: *mut DefaultForegroundTaskRunner_DelayedEntry,
) {
    while __first != __last {
        allocator_traits_allocator_DelayedEntry::destroy_DelayedEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f511(
    __alloc: *mut allocator_EntryMirror,
    mut __first: *mut EntryMirror,
    __last: *mut EntryMirror,
) {
    while __first != __last {
        allocator_traits_allocator_EntryMirror::destroy_EntryMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6f8c(
    __alloc: *mut allocator_DisassemblyChunk,
    mut __first: *mut DisassemblyChunk,
    __last: *mut DisassemblyChunk,
) {
    while __first != __last {
        allocator_traits_allocator_DisassemblyChunk::destroy_DisassemblyChunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ab7d(
    __alloc: *mut allocator_InternalPropertyMirror,
    mut __first: *mut InternalPropertyMirror,
    __last: *mut InternalPropertyMirror,
) {
    while __first != __last {
        allocator_traits_allocator_InternalPropertyMirror::destroy_InternalPropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_386a(
    __alloc: *mut allocator_PrivatePropertyMirror,
    mut __first: *mut PrivatePropertyMirror,
    __last: *mut PrivatePropertyMirror,
) {
    while __first != __last {
        allocator_traits_allocator_PrivatePropertyMirror::destroy_PrivatePropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_874b(
    __alloc: *mut allocator_PropertyMirror,
    mut __first: *mut PropertyMirror,
    __last: *mut PropertyMirror,
) {
    while __first != __last {
        allocator_traits_allocator_PropertyMirror::destroy_PropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_201a(
    __alloc: *mut allocator_String16,
    mut __first: *mut String16,
    __last: *mut String16,
) {
    while __first != __last {
        allocator_traits_allocator_String16::destroy_String16_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5394(
    __alloc: *mut allocator_ProfileDescriptor,
    mut __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) {
    while __first != __last {
        allocator_traits_allocator_ProfileDescriptor::destroy_ProfileDescriptor_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn destroy_ScriptData_ptr(
    __first: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __last: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
) {
    __destroy_ScriptData_ptr(__first, __last);
}

#[inline]
pub unsafe fn destroy_FrameSummary_ptr(__first: *mut FrameSummary, __last: *mut FrameSummary) {
    __destroy_FrameSummary_ptr(__first, __last);
}

#[inline]
pub unsafe fn destroy_TranslatedFrame_ptr(__first: *mut TranslatedFrame, __last: *mut TranslatedFrame) {
    __destroy_TranslatedFrame_ptr(__first, __last);
}

#[inline]
pub unsafe fn destroy_n_FrameSummary_ptr_usize(mut __first: *mut FrameSummary, mut __n: usize) -> *mut FrameSummary {
    while __n > 0 {
        __destroy_at_FrameSummary(__first);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}
