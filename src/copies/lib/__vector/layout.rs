//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::v8_profiler::CpuProfileDeoptInfo;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
    __Cr___split_buffer_size_layout_4213_b4213, __Cr___split_buffer_size_layout_bd5b_0bd5b, __split_buffer_42a7,
    __split_buffer_4cba, __split_buffer_Local_fcd1, __split_buffer_abb0, __split_buffer_size_layout_036c,
    __split_buffer_size_layout_04bf, __split_buffer_size_layout_04cf, __split_buffer_size_layout_0763,
    __split_buffer_size_layout_0989, __split_buffer_size_layout_0e92, __split_buffer_size_layout_125b,
    __split_buffer_size_layout_1c9b, __split_buffer_size_layout_20a4, __split_buffer_size_layout_289c,
    __split_buffer_size_layout_2cb1, __split_buffer_size_layout_2e5a, __split_buffer_size_layout_33ce,
    __split_buffer_size_layout_3769, __split_buffer_size_layout_3a54, __split_buffer_size_layout_3d76,
    __split_buffer_size_layout_3df8, __split_buffer_size_layout_3e7f, __split_buffer_size_layout_4203,
    __split_buffer_size_layout_4428, __split_buffer_size_layout_4c94, __split_buffer_size_layout_4d16,
    __split_buffer_size_layout_53b2, __split_buffer_size_layout_54b1, __split_buffer_size_layout_5ee9,
    __split_buffer_size_layout_7df4, __split_buffer_size_layout_809e, __split_buffer_size_layout_8d36,
    __split_buffer_size_layout_9778, __split_buffer_size_layout_9810, __split_buffer_size_layout_99f0,
    __split_buffer_size_layout_9a64, __split_buffer_size_layout_9ef1, __split_buffer_size_layout_a6a0,
    __split_buffer_size_layout_a7ff, __split_buffer_size_layout_afac, __split_buffer_size_layout_b226,
    __split_buffer_size_layout_bfaa, __split_buffer_size_layout_cd2b, __split_buffer_size_layout_ddd7,
    __split_buffer_size_layout_e3e8, __split_buffer_size_layout_e476, __split_buffer_size_layout_e656,
    __split_buffer_size_layout_f3c9, __split_buffer_size_layout_f651, __split_buffer_size_layout_f6fb,
};
use crate::lib::__utility::pair::{pair_Global_Context_const_i8_ptr, pair_u32_CallTargetVector};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Chunk_allocator_Chunk_71fcd, __Cr___vector_layout_Entry_allocator_Entry_94db6,
    __Cr___vector_layout_a0653, __vector_layout_0198, __vector_layout_0e0f, __vector_layout_102d, __vector_layout_21a0,
    __vector_layout_391c, __vector_layout_5424, __vector_layout_6b70, __vector_layout_6d66, __vector_layout_6f61,
    __vector_layout_8254, __vector_layout_8573, __vector_layout_8b47, __vector_layout_9db3,
    __vector_layout_CodeCommentEntry_ca72, __vector_layout_CoverageFunction_b168, __vector_layout_CoverageScript_bc35,
    __vector_layout_DelayedEntry_d287, __vector_layout_DisassemblyChunk_562c, __vector_layout_EntryBuilder_891b,
    __vector_layout_EntryMirror_bd7b, __vector_layout_ExportData_allocator_ExportData,
    __vector_layout_Local_allocator_Local, __vector_layout_Locale_allocator_Locale, __vector_layout_LoopUsedNodes_b945,
    __vector_layout_NameMap_allocator_NameMap, __vector_layout_PageStatistics_4102,
    __vector_layout_Part_allocator_Part, __vector_layout_PatternData_a42f, __vector_layout_PatternItem_e832,
    __vector_layout_PooledPage_allocator_PooledPage, __vector_layout_PropertyMirror_6d54,
    __vector_layout_SpaceStatistics_cb4d, __vector_layout_String16_allocator_String16,
    __vector_layout_SweptPageState_5d72, __vector_layout_UnicodeString_02e3, __vector_layout_UniqueArray_i8_783f,
    __vector_layout_VirtualMemory_62da, __vector_layout_WeakScriptHandle_006c,
    __vector_layout___state_i8_allocator___state_i8, __vector_layout_a394, __vector_layout_a831, __vector_layout_b7fc,
    __vector_layout_b829, __vector_layout_be8e, __vector_layout_c4ec, __vector_layout_e55f, __vector_layout_f9b4,
};
use crate::lib::regex::__state_i8;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::unordered_map::unordered_map_9342;
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::DeferredFinalizationJobData;
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
use crate::src::heap::heap::StrongRootAllocator_usize;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem};
use crate::src::objects::js_duration_format::Part;
use crate::src::parsing::scanner_character_streams::Utf8ExternalStreamingStream_Chunk;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{AdaptiveMap, WireBytesRef};
use crate::src::wasm::wasm_serialization::DeserializationUnit;

impl __vector_layout_6d66 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_6482_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<StackTraceDebugDetails>,
    ) {
        __split_buffer_size_layout_7df4::__relocate_StackTraceDebugDetails_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_7df4,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PageStatistics_4102 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_PageStatistics_e20f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<HeapStatistics_PageStatistics>,
    ) {
        __split_buffer_size_layout_3d76::__relocate_PageStatistics_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3d76,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SpaceStatistics_cb4d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_SpaceStatistics_c006_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<HeapStatistics_SpaceStatistics>,
    ) {
        __split_buffer_size_layout_0e92::__relocate_SpaceStatistics_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0e92,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_SweptPageState_5d72 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_SweptPageState_f89f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<SweepingState_SweptPageState>,
    ) {
        __split_buffer_size_layout_33ce::__relocate_SweptPageState_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_33ce,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_9db3 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_4cba_ref(this: *mut Self, __buffer: *mut __split_buffer_4cba) {
        __split_buffer_size_layout_2cb1::__relocate_BasicPersistent_MicrotaskQueue_1c92_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_2cb1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Local_allocator_Local {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Local_fcd1_ref(this: *mut Self, __buffer: *mut __split_buffer_Local_fcd1) {
        __split_buffer_size_layout_e476::__relocate_Local_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e476,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Locale_allocator_Locale {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Locale_3ef5_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Locale>,
    ) {
        __split_buffer_size_layout_e656::__relocate_Locale_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_e656,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_UnicodeString_02e3 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_UnicodeString_1a5f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<UnicodeString>,
    ) {
        __split_buffer_size_layout_4c94::__relocate_UnicodeString_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4c94,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout___state_i8_allocator___state_i8 {
    #[inline]
    pub unsafe fn __relocate___split_buffer___state_i8_34c1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<__state_i8>,
    ) {
        __split_buffer_size_layout_f6fb::__relocate___state_i8_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_f6fb,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_6b70 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_abb0_ref(this: *mut Self, __buffer: *mut __split_buffer_abb0) {
        __split_buffer_size_layout_9778::__relocate_pair_i32_String16_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_9778,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_391c {
    #[inline]
    pub unsafe fn __relocate___split_buffer_26ba_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<pair_u32_CallTargetVector>,
    ) {
        __split_buffer_size_layout_ddd7::__relocate_pair_u32_CallTargetVector_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_ddd7,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_c4ec {
    #[inline]
    pub unsafe fn __relocate___split_buffer_dac6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<pair_Global_Context_const_i8_ptr>,
    ) {
        __split_buffer_size_layout_cd2b::__relocate_pair_Global_Context_const_i8_ptr_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_cd2b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_5424 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_42a7_ref(this: *mut Self, __buffer: *mut __split_buffer_42a7) {
        __split_buffer_size_layout_4203::__relocate_pair_String16_5977_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4203,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_be8e {
    #[inline]
    pub unsafe fn __relocate___split_buffer_aa7f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<unordered_map_9342>,
    ) {
        __split_buffer_size_layout_0989::__relocate_unordered_map_9342_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0989,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_0198 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_e5d8_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CompiledWasmModule>,
    ) {
        __split_buffer_size_layout_f651::__relocate_CompiledWasmModule_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_f651,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8254 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_9379_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CpuProfileDeoptInfo>,
    ) {
        __split_buffer_size_layout_2e5a::__relocate_CpuProfileDeoptInfo_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_2e5a,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_UniqueArray_i8_783f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_UniqueArray_i8_63a7_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<UniqueArray<i8>>,
    ) {
        __split_buffer_size_layout_9a64::__relocate_UniqueArray_i8_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_9a64,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_Part_allocator_Part {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Part_1ed1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Part>,
    ) {
        __Cr___split_buffer_size_layout_bd5b_0bd5b::__relocate_Part_ptr_ref(
            __buffer as *mut __Cr___split_buffer_size_layout_bd5b_0bd5b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PatternData_a42f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_PatternData_6b9b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PatternData>,
    ) {
        __split_buffer_size_layout_4d16::__relocate_PatternData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4d16,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PatternItem_e832 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_PatternItem_3043_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PatternItem>,
    ) {
        __split_buffer_size_layout_a7ff::__relocate_PatternItem_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a7ff,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CodeCommentEntry_ca72 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_CodeCommentEntry_2d92_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CodeCommentEntry>,
    ) {
        __split_buffer_size_layout_afac::__relocate_CodeCommentEntry_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_afac,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b829 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_14f6_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ContextWorklistPair>,
    ) {
        __split_buffer_size_layout_809e::__relocate_ContextWorklistPair_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_809e,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CoverageFunction_b168 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_CoverageFunction_e9b9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CoverageFunction>,
    ) {
        __split_buffer_size_layout_1c9b::__relocate_CoverageFunction_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_1c9b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_CoverageScript_bc35 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_CoverageScript_e43c_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<CoverageScript>,
    ) {
        __split_buffer_size_layout_9810::__relocate_CoverageScript_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_9810,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_f9b4 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_9bcd_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DebugEvaluate_ContextBuilder_ContextChainElement>,
    ) {
        __split_buffer_size_layout_3e7f::__relocate_ContextChainElement_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3e7f,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_e55f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_2d6a_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DeferredFinalizationJobData>,
    ) {
        __split_buffer_size_layout_a6a0::__relocate_DeferredFinalizationJobData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_a6a0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8573 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_1b45_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>,
    ) {
        __split_buffer_size_layout_0763::__relocate_PooledVirtualMemory_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_0763,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_1b45_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<MemoryPool_PooledVirtualMemory>,
        __pivot: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        let result = __split_buffer_size_layout_0763::__relocate_with_pivot_PooledVirtualMemory_ptr(
            __buffer as *mut __split_buffer_size_layout_0763,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_21a0 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_41c9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PerClientSafepointData>,
    ) {
        __split_buffer_size_layout_289c::__relocate_PerClientSafepointData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_289c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PooledPage_allocator_PooledPage {
    #[inline]
    pub unsafe fn __relocate___split_buffer_PooledPage_0b7f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PooledPage>,
    ) {
        __split_buffer_size_layout_3a54::__relocate_PooledPage_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3a54,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_PooledPage_0b7f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PooledPage>,
        __pivot: *mut PooledPage,
    ) -> *mut PooledPage {
        let result = __split_buffer_size_layout_3a54::__relocate_with_pivot_PooledPage_ptr(
            __buffer as *mut __split_buffer_size_layout_3a54,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __Cr___vector_layout_Chunk_allocator_Chunk_71fcd {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Chunk_7c18_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<Utf8ExternalStreamingStream_Chunk>,
    ) {
        __split_buffer_size_layout_e3e8::__Cr___relocate_Chunk_ptr_ref_usize_ref_usize_ref_735b7(
            __buffer as *mut __split_buffer_size_layout_e3e8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_VirtualMemory_62da {
    #[inline]
    pub unsafe fn __relocate___split_buffer_VirtualMemory_e62f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<VirtualMemory>,
    ) {
        __split_buffer_size_layout_125b::__relocate_VirtualMemory_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_125b,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_LoopUsedNodes_b945 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_LoopUsedNodes_8c78_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    ) {
        __split_buffer_size_layout_53b2::__relocate_LoopUsedNodes_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_53b2,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EntryBuilder_891b {
    #[inline]
    pub unsafe fn __relocate___split_buffer_EntryBuilder_3e1b_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DebugSideTableBuilder_EntryBuilder>,
    ) {
        __split_buffer_size_layout_3df8::__relocate_EntryBuilder_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3df8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_WeakScriptHandle_006c {
    #[inline]
    pub unsafe fn __relocate___split_buffer_WeakScriptHandle_e936_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<WeakScriptHandle>,
    ) {
        __split_buffer_size_layout_b226::__relocate_WeakScriptHandle_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_b226,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_NameMap_allocator_NameMap {
    #[inline]
    pub unsafe fn __relocate___split_buffer_NameMap_f284_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<AdaptiveMap<WireBytesRef>>,
    ) {
        __split_buffer_size_layout_9ef1::__relocate_NameMap_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_9ef1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __Cr___vector_layout_Entry_allocator_Entry_94db6 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_Entry_72c9_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DebugSideTable_Entry>,
    ) {
        __split_buffer_size_layout_04bf::__Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_a8aa3(
            __buffer as *mut __split_buffer_size_layout_04bf,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_a831 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_f156_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DeserializationUnit>,
    ) {
        __split_buffer_size_layout_5ee9::__relocate_DeserializationUnit_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_5ee9,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_f156_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DeserializationUnit>,
        __pivot: *mut DeserializationUnit,
    ) -> *mut DeserializationUnit {
        let result = __split_buffer_size_layout_5ee9::__relocate_with_pivot_DeserializationUnit_ptr(
            __buffer as *mut __split_buffer_size_layout_5ee9,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_0e0f {
    #[inline]
    pub unsafe fn __relocate___split_buffer_f2d4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<UnpublishedWasmCode>,
    ) {
        __split_buffer_size_layout_3769::__relocate_UnpublishedWasmCode_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_3769,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_f2d4_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<UnpublishedWasmCode>,
        __pivot: *mut UnpublishedWasmCode,
    ) -> *mut UnpublishedWasmCode {
        let result = __split_buffer_size_layout_3769::__relocate_with_pivot_UnpublishedWasmCode_ptr(
            __buffer as *mut __split_buffer_size_layout_3769,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __vector_layout_a394 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_0c8f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<WasmCompilationResult>,
    ) {
        __split_buffer_size_layout_04cf::__relocate_WasmCompilationResult_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_04cf,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_ExportData_allocator_ExportData {
    #[inline]
    pub unsafe fn __relocate___split_buffer_ExportData_2e85_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<ExportData>,
    ) {
        __split_buffer_size_layout_bfaa::__relocate_ExportData_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_bfaa,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_DelayedEntry_d287 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_DelayedEntry_37ea_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DefaultForegroundTaskRunner_DelayedEntry>,
    ) {
        __split_buffer_size_layout_99f0::__relocate_DelayedEntry_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_99f0,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_EntryMirror_bd7b {
    #[inline]
    pub unsafe fn __relocate___split_buffer_EntryMirror_b11e_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<EntryMirror>,
    ) {
        __split_buffer_size_layout_8d36::__relocate_EntryMirror_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_8d36,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_DisassemblyChunk_562c {
    #[inline]
    pub unsafe fn __relocate___split_buffer_DisassemblyChunk_2e23_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DisassemblyChunk>,
    ) {
        __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422::__relocate_DisassemblyChunk_ptr_ref(
            __buffer as *mut __Cr___split_buffer_size_layout_2422_b58d1fcbf3b42422,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_102d {
    #[inline]
    pub unsafe fn __relocate___split_buffer_eba0_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<InternalPropertyMirror>,
    ) {
        __split_buffer_size_layout_036c::__relocate_InternalPropertyMirror_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_036c,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_6f61 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_b54f_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PrivatePropertyMirror>,
    ) {
        __Cr___split_buffer_size_layout_4213_b4213::__relocate_PrivatePropertyMirror_ptr_ref(
            __buffer as *mut __Cr___split_buffer_size_layout_4213_b4213,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_PropertyMirror_6d54 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_PropertyMirror_4230_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<PropertyMirror>,
    ) {
        __split_buffer_size_layout_54b1::__relocate_PropertyMirror_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_54b1,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_String16_allocator_String16 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_String16_0e32_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<String16>,
    ) {
        __split_buffer_size_layout_4428::__relocate_String16_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_4428,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_b7fc {
    #[inline]
    pub unsafe fn __relocate___split_buffer_6111_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<V8ProfilerAgentImpl_ProfileDescriptor>,
    ) {
        __split_buffer_size_layout_20a4::__relocate_ProfileDescriptor_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_20a4,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}

impl __vector_layout_8b47 {
    #[inline]
    pub unsafe fn __relocate_with_pivot___split_buffer_f9c1_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<DebugInfoImpl_CachedDebuggingCode>,
        __pivot: *mut DebugInfoImpl_CachedDebuggingCode,
    ) -> *mut DebugInfoImpl_CachedDebuggingCode {
        let result = __split_buffer_size_layout_f3c9::__relocate_with_pivot_CachedDebuggingCode_ptr(
            __buffer as *mut __split_buffer_size_layout_f3c9,
            __pivot,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
        result
    }
}

impl __Cr___vector_layout_a0653<usize, StrongRootAllocator_usize> {
    #[inline]
    pub unsafe fn __empty(this: *const Self) -> bool { (*this).__size_ == 0 }
}
