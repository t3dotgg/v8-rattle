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
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_profiler::CpuProfileDeoptInfo;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__memory::allocator::{
    allocator, allocator_772a, allocator_Local, allocator_pair_i32_String16, allocator_pair_u32_CallTargetVector,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_allocator_NameMap, allocator_traits_allocator_UniqueArray_i8,
};
use crate::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
use crate::lib::__utility::pair::{pair, pair_Global_Context_const_i8_ptr};
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::list::__Cr_list_f801f;
use crate::lib::regex::__state_i8;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::unordered_map::unordered_map_9342;
use crate::src::base::small_vector::CallTargetVector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::DeferredFinalizationJobData;
use crate::src::copies::lib::__memory::construct_at::{
    __destroy_at_FrameSummary, __destroy_at_ScriptData, __destroy_at_TranslatedFrame,
};
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::frames::FrameSummary;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::JsonParser_JsonContinuation;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::parsing::scanner_character_streams::{ChunkedStream_Chunk, Utf8ExternalStreamingStream_Chunk};
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry};
use crate::src::wasm::wasm_engine::{WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle};
use crate::src::wasm::wasm_module::{AdaptiveMap, CallTarget, WireBytesRef};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_InstantiationInfo;
#[cfg(feature = "tests")]
use crate::test_::common::collector::Collector_Chunk;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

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

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_c097(
    __alloc: *mut allocator<StackTraceDebugDetails>,
    mut __first: *mut StackTraceDebugDetails,
    __last: *mut StackTraceDebugDetails,
) {
    while __first != __last {
        allocator_traits::<allocator<StackTraceDebugDetails>>::destroy_StackTraceDebugDetails_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2346(
    __alloc: *mut allocator<HeapStatistics_PageStatistics>,
    mut __first: *mut HeapStatistics_PageStatistics,
    __last: *mut HeapStatistics_PageStatistics,
) {
    while __first != __last {
        allocator_traits::<allocator<HeapStatistics_PageStatistics>>::destroy_PageStatistics_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8e49(
    __alloc: *mut allocator<HeapStatistics_SpaceStatistics>,
    mut __first: *mut HeapStatistics_SpaceStatistics,
    __last: *mut HeapStatistics_SpaceStatistics,
) {
    while __first != __last {
        allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::destroy_SpaceStatistics_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5752(
    __alloc: *mut allocator<SweepingState_SweptPageState>,
    mut __first: *mut SweepingState_SweptPageState,
    __last: *mut SweepingState_SweptPageState,
) {
    while __first != __last {
        allocator_traits::<allocator<SweepingState_SweptPageState>>::destroy_SweptPageState_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_79ddb<T: Copy>(
    __alloc: *mut allocator<BasicPersistent<T, StrongPersistentPolicy>>,
    mut __first: *mut BasicPersistent<T, StrongPersistentPolicy>,
    __last: *mut BasicPersistent<T, StrongPersistentPolicy>,
) {
    while __first != __last {
        allocator_traits::<allocator<BasicPersistent<T, StrongPersistentPolicy>>>::__Cr_destroy_T_T_372_d053b(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_db011<T: Copy>(
    __alloc: *mut allocator<BasicPersistent<T, WeakPersistentPolicy>>,
    mut __first: *mut BasicPersistent<T, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<T, WeakPersistentPolicy>,
) {
    while __first != __last {
        allocator_traits::<allocator<BasicPersistent<T, WeakPersistentPolicy>>>::__Cr_destroy_T_T_372_fc82f(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_aa3d3<T: Copy>(
    __alloc: *mut allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>,
    mut __first: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
    __last: *mut DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>,
) {
    while __first != __last {
        allocator_traits::<allocator<DictionaryEntry<__Cr_vector_a38e9<T, allocator<T>>>>>::__Cr_destroy_T_T_372_6c20b(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Local_137a(
    __alloc: *mut allocator_Local,
    mut __first: *mut Worklist_Local<Tagged_HeapObject, 64>,
    __last: *mut Worklist_Local<Tagged_HeapObject, 64>,
) {
    while __first != __last {
        allocator_traits::<allocator_Local>::destroy_Local_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Locale_2c25(
    __alloc: *mut allocator<Locale>,
    mut __first: *mut Locale,
    __last: *mut Locale,
) {
    while __first != __last {
        allocator_traits::<allocator<Locale>>::destroy_Locale_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_eb28(
    __alloc: *mut allocator<UnicodeString>,
    mut __first: *mut UnicodeString,
    __last: *mut UnicodeString,
) {
    while __first != __last {
        allocator_traits::<allocator<UnicodeString>>::destroy_UnicodeString_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_b9b0(
    __alloc: *mut allocator<__state_i8>,
    mut __first: *mut __state_i8,
    __last: *mut __state_i8,
) {
    while __first != __last {
        allocator_traits::<allocator<__state_i8>>::destroy___state_i8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_48745<T: Copy>(
    __alloc: *mut allocator<__Cr_list_f801f<T, allocator<T>>>,
    mut __first: *mut __Cr_list_f801f<T, allocator<T>>,
    __last: *mut __Cr_list_f801f<T, allocator<T>>,
) {
    while __first != __last {
        allocator_traits::<allocator<__Cr_list_f801f<T, allocator<T>>>>::__Cr_destroy_T_T_372_ffbc1(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6a66(
    __alloc: *mut allocator_pair_i32_String16,
    mut __first: *mut pair<i32, String16>,
    __last: *mut pair<i32, String16>,
) {
    while __first != __last {
        allocator_traits::<allocator_pair_i32_String16>::__Cr_destroy_T_T_372_e8af5(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ae90(
    __alloc: allocator_pair_u32_CallTargetVector,
    mut __first: *mut pair<u32, CallTargetVector>,
    __last: *mut pair<u32, CallTargetVector>,
) {
    while __first != __last {
        allocator_traits::<allocator_pair_u32_CallTargetVector>::__Cr_destroy_T_T_372_7636b::<u32, CallTarget, 4, 32>(
            __alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1c11(
    __alloc: *mut allocator<pair_Global_Context_const_i8_ptr>,
    mut __first: *mut pair_Global_Context_const_i8_ptr,
    __last: *mut pair_Global_Context_const_i8_ptr,
) {
    while __first != __last {
        allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::destroy_f992(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_35bf(
    __alloc: *mut allocator_772a,
    mut __first: *mut pair<String16, unique_ptr_DictionaryValue>,
    __last: *mut pair<String16, unique_ptr_DictionaryValue>,
) {
    while __first != __last {
        allocator_traits::<allocator_772a>::destroy_7ecc(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c086(
    __alloc: *mut allocator<unordered_map_9342>,
    mut __first: *mut unordered_map_9342,
    __last: *mut unordered_map_9342,
) {
    while __first != __last {
        allocator_traits::<allocator<unordered_map_9342>>::destroy_06e1(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_1470d<T: Copy, U: Copy>(
    __alloc: *mut allocator<T>,
    mut __first: *mut T,
    __last: *mut T,
) {
    while __first != __last {
        allocator_traits::<allocator<T>>::__Cr_destroy_T_T_372_58823::<U>(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn __allocator_destroy_allocator_InstantiationInfo_ref<T: Copy, U: Copy>(
    __alloc: *mut allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>,
    mut __first: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
    __last: *mut ParameterizedTestSuiteInfo_InstantiationInfo<T, U>,
) {
    while __first != __last {
        allocator_traits::<allocator<ParameterizedTestSuiteInfo_InstantiationInfo<T, U>>>::destroy_allocator_InstantiationInfo_ref(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0e04(
    __alloc: *mut allocator<CompiledWasmModule>,
    mut __first: *mut CompiledWasmModule,
    __last: *mut CompiledWasmModule,
) {
    while __first != __last {
        allocator_traits::<allocator<CompiledWasmModule>>::destroy_CompiledWasmModule_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6c2e(
    __alloc: *mut allocator<CpuProfileDeoptInfo>,
    mut __first: *mut CpuProfileDeoptInfo,
    __last: *mut CpuProfileDeoptInfo,
) {
    while __first != __last {
        allocator_traits::<allocator<CpuProfileDeoptInfo>>::destroy_CpuProfileDeoptInfo_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __Cr___allocator_destroy_T_T_T_48_f5db3<T: Copy>(
    __alloc: *mut allocator<Global<T>>,
    mut __first: *mut Global<T>,
    __last: *mut Global<T>,
) {
    while __first != __last {
        allocator_traits::<allocator<Global<T>>>::__Cr_destroy_T_T_372_58101(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8837(
    __alloc: *mut allocator<UniqueArray<i8>>,
    mut __first: *mut UniqueArray<i8>,
    __last: *mut UniqueArray<i8>,
) {
    while __first != __last {
        allocator_traits_allocator_UniqueArray_i8::destroy_UniqueArray_i8_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Part_Part_ptr_Part_ptr(
    __alloc: *mut allocator<Part>,
    mut __first: *mut Part,
    __last: *mut Part,
) {
    while __first != __last {
        allocator_traits::<allocator<Part>>::destroy_Part_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_3528(
    __alloc: *mut allocator<PatternData>,
    mut __first: *mut PatternData,
    __last: *mut PatternData,
) {
    while __first != __last {
        allocator_traits::<allocator<PatternData>>::destroy_PatternData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f124(
    __alloc: *mut allocator<PatternItem>,
    mut __first: *mut PatternItem,
    __last: *mut PatternItem,
) {
    while __first != __last {
        allocator_traits::<allocator<PatternItem>>::destroy_PatternItem_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_7352f<T: Copy>(
    __alloc: *mut allocator<ChunkedStream_Chunk<T>>,
    mut __first: *mut ChunkedStream_Chunk<T>,
    __last: *mut ChunkedStream_Chunk<T>,
) {
    while __first != __last {
        allocator_traits::<allocator<ChunkedStream_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_ed6bd(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9fd7(
    __alloc: *mut allocator<CodeCommentEntry>,
    mut __first: *mut CodeCommentEntry,
    __last: *mut CodeCommentEntry,
) {
    while __first != __last {
        allocator_traits::<allocator<CodeCommentEntry>>::destroy_CodeCommentEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[cfg(feature = "tests")]
#[inline]
pub unsafe fn __Cr___allocator_destroy_allocator_Chunk_ref_Chunk_ptr_Chunk_ptr_48_074a9<T: Copy>(
    __alloc: *mut allocator<Collector_Chunk<T>>,
    mut __first: *mut Collector_Chunk<T>,
    __last: *mut Collector_Chunk<T>,
) {
    while __first != __last {
        allocator_traits::<allocator<Collector_Chunk<T>>>::__Cr_destroy_allocator_Chunk_ref_Chunk_ptr_372_0e275(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ff9b(
    __alloc: *mut allocator<ContextWorklistPair>,
    mut __first: *mut ContextWorklistPair,
    __last: *mut ContextWorklistPair,
) {
    while __first != __last {
        allocator_traits::<allocator<ContextWorklistPair>>::destroy_ContextWorklistPair_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8e67(
    __alloc: *mut allocator<CoverageFunction>,
    mut __first: *mut CoverageFunction,
    __last: *mut CoverageFunction,
) {
    while __first != __last {
        allocator_traits::<allocator<CoverageFunction>>::destroy_CoverageFunction_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a53f(
    __alloc: *mut allocator<CoverageScript>,
    mut __first: *mut CoverageScript,
    __last: *mut CoverageScript,
) {
    while __first != __last {
        allocator_traits::<allocator<CoverageScript>>::destroy_CoverageScript_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a851(
    __alloc: *mut allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
    mut __first: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) {
    while __first != __last {
        allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::destroy_ContextChainElement_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5dec(
    __alloc: *mut allocator<DeferredFinalizationJobData>,
    mut __first: *mut DeferredFinalizationJobData,
    __last: *mut DeferredFinalizationJobData,
) {
    while __first != __last {
        allocator_traits::<allocator<DeferredFinalizationJobData>>::destroy_DeferredFinalizationJobData_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_JsonContinuation_ref<T: Copy>(
    __alloc: *mut allocator<JsonParser_JsonContinuation<T>>,
    mut __first: *mut JsonParser_JsonContinuation<T>,
    __last: *mut JsonParser_JsonContinuation<T>,
) {
    while __first != __last {
        allocator_traits::<allocator<JsonParser_JsonContinuation<T>>>::destroy_allocator_JsonContinuation_ref(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6f18(
    __alloc: *mut allocator<MemoryPool_PooledVirtualMemory>,
    mut __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
) {
    while __first != __last {
        allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::destroy_PooledVirtualMemory_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1dcd(
    __alloc: allocator<PerClientSafepointData>,
    mut __first: *mut PerClientSafepointData,
    __last: *mut PerClientSafepointData,
) {
    while __first != __last {
        allocator_traits::<allocator<PerClientSafepointData>>::destroy_PerClientSafepointData_0(__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_271a(
    __alloc: *mut allocator<PooledPage>,
    mut __first: *mut PooledPage,
    __last: *mut PooledPage,
) {
    while __first != __last {
        allocator_traits::<allocator<PooledPage>>::destroy_PooledPage_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Chunk_d555(
    __alloc: *mut allocator<Utf8ExternalStreamingStream_Chunk>,
    mut __first: *mut Utf8ExternalStreamingStream_Chunk,
    __last: *mut Utf8ExternalStreamingStream_Chunk,
) {
    while __first != __last {
        allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::destroy_Chunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_0358(
    __alloc: *mut allocator<VirtualMemory>,
    mut __first: *mut VirtualMemory,
    __last: *mut VirtualMemory,
) {
    while __first != __last {
        allocator_traits::<allocator<VirtualMemory>>::destroy_VirtualMemory_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9aaa(
    __alloc: *mut allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    mut __first: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) {
    while __first != __last {
        allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::destroy_LoopUsedNodes_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_06ea(
    __alloc: *mut allocator<DebugSideTableBuilder_EntryBuilder>,
    mut __first: *mut DebugSideTableBuilder_EntryBuilder,
    __last: *mut DebugSideTableBuilder_EntryBuilder,
) {
    while __first != __last {
        allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::destroy_EntryBuilder_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c882(
    __alloc: *mut allocator<WeakScriptHandle>,
    mut __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
) {
    while __first != __last {
        allocator_traits::<allocator<WeakScriptHandle>>::destroy_WeakScriptHandle_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a938(
    __alloc: *mut allocator<AdaptiveMap<WireBytesRef>>,
    mut __first: *mut AdaptiveMap<WireBytesRef>,
    __last: *mut AdaptiveMap<WireBytesRef>,
) {
    while __first != __last {
        allocator_traits_allocator_NameMap::destroy_NameMap_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_455e(
    __alloc: *mut allocator<DebugInfoImpl_CachedDebuggingCode>,
    mut __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    while __first != __last {
        allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::destroy_CachedDebuggingCode_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_ff4c(
    __alloc: *mut allocator<DebugSideTable_Entry>,
    mut __first: *mut DebugSideTable_Entry,
    __last: *mut DebugSideTable_Entry,
) {
    while __first != __last {
        allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_6dcad(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_30dd(
    __alloc: *mut allocator<DeserializationUnit>,
    mut __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
) {
    while __first != __last {
        allocator_traits::<allocator<DeserializationUnit>>::destroy_DeserializationUnit_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4381(
    __alloc: *mut allocator<UnpublishedWasmCode>,
    mut __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
) {
    while __first != __last {
        allocator_traits::<allocator<UnpublishedWasmCode>>::destroy_UnpublishedWasmCode_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a797(
    __alloc: *mut allocator<WasmCompilationResult>,
    mut __first: *mut WasmCompilationResult,
    __last: *mut WasmCompilationResult,
) {
    while __first != __last {
        allocator_traits::<allocator<WasmCompilationResult>>::destroy_WasmCompilationResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6829(
    __alloc: *mut allocator<ExportData>,
    mut __first: *mut ExportData,
    __last: *mut ExportData,
) {
    while __first != __last {
        allocator_traits::<allocator<ExportData>>::destroy_ExportData_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_083f(
    __alloc: *mut allocator<DefaultForegroundTaskRunner_DelayedEntry>,
    mut __first: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __last: *mut DefaultForegroundTaskRunner_DelayedEntry,
) {
    while __first != __last {
        allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::destroy_DelayedEntry_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f511(
    __alloc: *mut allocator<EntryMirror>,
    mut __first: *mut EntryMirror,
    __last: *mut EntryMirror,
) {
    while __first != __last {
        allocator_traits::<allocator<EntryMirror>>::destroy_EntryMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_6f8c(
    __alloc: *mut allocator<DisassemblyChunk>,
    mut __first: *mut DisassemblyChunk,
    __last: *mut DisassemblyChunk,
) {
    while __first != __last {
        allocator_traits::<allocator<DisassemblyChunk>>::destroy_DisassemblyChunk_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ab7d(
    __alloc: *mut allocator<InternalPropertyMirror>,
    mut __first: *mut InternalPropertyMirror,
    __last: *mut InternalPropertyMirror,
) {
    while __first != __last {
        allocator_traits::<allocator<InternalPropertyMirror>>::destroy_InternalPropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_386a(
    __alloc: *mut allocator<PrivatePropertyMirror>,
    mut __first: *mut PrivatePropertyMirror,
    __last: *mut PrivatePropertyMirror,
) {
    while __first != __last {
        allocator_traits::<allocator<PrivatePropertyMirror>>::destroy_PrivatePropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_874b(
    __alloc: *mut allocator<PropertyMirror>,
    mut __first: *mut PropertyMirror,
    __last: *mut PropertyMirror,
) {
    while __first != __last {
        allocator_traits::<allocator<PropertyMirror>>::destroy_PropertyMirror_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_201a(
    __alloc: *mut allocator<String16>,
    mut __first: *mut String16,
    __last: *mut String16,
) {
    while __first != __last {
        allocator_traits::<allocator<String16>>::destroy_String16_ptr(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5394(
    __alloc: *mut allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
    mut __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) {
    while __first != __last {
        allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::destroy_ProfileDescriptor_0(
            *__alloc, __first,
        );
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
