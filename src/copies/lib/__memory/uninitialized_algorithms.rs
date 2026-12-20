// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::include::cppgc::heap_statistics::{HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics};
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_platform::Task;
use crate::include::v8_profiler::CpuProfileDeoptInfo;
use crate::include::v8_wasm::CompiledWasmModule;
use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_5be59;
use crate::lib::__algorithm::in_out_result::__in_out_result;
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::move_iterator::{move_iterator, op_eq};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_string_view_ptr};
use crate::lib::__memory::allocator::{
    allocator, allocator_1ee2, allocator_772a, allocator_Local, allocator_pair_i32_String16,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_allocator_NameMap, allocator_traits_allocator_UniqueArray_i8,
    allocator_traits_allocator_string,
};
use crate::lib::__memory::destroy::{
    __Cr___allocator_destroy_T_T_T_48_db011, __allocator_destroy_0358, __allocator_destroy_06ea,
    __allocator_destroy_083f, __allocator_destroy_0e04, __allocator_destroy_1c11, __allocator_destroy_1dcd,
    __allocator_destroy_201a, __allocator_destroy_2346, __allocator_destroy_271a, __allocator_destroy_30dd,
    __allocator_destroy_3528, __allocator_destroy_35bf, __allocator_destroy_386a, __allocator_destroy_4381,
    __allocator_destroy_455e, __allocator_destroy_5394, __allocator_destroy_5752, __allocator_destroy_5dec,
    __allocator_destroy_6829, __allocator_destroy_6a66, __allocator_destroy_6c2e, __allocator_destroy_6f18,
    __allocator_destroy_6f8c, __allocator_destroy_874b, __allocator_destroy_8837, __allocator_destroy_8e49,
    __allocator_destroy_8e67, __allocator_destroy_9aaa, __allocator_destroy_9fd7, __allocator_destroy_a53f,
    __allocator_destroy_a797, __allocator_destroy_a851, __allocator_destroy_a938, __allocator_destroy_ab7d,
    __allocator_destroy_ae90, __allocator_destroy_allocator_Chunk_d555, __allocator_destroy_allocator_Entry_ff4c,
    __allocator_destroy_allocator_Local_137a, __allocator_destroy_allocator_Locale_2c25,
    __allocator_destroy_allocator_Part_Part_ptr_Part_ptr, __allocator_destroy_b9b0, __allocator_destroy_c086,
    __allocator_destroy_c097, __allocator_destroy_c882, __allocator_destroy_eb28, __allocator_destroy_f124,
    __allocator_destroy_f511, __allocator_destroy_ff9b,
};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_0d1d, _AllocatorDestroyRangeReverse_0e3e, _AllocatorDestroyRangeReverse_1254,
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_1f3a, _AllocatorDestroyRangeReverse_25e3,
    _AllocatorDestroyRangeReverse_28cc, _AllocatorDestroyRangeReverse_2c07, _AllocatorDestroyRangeReverse_3032,
    _AllocatorDestroyRangeReverse_3624, _AllocatorDestroyRangeReverse_362c, _AllocatorDestroyRangeReverse_41dc,
    _AllocatorDestroyRangeReverse_42b3, _AllocatorDestroyRangeReverse_44dd, _AllocatorDestroyRangeReverse_54c5,
    _AllocatorDestroyRangeReverse_5547, _AllocatorDestroyRangeReverse_5dbb, _AllocatorDestroyRangeReverse_62fe,
    _AllocatorDestroyRangeReverse_70a9, _AllocatorDestroyRangeReverse_7606, _AllocatorDestroyRangeReverse_8016,
    _AllocatorDestroyRangeReverse_84db, _AllocatorDestroyRangeReverse_906b, _AllocatorDestroyRangeReverse_9405,
    _AllocatorDestroyRangeReverse_98d5, _AllocatorDestroyRangeReverse_a3b7, _AllocatorDestroyRangeReverse_a5f8,
    _AllocatorDestroyRangeReverse_a9c7, _AllocatorDestroyRangeReverse_ae76,
    _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr, _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr,
    _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr, _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr,
    _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr, _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr,
    _AllocatorDestroyRangeReverse_allocator_string_string_ptr, _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr,
    _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr, _AllocatorDestroyRangeReverse_b4e1,
    _AllocatorDestroyRangeReverse_b52f, _AllocatorDestroyRangeReverse_b8e0, _AllocatorDestroyRangeReverse_bb55,
    _AllocatorDestroyRangeReverse_d407, _AllocatorDestroyRangeReverse_d4e8, _AllocatorDestroyRangeReverse_d753,
    _AllocatorDestroyRangeReverse_dd4f, _AllocatorDestroyRangeReverse_e20c, _AllocatorDestroyRangeReverse_e708,
    _AllocatorDestroyRangeReverse_e735, _AllocatorDestroyRangeReverse_e867, _AllocatorDestroyRangeReverse_ed30,
    _AllocatorDestroyRangeReverse_f265, _AllocatorDestroyRangeReverse_f658, _AllocatorDestroyRangeReverse_fb76,
    _AllocatorDestroyRangeReverse_fb8e, __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9,
    __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed,
    __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e917b,
    __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b6c3f, __always_false,
    __uninitialized_default_construct_Lambda, __uninitialized_move_Lambda,
    __uninitialized_value_construct_n_4c7f_Lambda, __uninitialized_value_construct_n_Lambda, uninitialized_move_Lambda,
};
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_DictionaryValue};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_i32_50d3};
use crate::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_5909f, __Cr___exception_guard_noexceptions_Lambda_6f709,
    __Cr___exception_guard_noexceptions_Lambda_741fb, __Cr___exception_guard_noexceptions_Lambda_ba5be,
    __Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions,
};
use crate::lib::__utility::pair::{
    pair, pair_Global_Context_const_i8_ptr, pair_const_string_const_string, pair_span_const_u8_span_const_u8,
    pair_u32_CallTargetVector,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::regex::__state_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::common::unicode::locid::Locale;
use crate::lib::third_party::icu::source::common::unicode::unistr::UnicodeString;
use crate::lib::unordered_map::unordered_map_9342;
use crate::src::base::small_vector::base_kInlineSize_b0ac7;
use crate::src::base::threaded_list::ThreadedListBase_LessEqualConstraint_EmptyBase;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::code_comments::CodeCommentEntry;
use crate::src::codegen::compiler::DeferredFinalizationJobData;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::debug::debug_coverage::{CoverageFunction, CoverageScript};
use crate::src::debug::debug_evaluate::DebugEvaluate_ContextBuilder_ContextChainElement;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::diagnostics::objects_printer::StackTraceDebugDetails;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::handles::handles::Handle;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::sweeper::SweepingState_SweptPageState;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::safepoint::PerClientSafepointData;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyChunk;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl_ProfileDescriptor;
use crate::src::inspector::value_mirror::{EntryMirror, InternalPropertyMirror, PrivatePropertyMirror, PropertyMirror};
use crate::src::json::json_parser::JsonProperty;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner_DelayedEntry;
use crate::src::maglev::hamt::HAMT;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::js_date_time_format::{PatternData, PatternItem, PatternMap};
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer_Name;
use crate::src::parsing::scanner_character_streams::Utf8ExternalStreamingStream_Chunk;
use crate::src::regexp::regexp_ast::Interval;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::wasm::baseline::liftoff_compiler::DebugSideTableBuilder_EntryBuilder;
use crate::src::wasm::function_compiler::{WasmCompilationResult, WasmCompilationUnit};
use crate::src::wasm::fuzzing::random_module_generation::ExportData;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::UnpublishedWasmCode;
use crate::src::wasm::wasm_debug::{DebugInfoImpl_CachedDebuggingCode, DebugSideTable_Entry};
use crate::src::wasm::wasm_engine::{WasmEngine_LogOutstandingCodesForIsolate_ScriptData, WeakScriptHandle};
use crate::src::wasm::wasm_module::{AdaptiveMap, WireBytesRef};
use crate::src::wasm::wasm_serialization::DeserializationUnit;

// uninitialized_default_construct

#[inline]
pub unsafe fn __uninitialized_default_construct_Vector_const_u8_8630(
    mut __first: *mut base_Vector_d161b<u8>,
    __last: *mut base_Vector_d161b<u8>,
) -> *mut base_Vector_d161b<u8> {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_ba5be);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<base_Vector_d161b<u8>>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<base_Vector_d161b<u8>> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, base_Vector_d161b::<u8>::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_ba5be::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Name_Name_ptr_Name_ptr(
    mut __first: *mut FuncNameInferrer_Name,
    __last: *mut FuncNameInferrer_Name,
) -> *mut FuncNameInferrer_Name {
    let mut idx = __first;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<FuncNameInferrer_Name>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<FuncNameInferrer_Name>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<FuncNameInferrer_Name> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while idx != __last {
        rt::new_at(idx, FuncNameInferrer_Name::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<FuncNameInferrer_Name>>::__complete(
        &raw mut guard,
    );
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Handle_Object_68ed(
    mut __first: *mut Handle<Object>,
    __last: *mut Handle<Object>,
) -> *mut Handle<Object> {
    let mut idx = __first;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5909f);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<Handle<Object>>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<Handle<Object>> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, Handle::<Object>::new());
        idx = idx.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_5909f::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_JsonProperty_aeb0(
    mut __first: *mut JsonProperty,
    __last: *mut JsonProperty,
) -> *mut JsonProperty {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<JsonProperty>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<JsonProperty>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<JsonProperty> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, JsonProperty::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<JsonProperty>>::__complete(
        &raw mut guard,
    );
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr(
    mut __first: *mut OpIndex,
    __last: *mut OpIndex,
) -> *mut OpIndex {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<OpIndex>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<OpIndex>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<OpIndex> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, OpIndex::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<OpIndex>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_Interval_853e(
    mut __first: *mut Interval,
    __last: *mut Interval,
) -> *mut Interval {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<Interval>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<Interval>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<Interval> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, Interval::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<Interval>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_default_construct_ValueType_55a1(
    mut __first: *mut ValueType,
    __last: *mut ValueType,
) -> *mut ValueType {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_default_construct_Lambda<ValueType>>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_default_construct_Lambda<ValueType>>(
        &raw mut guard,
        __uninitialized_default_construct_Lambda::<ValueType> { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while idx != __last {
        rt::new_at(idx, ValueType::new());
        idx = idx.add(1);
    }
    __exception_guard_noexceptions::<__uninitialized_default_construct_Lambda<ValueType>>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn uninitialized_default_construct_Vector_const_u8_ptr(
    __first: *mut base_Vector_d161b<u8>,
    __last: *mut base_Vector_d161b<u8>,
) {
    __uninitialized_default_construct_Vector_const_u8_8630(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Name_ptr(
    __first: *mut FuncNameInferrer_Name,
    __last: *mut FuncNameInferrer_Name,
) {
    __uninitialized_default_construct_Name_Name_ptr_Name_ptr(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Handle_Object_ptr(
    __first: *mut Handle<Object>,
    __last: *mut Handle<Object>,
) {
    __uninitialized_default_construct_Handle_Object_68ed(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_JsonProperty_ptr(__first: *mut JsonProperty, __last: *mut JsonProperty) {
    __uninitialized_default_construct_JsonProperty_aeb0(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_OpIndex_ptr(__first: *mut OpIndex, __last: *mut OpIndex) {
    __uninitialized_default_construct_OpIndex_OpIndex_ptr_OpIndex_ptr(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_Interval_ptr(__first: *mut Interval, __last: *mut Interval) {
    __uninitialized_default_construct_Interval_853e(__first, __last);
}

#[inline]
pub unsafe fn uninitialized_default_construct_ValueType_ptr(__first: *mut ValueType, __last: *mut ValueType) {
    __uninitialized_default_construct_ValueType_55a1(__first, __last);
}

// uninitialized_value_construct_n

#[inline]
pub unsafe fn __uninitialized_value_construct_n_3266(
    mut __first: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    mut __n: usize,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    let mut idx = __first;
    let mut guard = rt::room!(
        __exception_guard_noexceptions<
            __uninitialized_value_construct_n_Lambda<ThreadedListBase_LessEqualConstraint_EmptyBase>,
        >
    );
    __Cr___make_exception_guard_T_135_366b1::<
        __uninitialized_value_construct_n_Lambda<ThreadedListBase_LessEqualConstraint_EmptyBase>,
    >(
        &raw mut guard,
        __uninitialized_value_construct_n_Lambda::<ThreadedListBase_LessEqualConstraint_EmptyBase> {
            __first: &raw mut __first,
            __idx: &raw mut idx,
        },
    );
    while __n > 0 {
        ThreadedListBase_LessEqualConstraint_EmptyBase::ctor(idx);
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<
        __uninitialized_value_construct_n_Lambda<ThreadedListBase_LessEqualConstraint_EmptyBase>,
    >::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn __uninitialized_value_construct_n_4c7f(
    mut __first: *mut HAMT<*mut ValueNode, Range>,
    mut __n: usize,
) -> *mut HAMT<*mut ValueNode, Range> {
    let mut idx = __first;
    let mut guard = rt::room!(__exception_guard_noexceptions<__uninitialized_value_construct_n_4c7f_Lambda>);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_value_construct_n_4c7f_Lambda>(
        &raw mut guard,
        __uninitialized_value_construct_n_4c7f_Lambda { __first: &raw mut __first, __idx: &raw mut idx },
    );
    while __n > 0 {
        rt::new_at(idx, HAMT::<*mut ValueNode, Range>::new());
        idx = idx.add(1);
        __n -= 1;
    }
    __exception_guard_noexceptions::<__uninitialized_value_construct_n_4c7f_Lambda>::__complete(&raw mut guard);
    idx
}

#[inline]
pub unsafe fn uninitialized_value_construct_n_b47f(
    __first: *mut ThreadedListBase_LessEqualConstraint_EmptyBase,
    __n: usize,
) -> *mut ThreadedListBase_LessEqualConstraint_EmptyBase {
    __uninitialized_value_construct_n_3266(__first, __n)
}

#[inline]
pub unsafe fn uninitialized_value_construct_n_b39c(
    __first: *mut HAMT<*mut ValueNode, Range>,
    __n: usize,
) -> *mut HAMT<*mut ValueNode, Range> {
    __uninitialized_value_construct_n_4c7f(__first, __n)
}

// uninitialized_move

#[inline]
pub unsafe fn __uninitialized_move_ScriptData_72ab(
    mut __ifirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ilast: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    mut __ofirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    >,
) -> __in_out_result<
    *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_6f709);
    __Cr___make_exception_guard_T_135_366b1::<
        __uninitialized_move_Lambda<
            WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
            *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        >,
    >(
        &raw mut guard,
        __uninitialized_move_Lambda::<
            WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
            *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        > {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast
        && !__stop_moving.call::<WasmEngine_LogOutstandingCodesForIsolate_ScriptData>(&raw mut idx)
    {
        rt::new_at(
            idx,
            WasmEngine_LogOutstandingCodesForIsolate_ScriptData::new(uninitialized_move_Lambda::<
                *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
                *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
            >::call(
                &raw const __iter_move, __ifirst
            )),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_6f709::__complete(&raw mut guard);
    __in_out_result::<
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    > {
        __in_: __ifirst,
        __out_: idx,
    }
}

#[inline]
pub unsafe fn __uninitialized_move_TranslatedFrame_4cb4(
    mut __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    mut __ofirst: *mut TranslatedFrame,
    __stop_moving: __always_false,
    __iter_move: uninitialized_move_Lambda<*mut TranslatedFrame, *mut TranslatedFrame>,
) -> __in_out_result<*mut TranslatedFrame, *mut TranslatedFrame> {
    let mut idx = __ofirst;
    let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_741fb);
    __Cr___make_exception_guard_T_135_366b1::<__uninitialized_move_Lambda<TranslatedFrame, *mut TranslatedFrame>>(
        &raw mut guard,
        __uninitialized_move_Lambda::<TranslatedFrame, *mut TranslatedFrame> {
            __ofirst: &raw mut __ofirst,
            __idx: &raw mut idx,
            _of: std::marker::PhantomData,
        },
    );
    while __ifirst != __ilast && !__stop_moving.call::<TranslatedFrame>(&raw mut idx) {
        TranslatedFrame::ctor(
            idx,
            uninitialized_move_Lambda::<*mut TranslatedFrame, *mut TranslatedFrame>::call(
                &raw const __iter_move,
                __ifirst,
            ),
        );
        idx = idx.add(1);
        __ifirst = __ifirst.add(1);
    }
    __Cr___exception_guard_noexceptions_Lambda_741fb::__complete(&raw mut guard);
    __in_out_result::<*mut TranslatedFrame, *mut TranslatedFrame> { __in_: __ifirst, __out_: idx }
}

#[inline]
pub unsafe fn uninitialized_move_ScriptData_ptr_ScriptData_ptr(
    __ifirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ilast: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    __ofirst: *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
) -> *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData {
    let iter_move = uninitialized_move_Lambda::<
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
        *mut WasmEngine_LogOutstandingCodesForIsolate_ScriptData,
    > {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result =
        __uninitialized_move_ScriptData_72ab(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

#[inline]
pub unsafe fn uninitialized_move_0aff(
    __ifirst: *mut TranslatedFrame,
    __ilast: *mut TranslatedFrame,
    __ofirst: *mut TranslatedFrame,
) -> *mut TranslatedFrame {
    let iter_move = uninitialized_move_Lambda::<*mut TranslatedFrame, *mut TranslatedFrame> {
        _empty: 0,
        _of: std::marker::PhantomData,
    };
    let result =
        __uninitialized_move_TranslatedFrame_4cb4(__ifirst, __ilast, __ofirst, rt::zeroed!(__always_false), iter_move);
    result.__out_
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_f1f6(
    __alloc: *mut allocator<u16>,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_i8_ref_361(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u16_d38a(
    __alloc: *mut allocator<u16>,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u16,
) -> *mut u16 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u16_u16_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_i8_ref_361(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_u16_u16_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6337(
    __alloc: *mut allocator<UnicodeString>,
    mut __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    mut __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e735>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e735>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e735::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_ac07(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e735>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_i32_a6e3(
    __alloc: *mut allocator<i32>,
    mut __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    mut __first2: *mut i32,
) -> *mut i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_i32_i32_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(__first1, __last1) {
        allocator_traits::<allocator<i32>>::__Cr_construct_T_T_T_361_17111::<allocator<i32>, i32>(
            *__alloc,
            __first2,
            *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const __first1),
        );
        __tree_const_iterator_i32_50d3::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_i32_i32_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_044a(
    __alloc: *mut allocator<pair_const_string_const_string>,
    mut __first1: *const pair_const_string_const_string,
    __last1: *const pair_const_string_const_string,
    mut __first2: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_17d7>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_17d7>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_17d7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_construct_T_T_T_361_57261(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_17d7>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_3b68(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_string_string_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_6129b(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_74e9(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *const basic_string_view<i8, char_traits_i8>,
    __last1: *const basic_string_view<i8, char_traits_i8>,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_string_string_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f557(
    __alloc: *mut allocator<__Cr_unique_ptr_Task_abff1>,
    mut __first1: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __last1: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    mut __first2: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_54c5>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_54c5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_54c5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq::<__Cr_unique_ptr_Task_abff1>(&raw const __first1, &raw const __last1) {
        allocator_traits::<allocator<__Cr_unique_ptr_Task_abff1>>::__Cr_construct_T_T_T_361_827cb::<Task>(
            *__alloc,
            __first2,
            move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_deref_const_9ff97(
                &raw const __first1,
            ),
        );
        move_iterator::<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>::__Cr_op_inc_ce03f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_54c5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_44d6(
    __alloc: *mut allocator<vector_JsType>,
    mut __first1: *const vector_JsType,
    __last1: *const vector_JsType,
    mut __first2: *mut vector_JsType,
) -> *mut vector_JsType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d4e8>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d4e8>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_d4e8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<vector_JsType>>::construct_vector_u8_vector_u8_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d4e8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_8d93(
    __alloc: *mut allocator<u8>,
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_349b(
    __alloc: *mut allocator<u8>,
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_u8_c7e2(
    __alloc: *mut allocator<u8>,
    mut __first1: *const u16,
    __last1: *const u16,
    mut __first2: *mut u8,
) -> *mut u8 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_u8_u8_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<u8>>::construct_u8_u16_ref_0(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_u8_u8_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e954(
    __alloc: *mut allocator<PatternItem>,
    mut __first1: *const PatternItem,
    __last1: *const PatternItem,
    mut __first2: *mut PatternItem,
) -> *mut PatternItem {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3624>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3624>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3624::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<PatternItem>>::construct_PatternItem_PatternItem_ref_0(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3624>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_aa01(
    __alloc: *mut allocator<PatternMap>,
    mut __first1: *const PatternMap,
    __last1: *const PatternMap,
    mut __first2: *mut PatternMap,
) -> *mut PatternMap {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a5f8>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a5f8>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a5f8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<PatternMap>>::construct_PatternMap_PatternMap_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a5f8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_decf(
    __alloc: *mut allocator<MemoryPool_PooledVirtualMemory>,
    mut __first1: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __last1: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    mut __first2: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_98d5>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_98d5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_98d5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq::<MemoryPool_PooledVirtualMemory>(&raw const __first1, &raw const __last1) {
        allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(
            *__alloc,
            __first2,
            move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_deref_const_9ff97(
                &raw const __first1,
            ),
        );
        move_iterator::<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>::__Cr_op_inc_ce03f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_98d5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_f3bb(
    __alloc: *mut allocator<PooledPage>,
    mut __first1: move_iterator<__wrap_iter<*mut PooledPage>>,
    __last1: move_iterator<__wrap_iter<*mut PooledPage>>,
    mut __first2: *mut PooledPage,
) -> *mut PooledPage {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_bb55>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_bb55>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_bb55::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq::<PooledPage>(&raw const __first1, &raw const __last1) {
        allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(
            *__alloc,
            __first2,
            move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_deref_const_9ff97(&raw const __first1),
        );
        move_iterator::<__wrap_iter<*mut PooledPage>>::__Cr_op_inc_ce03f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_bb55>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4007(
    __alloc: *mut allocator<DeserializationUnit>,
    mut __first1: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __last1: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    mut __first2: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_25e3>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_25e3>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_25e3::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq::<DeserializationUnit>(&raw const __first1, &raw const __last1) {
        allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(
            *__alloc,
            __first2,
            move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_deref_const_9ff97(&raw const __first1),
        );
        move_iterator::<__wrap_iter<*mut DeserializationUnit>>::__Cr_op_inc_ce03f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_25e3>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_13c4(
    __alloc: *mut allocator<UnpublishedWasmCode>,
    mut __first1: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __last1: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    mut __first2: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e867>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e867>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e867::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !op_eq::<UnpublishedWasmCode>(&raw const __first1, &raw const __last1) {
        allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(
            *__alloc,
            __first2,
            move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_deref_const_9ff97(&raw const __first1),
        );
        move_iterator::<__wrap_iter<*mut UnpublishedWasmCode>>::__Cr_op_inc_ce03f(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e867>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_aac4(
    __alloc: *mut allocator<String16>,
    mut __first1: *const String16,
    __last1: *const String16,
    mut __first2: *mut String16,
) -> *mut String16 {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<String16>>::construct_String16_ptr(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_445f(
    p1: allocator<WasmCompilationUnit>,
    __first1: *mut WasmCompilationUnit,
    __last1: *mut WasmCompilationUnit,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    __Cr_copy_T_T_T_128_5be59::<WasmCompilationUnit, 7>(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_baf2(
    __alloc: *mut allocator<u16>,
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*mut i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_f1f6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u16>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u16>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u16_0f4a(
    __alloc: *mut allocator<u16>,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u16,
) -> *mut u16 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u16_d38a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u16>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u16>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ab65(
    __alloc: *mut allocator<UnicodeString>,
    __first1: *const UnicodeString,
    __last1: *const UnicodeString,
    __first2: *mut UnicodeString,
) -> *mut UnicodeString {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const UnicodeString>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_6337(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut UnicodeString>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<UnicodeString>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_i32_8e95(
    __alloc: *mut allocator<i32>,
    __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    __first2: *mut i32,
) -> *mut i32 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<__tree_const_iterator_i32_50d3>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_i32_a6e3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<i32>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_694b(
    __alloc: *mut allocator<pair_span_const_u8_span_const_u8>,
    __first1: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __last1: __wrap_iter<*const pair_span_const_u8_span_const_u8>,
    __first2: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_4158b::<*const pair_span_const_u8_span_const_u8>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_328_e917b::<pair_span_const_u8_span_const_u8>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_span_const_u8_span_const_u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_span_const_u8_span_const_u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0028(
    __alloc: *mut allocator<pair_const_string_const_string>,
    __first1: *const pair_const_string_const_string,
    __last1: *const pair_const_string_const_string,
    __first2: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const pair_const_string_const_string>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_044a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_const_string_const_string>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_const_string_const_string>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_8b3b(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const basic_string<i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_3b68(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_5bc5(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __wrap_iter<*const basic_string<i8>>,
    __last1: __wrap_iter<*const basic_string<i8>>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const basic_string<i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_3b68(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_fb62(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __wrap_iter_const_string_view_ptr,
    __last1: __wrap_iter_const_string_view_ptr,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_4158b::<*const basic_string_view<i8, char_traits_i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_f3e6(
    __alloc: *mut allocator<__Cr_unique_ptr_Task_abff1>,
    __first1: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __last1: move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>,
    __first2: *mut __Cr_unique_ptr_Task_abff1,
) -> *mut __Cr_unique_ptr_Task_abff1 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut __Cr_unique_ptr_Task_abff1>>>(
        __first1, __last1,
    );
    let result = __uninitialized_allocator_copy_impl_f557(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut __Cr_unique_ptr_Task_abff1>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<__Cr_unique_ptr_Task_abff1>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_11a0(
    __alloc: *mut allocator<vector_JsType>,
    __first1: *const vector_JsType,
    __last1: *const vector_JsType,
    __first2: *mut vector_JsType,
) -> *mut vector_JsType {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const vector_JsType>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_44d6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut vector_JsType>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<vector_JsType>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_a712(
    __alloc: *mut allocator<u8>,
    __first1: *const i8,
    __last1: *const i8,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_349b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_be6a(
    __alloc: *mut allocator<u8>,
    __first1: __wrap_iter<*mut i8>,
    __last1: __wrap_iter<*mut i8>,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_8d93(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_e5a3(
    __alloc: *mut allocator<u8>,
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_349b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_d3ba(
    __alloc: *mut allocator<u8>,
    __first1: __wrap_iter<*const u16>,
    __last1: __wrap_iter<*const u16>,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const u16>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_u8_c7e2(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_u8_9747(
    __alloc: allocator<u8>,
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
) -> *mut u8 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*mut u8>(__first1, __last1);
    let result = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b6c3f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u8>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<u8>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_55f9(
    __alloc: *mut allocator<PatternItem>,
    __first1: *const PatternItem,
    __last1: *const PatternItem,
    __first2: *mut PatternItem,
) -> *mut PatternItem {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const PatternItem>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e954(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PatternItem>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<PatternItem>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b896(
    __alloc: *mut allocator<PatternMap>,
    __first1: *const PatternMap,
    __last1: *const PatternMap,
    __first2: *mut PatternMap,
) -> *mut PatternMap {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const PatternMap>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_aa01(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PatternMap>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<PatternMap>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_17f8(
    __alloc: *mut allocator<MemoryPool_PooledVirtualMemory>,
    __first1: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __last1: move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    __first2: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<
        move_iterator<__wrap_iter<*mut MemoryPool_PooledVirtualMemory>>,
    >(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_decf(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut MemoryPool_PooledVirtualMemory>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<MemoryPool_PooledVirtualMemory>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_b6cf(
    __alloc: *mut allocator<PooledPage>,
    __first1: move_iterator<__wrap_iter<*mut PooledPage>>,
    __last1: move_iterator<__wrap_iter<*mut PooledPage>>,
    __first2: *mut PooledPage,
) -> *mut PooledPage {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut PooledPage>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_f3bb(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut PooledPage>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<PooledPage>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0752(
    __alloc: *mut allocator<DeserializationUnit>,
    __first1: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __last1: move_iterator<__wrap_iter<*mut DeserializationUnit>>,
    __first2: *mut DeserializationUnit,
) -> *mut DeserializationUnit {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut DeserializationUnit>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4007(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DeserializationUnit>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DeserializationUnit>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_934d(
    __alloc: *mut allocator<UnpublishedWasmCode>,
    __first1: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __last1: move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>,
    __first2: *mut UnpublishedWasmCode,
) -> *mut UnpublishedWasmCode {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8a49b::<move_iterator<__wrap_iter<*mut UnpublishedWasmCode>>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_13c4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut UnpublishedWasmCode>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<UnpublishedWasmCode>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_6ad0(
    __alloc: allocator<WasmCompilationUnit>,
    __first1: __wrap_iter<*mut WasmCompilationUnit>,
    __last1: __wrap_iter<*mut WasmCompilationUnit>,
    __first2: *mut WasmCompilationUnit,
) -> *mut WasmCompilationUnit {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut WasmCompilationUnit>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_445f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut WasmCompilationUnit>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<WasmCompilationUnit>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_80b4(
    __alloc: *mut allocator<String16>,
    __first1: *const String16,
    __last1: *const String16,
    __first2: *mut String16,
) -> *mut String16 {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const String16>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_aac4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut String16>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<String16>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0414(
    __alloc: *mut allocator<StackTraceDebugDetails>,
    __first: *mut StackTraceDebugDetails,
    __last: *mut StackTraceDebugDetails,
    mut __result: *mut StackTraceDebugDetails,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d407>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d407>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d407::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<StackTraceDebugDetails>>::construct_56ce(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d407>::__complete(&raw mut guard);
        __allocator_destroy_c097(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7627(
    __alloc: *mut allocator<HeapStatistics_PageStatistics>,
    __first: *mut HeapStatistics_PageStatistics,
    __last: *mut HeapStatistics_PageStatistics,
    mut __result: *mut HeapStatistics_PageStatistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_906b>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_906b>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_906b::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<HeapStatistics_PageStatistics>>::construct_PageStatistics_PageStatistics_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_906b>::__complete(&raw mut guard);
        __allocator_destroy_2346(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d750(
    __alloc: *mut allocator<HeapStatistics_SpaceStatistics>,
    __first: *mut HeapStatistics_SpaceStatistics,
    __last: *mut HeapStatistics_SpaceStatistics,
    mut __result: *mut HeapStatistics_SpaceStatistics,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5547>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5547>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5547::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<HeapStatistics_SpaceStatistics>>::construct_SpaceStatistics_2216(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5547>::__complete(&raw mut guard);
        __allocator_destroy_8e49(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_15cb(
    __alloc: *mut allocator<SweepingState_SweptPageState>,
    __first: *mut SweepingState_SweptPageState,
    __last: *mut SweepingState_SweptPageState,
    mut __result: *mut SweepingState_SweptPageState,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1254>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1254>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1254::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<SweepingState_SweptPageState>>::construct_SweptPageState_SweptPageState_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1254>::__complete(&raw mut guard);
        __allocator_destroy_5752(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_55a6(
    __alloc: *mut allocator_1ee2,
    __first: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    __last: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    mut __result: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_62fe>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_62fe>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_62fe::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_1ee2>::construct_15fd(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_62fe>::__complete(&raw mut guard);
        __Cr___allocator_destroy_T_T_T_48_db011::<MicrotaskQueue>(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Local_Local_ptr(
    __alloc: *mut allocator_Local,
    __first: *mut Worklist_Local<Tagged_HeapObject, 64>,
    __last: *mut Worklist_Local<Tagged_HeapObject, 64>,
    mut __result: *mut Worklist_Local<Tagged_HeapObject, 64>,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Local_Local_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Local_Local_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Local_Local_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_Local>::construct_Local_Local_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Local_Local_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Local_137a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Locale_Locale_ptr(
    __alloc: *mut allocator<Locale>,
    __first: *mut Locale,
    __last: *mut Locale,
    mut __result: *mut Locale,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Locale>>::construct_Locale_Locale_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Locale_Locale_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Locale_2c25(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8e02(
    __alloc: *mut allocator<UnicodeString>,
    __first: *mut UnicodeString,
    __last: *mut UnicodeString,
    mut __result: *mut UnicodeString,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e735>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e735>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e735::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnicodeString>>::construct_UnicodeString_UnicodeString_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e735>::__complete(&raw mut guard);
        __allocator_destroy_eb28(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_87f4(
    __alloc: *mut allocator<__state_i8>,
    __first: *mut __state_i8,
    __last: *mut __state_i8,
    mut __result: *mut __state_i8,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3032>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3032>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_3032::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<__state_i8>>::construct___state_i8___state_i8_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3032>::__complete(&raw mut guard);
        __allocator_destroy_b9b0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_df02(
    __alloc: *mut allocator_pair_i32_String16,
    __first: *mut pair<i32, String16>,
    __last: *mut pair<i32, String16>,
    mut __result: *mut pair<i32, String16>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d753>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d753>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d753::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_pair_i32_String16>::construct_c538(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d753>::__complete(&raw mut guard);
        __allocator_destroy_6a66(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc64(
    __alloc: *mut allocator<pair_u32_CallTargetVector>,
    __first: *mut pair_u32_CallTargetVector,
    __last: *mut pair_u32_CallTargetVector,
    mut __result: *mut pair_u32_CallTargetVector,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_fb8e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_fb8e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fb8e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair_u32_CallTargetVector>>::__Cr_construct_T_T_T_361_fbfa7::<
                { base_kInlineSize_b0ac7 },
                32,
            >(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_fb8e>::__complete(&raw mut guard);
        __allocator_destroy_ae90(*__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d770(
    __alloc: *mut allocator<pair_Global_Context_const_i8_ptr>,
    __first: *mut pair_Global_Context_const_i8_ptr,
    __last: *mut pair_Global_Context_const_i8_ptr,
    mut __result: *mut pair_Global_Context_const_i8_ptr,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0d1d>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0d1d>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0d1d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair_Global_Context_const_i8_ptr>>::construct_d72a(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0d1d>::__complete(&raw mut guard);
        __allocator_destroy_1c11(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ad76(
    __alloc: *mut allocator_772a,
    __first: *mut pair<String16, unique_ptr_DictionaryValue>,
    __last: *mut pair<String16, unique_ptr_DictionaryValue>,
    mut __result: *mut pair<String16, unique_ptr_DictionaryValue>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_70a9>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_70a9>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_70a9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator_772a>::construct_8bf6(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_70a9>::__complete(&raw mut guard);
        __allocator_destroy_35bf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3c3(
    __alloc: *mut allocator<unordered_map_9342>,
    __first: *mut unordered_map_9342,
    __last: *mut unordered_map_9342,
    mut __result: *mut unordered_map_9342,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7606>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7606>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7606::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<unordered_map_9342>>::construct_3a20(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7606>::__complete(&raw mut guard);
        __allocator_destroy_c086(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5173(
    __alloc: *mut allocator<CompiledWasmModule>,
    __first: *mut CompiledWasmModule,
    __last: *mut CompiledWasmModule,
    mut __result: *mut CompiledWasmModule,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_fb76>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_fb76>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fb76::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CompiledWasmModule>>::construct_d91e(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_fb76>::__complete(&raw mut guard);
        __allocator_destroy_0e04(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dbfa(
    __alloc: *mut allocator<CpuProfileDeoptInfo>,
    __first: *mut CpuProfileDeoptInfo,
    __last: *mut CpuProfileDeoptInfo,
    mut __result: *mut CpuProfileDeoptInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_f658>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_f658>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f658::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CpuProfileDeoptInfo>>::construct_0efc(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_f658>::__complete(&raw mut guard);
        __allocator_destroy_6c2e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a3e8(
    __alloc: *mut allocator<UniqueArray<i8>>,
    __first: *mut UniqueArray<i8>,
    __last: *mut UniqueArray<i8>,
    mut __result: *mut UniqueArray<i8>,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_41dc>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_41dc>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_41dc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_UniqueArray_i8::construct_UniqueArray_i8_UniqueArray_i8_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_41dc>::__complete(&raw mut guard);
        __allocator_destroy_8837(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Part_Part_ptr(
    __alloc: *mut allocator<Part>,
    __first: *mut Part,
    __last: *mut Part,
    mut __result: *mut Part,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Part_Part_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Part_Part_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Part_Part_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Part>>::construct_Part_Part_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Part_Part_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Part_Part_ptr_Part_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ef46(
    __alloc: *mut allocator<PatternData>,
    __first: *mut PatternData,
    __last: *mut PatternData,
    mut __result: *mut PatternData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_2c07>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_2c07>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2c07::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternData>>::construct_PatternData_PatternData_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_2c07>::__complete(&raw mut guard);
        __allocator_destroy_3528(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f69a(
    __alloc: *mut allocator<PatternItem>,
    __first: *mut PatternItem,
    __last: *mut PatternItem,
    mut __result: *mut PatternItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3624>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3624>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_3624::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PatternItem>>::construct_PatternItem_PatternItem_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3624>::__complete(&raw mut guard);
        __allocator_destroy_f124(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_80a5(
    __alloc: *mut allocator<CodeCommentEntry>,
    __first: *mut CodeCommentEntry,
    __last: *mut CodeCommentEntry,
    mut __result: *mut CodeCommentEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b4e1>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b4e1>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b4e1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CodeCommentEntry>>::construct_CodeCommentEntry_42b9(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b4e1>::__complete(&raw mut guard);
        __allocator_destroy_9fd7(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d110(
    __alloc: *mut allocator<ContextWorklistPair>,
    __first: *mut ContextWorklistPair,
    __last: *mut ContextWorklistPair,
    mut __result: *mut ContextWorklistPair,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_44dd>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_44dd>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_44dd::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ContextWorklistPair>>::construct_ef01(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_44dd>::__complete(&raw mut guard);
        __allocator_destroy_ff9b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_92f2(
    __alloc: *mut allocator<CoverageFunction>,
    __first: *mut CoverageFunction,
    __last: *mut CoverageFunction,
    mut __result: *mut CoverageFunction,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_1f3a>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_1f3a>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_1f3a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CoverageFunction>>::construct_CoverageFunction_5936(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_1f3a>::__complete(&raw mut guard);
        __allocator_destroy_8e67(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5842(
    __alloc: *mut allocator<CoverageScript>,
    __first: *mut CoverageScript,
    __last: *mut CoverageScript,
    mut __result: *mut CoverageScript,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_0e3e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_0e3e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e3e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<CoverageScript>>::construct_CoverageScript_CoverageScript_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_0e3e>::__complete(&raw mut guard);
        __allocator_destroy_a53f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dcd5(
    __alloc: *mut allocator<DebugEvaluate_ContextBuilder_ContextChainElement>,
    __first: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    __last: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
    mut __result: *mut DebugEvaluate_ContextBuilder_ContextChainElement,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8016>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8016>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8016::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DebugEvaluate_ContextBuilder_ContextChainElement>>::construct_9fd4(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8016>::__complete(&raw mut guard);
        __allocator_destroy_a851(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c4ef(
    __alloc: *mut allocator<DeferredFinalizationJobData>,
    __first: *mut DeferredFinalizationJobData,
    __last: *mut DeferredFinalizationJobData,
    mut __result: *mut DeferredFinalizationJobData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ed30>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ed30>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ed30::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DeferredFinalizationJobData>>::construct_de0a(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ed30>::__complete(&raw mut guard);
        __allocator_destroy_5dec(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_414a(
    __alloc: *mut allocator<MemoryPool_PooledVirtualMemory>,
    __first: *mut MemoryPool_PooledVirtualMemory,
    __last: *mut MemoryPool_PooledVirtualMemory,
    mut __result: *mut MemoryPool_PooledVirtualMemory,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_98d5>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_98d5>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_98d5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<MemoryPool_PooledVirtualMemory>>::construct_e7a9(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_98d5>::__complete(&raw mut guard);
        __allocator_destroy_6f18(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8e3f(
    __alloc: *mut allocator<PerClientSafepointData>,
    __first: *mut PerClientSafepointData,
    __last: *mut PerClientSafepointData,
    mut __result: *mut PerClientSafepointData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a3b7>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a3b7>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a3b7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PerClientSafepointData>>::construct_c99c(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a3b7>::__complete(&raw mut guard);
        __allocator_destroy_1dcd(*__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_33a8(
    __alloc: *mut allocator<PooledPage>,
    __first: *mut PooledPage,
    __last: *mut PooledPage,
    mut __result: *mut PooledPage,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_bb55>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_bb55>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bb55::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PooledPage>>::construct_PooledPage_PooledPage_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_bb55>::__complete(&raw mut guard);
        __allocator_destroy_271a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr(
    __alloc: *mut allocator<Utf8ExternalStreamingStream_Chunk>,
    __first: *mut Utf8ExternalStreamingStream_Chunk,
    __last: *mut Utf8ExternalStreamingStream_Chunk,
    mut __result: *mut Utf8ExternalStreamingStream_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9>
        );
        __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9>(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Utf8ExternalStreamingStream_Chunk>>::construct_Chunk_Chunk_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr_efab9>::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_d555(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1fd3(
    __alloc: *mut allocator<VirtualMemory>,
    __first: *mut VirtualMemory,
    __last: *mut VirtualMemory,
    mut __result: *mut VirtualMemory,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e20c>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e20c>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e20c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<VirtualMemory>>::construct_VirtualMemory_VirtualMemory_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e20c>::__complete(&raw mut guard);
        __allocator_destroy_0358(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d6a2(
    __alloc: *mut allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>,
    __first: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __last: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    mut __result: *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_362c>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_362c>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_362c::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<LiveRangeAndNextUseProcessor_LoopUsedNodes>>::construct_LoopUsedNodes_LoopUsedNodes_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_362c>::__complete(&raw mut guard);
        __allocator_destroy_9aaa(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f73c(
    __alloc: *mut allocator<DebugSideTableBuilder_EntryBuilder>,
    __first: *mut DebugSideTableBuilder_EntryBuilder,
    __last: *mut DebugSideTableBuilder_EntryBuilder,
    mut __result: *mut DebugSideTableBuilder_EntryBuilder,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_dd4f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_dd4f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_dd4f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DebugSideTableBuilder_EntryBuilder>>::construct_EntryBuilder_EntryBuilder_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_dd4f>::__complete(&raw mut guard);
        __allocator_destroy_06ea(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_785f(
    __alloc: *mut allocator<WeakScriptHandle>,
    __first: *mut WeakScriptHandle,
    __last: *mut WeakScriptHandle,
    mut __result: *mut WeakScriptHandle,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9405>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9405>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9405::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<WeakScriptHandle>>::construct_WeakScriptHandle_69a7(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9405>::__complete(&raw mut guard);
        __allocator_destroy_c882(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_NameMap_NameMap_ptr(
    __alloc: *mut allocator<AdaptiveMap<WireBytesRef>>,
    __first: *mut AdaptiveMap<WireBytesRef>,
    __last: *mut AdaptiveMap<WireBytesRef>,
    mut __result: *mut AdaptiveMap<WireBytesRef>,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_NameMap::construct_NameMap_NameMap_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_NameMap_NameMap_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_a938(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e7f2(
    __alloc: *mut allocator<DebugInfoImpl_CachedDebuggingCode>,
    __first: *mut DebugInfoImpl_CachedDebuggingCode,
    __last: *mut DebugInfoImpl_CachedDebuggingCode,
    mut __result: *mut DebugInfoImpl_CachedDebuggingCode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e708>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e708>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e708::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DebugInfoImpl_CachedDebuggingCode>>::construct_3108(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e708>::__complete(&raw mut guard);
        __allocator_destroy_455e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator<DebugSideTable_Entry>,
    __first: *mut DebugSideTable_Entry,
    __last: *mut DebugSideTable_Entry,
    mut __result: *mut DebugSideTable_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(
            __exception_guard_noexceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed>
        );
        __Cr___make_exception_guard_T_135_366b1::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed>(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DebugSideTable_Entry>>::__Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_b3286(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_733ed>::__complete(&raw mut guard);
        __allocator_destroy_allocator_Entry_ff4c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4e58(
    __alloc: *mut allocator<DeserializationUnit>,
    __first: *mut DeserializationUnit,
    __last: *mut DeserializationUnit,
    mut __result: *mut DeserializationUnit,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_25e3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_25e3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_25e3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DeserializationUnit>>::construct_4ce1(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_25e3>::__complete(&raw mut guard);
        __allocator_destroy_30dd(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_45c2(
    __alloc: *mut allocator<UnpublishedWasmCode>,
    __first: *mut UnpublishedWasmCode,
    __last: *mut UnpublishedWasmCode,
    mut __result: *mut UnpublishedWasmCode,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e867>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e867>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e867::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<UnpublishedWasmCode>>::construct_a0cd(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e867>::__complete(&raw mut guard);
        __allocator_destroy_4381(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a35c(
    __alloc: *mut allocator<WasmCompilationResult>,
    __first: *mut WasmCompilationResult,
    __last: *mut WasmCompilationResult,
    mut __result: *mut WasmCompilationResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b8e0>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b8e0>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b8e0::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<WasmCompilationResult>>::construct_1e72(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b8e0>::__complete(&raw mut guard);
        __allocator_destroy_a797(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_24ff(
    __alloc: *mut allocator<ExportData>,
    __first: *mut ExportData,
    __last: *mut ExportData,
    mut __result: *mut ExportData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5dbb>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5dbb>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5dbb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ExportData>>::construct_ExportData_ExportData_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5dbb>::__complete(&raw mut guard);
        __allocator_destroy_6829(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c868(
    __alloc: *mut allocator<DefaultForegroundTaskRunner_DelayedEntry>,
    __first: *mut DefaultForegroundTaskRunner_DelayedEntry,
    __last: *mut DefaultForegroundTaskRunner_DelayedEntry,
    mut __result: *mut DefaultForegroundTaskRunner_DelayedEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ae76>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ae76>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ae76::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DefaultForegroundTaskRunner_DelayedEntry>>::construct_DelayedEntry_DelayedEntry_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ae76>::__complete(&raw mut guard);
        __allocator_destroy_083f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7f3b(
    __alloc: *mut allocator<EntryMirror>,
    __first: *mut EntryMirror,
    __last: *mut EntryMirror,
    mut __result: *mut EntryMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_42b3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_42b3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_42b3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<EntryMirror>>::construct_EntryMirror_EntryMirror_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_42b3>::__complete(&raw mut guard);
        __allocator_destroy_f511(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1047(
    __alloc: *mut allocator<DisassemblyChunk>,
    __first: *mut DisassemblyChunk,
    __last: *mut DisassemblyChunk,
    mut __result: *mut DisassemblyChunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a9c7>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a9c7>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a9c7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DisassemblyChunk>>::construct_DisassemblyChunk_0002(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a9c7>::__complete(&raw mut guard);
        __allocator_destroy_6f8c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8967(
    __alloc: *mut allocator<InternalPropertyMirror>,
    __first: *mut InternalPropertyMirror,
    __last: *mut InternalPropertyMirror,
    mut __result: *mut InternalPropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b52f>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b52f>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b52f::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<InternalPropertyMirror>>::construct_1220(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b52f>::__complete(&raw mut guard);
        __allocator_destroy_ab7d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_bc23(
    __alloc: *mut allocator<PrivatePropertyMirror>,
    __first: *mut PrivatePropertyMirror,
    __last: *mut PrivatePropertyMirror,
    mut __result: *mut PrivatePropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_84db>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_84db>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_84db::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PrivatePropertyMirror>>::construct_41d2(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_84db>::__complete(&raw mut guard);
        __allocator_destroy_386a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_23ab(
    __alloc: *mut allocator<PropertyMirror>,
    __first: *mut PropertyMirror,
    __last: *mut PropertyMirror,
    mut __result: *mut PropertyMirror,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_f265>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_f265>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_f265::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PropertyMirror>>::construct_PropertyMirror_PropertyMirror_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_f265>::__complete(&raw mut guard);
        __allocator_destroy_874b(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_String16_String16_ptr(
    __alloc: *mut allocator<String16>,
    __first: *mut String16,
    __last: *mut String16,
    mut __result: *mut String16,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_String16_String16_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<String16>>::construct_String16_String16_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_String16_String16_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_201a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3144(
    __alloc: *mut allocator<V8ProfilerAgentImpl_ProfileDescriptor>,
    __first: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    __last: *mut V8ProfilerAgentImpl_ProfileDescriptor,
    mut __result: *mut V8ProfilerAgentImpl_ProfileDescriptor,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_28cc>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_28cc>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_28cc::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<V8ProfilerAgentImpl_ProfileDescriptor>>::construct_071e(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_28cc>::__complete(&raw mut guard);
        __allocator_destroy_5394(__alloc, __first, __last);
    }
}
