//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::gen_::src::inspector::protocol::Protocol::Value;
use crate::gen_::src::inspector::protocol::Runtime::PropertyPreview;
use crate::imports::{ctor_MeasureUnit_ref, icu_78_ctor_b53b6, icu_78_dtor_b2a7c, icu_78_op_assign_MeasureUnit_ref_d0cda};
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::LocalVector;
use crate::include::v8_message::Message;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::TaskRunner;
use crate::include::v8_script::Module;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, op_eq_partial_ordering,
    partial_ordering, strong_ordering, weak_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_3fde};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{shared_ptr, weak_ptr};
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3dab3, __Cr_unique_ptr_BackingStore_43bf7, __Cr_unique_ptr_Task_abff1, swap, unique_ptr_4834,
    unique_ptr_AllocationNode, unique_ptr_AsyncCompileJob, unique_ptr_BytecodeSequenceNode, unique_ptr_Calendar,
    unique_ptr_DateTimePatternGenerator, unique_ptr_DebugSideTable, unique_ptr_DictionaryValue,
    unique_ptr_DisassemblyCollectorImpl, unique_ptr_DomainDispatcher, unique_ptr_Global_Script, unique_ptr_IsolateInfo,
    unique_ptr_LiftoffFrameDescriptionForDeopt, unique_ptr_Location, unique_ptr_LogCodesTask,
    unique_ptr_NativeModuleInfo, unique_ptr_PageMemoryRegion, unique_ptr_ProtocolPromiseHandler, unique_ptr_Sample,
    unique_ptr_SimpleDateFormat, unique_ptr_V8ConsoleMessageStorage, unique_ptr_Value, unique_ptr_WasmCode,
    unique_ptr_b4f2, unique_ptr_i8_array,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_weak_ptr_NativeModule};
use crate::lib::__tree::__tree_iterator_8a06;
use crate::lib::__utility::integer_sequence::{
    __integer_sequence_usize, __integer_sequence_usize_0, __integer_sequence_usize_0_1,
};
use crate::lib::__utility::pair::{
    __Cr_pair_0767_40767, __Cr_pair_fn_void_ptr_6cd87, __Cr_pair_fn_void_ptr_77475, __get_pair_1, pair, pair_0776,
    pair_0cf4, pair_1afd, pair_2165, pair_3721, pair_3afd, pair_42fc, pair_5b45, pair_6dbd, pair_807c, pair_897a,
    pair_8f24, pair_9527, pair_968c, pair_DirectHandle_String__f64_ptr, pair_Global_Context_const_i8_ptr,
    pair_Handle_JSFunction_Handle_String_, pair_Handle_String__Handle_Map, pair_Isolate_ptr_3e0a,
    pair_MaybeDirectHandle_String__bool, pair_MaybeHandle_Code_BailoutReason, pair_Node_ptr_ZoneCompactSet_MapRef,
    pair_PropertyKey_809d, pair_SandboxChars_u32, pair_Tagged_Script_f480, pair_Tagged_String__i32,
    pair_V_Word32_V_HeapObject, pair_V_Word64_V_Word64, pair_cad7, pair_cca7, pair_const_MapRef_ZoneVector_MapRef,
    pair_const_String16_041c, pair_const_i32_534b, pair_const_i32_71f1, pair_const_i32_Global_Value,
    pair_const_i32_Handle_ScopeInfo, pair_const_i32_Tagged_ScopeInfo, pair_const_pair_i32_String16_f64,
    pair_const_pair_i32_String16_i32, pair_const_string_InstanceType, pair_const_string_MeasureUnit,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_const_string,
    pair_const_string_d470, pair_const_string_efc8, pair_const_string_i32, pair_const_string_pair_usize_usize,
    pair_const_string_unique_ptr_Calendar, pair_const_string_vector_Flag_ptr, pair_const_u32_NameMap,
    pair_const_u32_e47d, pair_const_usize_Global_Context, pair_const_void_ptr_c98d, pair_d290, pair_ddc6,
    pair_shared_ptr_NativeModule_bool, pair_span_const_u8_f2cd, pair_u32_36f2,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    vector_BigO, vector_Flag_ptr, vector_JsType, vector_UniqueArray_i8, vector_WasmCode_ptr, vector_WeakScriptHandle,
    vector_pair_u32_CallTargetVector,
};
use crate::lib::map::{__map_iterator, map_i32_V8InspectorSessionImpl_ptr};
use crate::lib::set::set_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tuple::{
    __Cr_get_T_1086_dd313, __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_8fad, tuple_Isolate_ptr_ref_f986,
    tuple_ValueNode_ptr_i32, tuple_eafd, tuple_pair_i32_String16_ref,
};
use crate::lib::unordered_map::{
    CallProbabilities, __hash_map_iterator, unordered_map_i32_set_Builtin, unordered_map_string_i32,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::ast::ast::{Block, Call, JumpStatement, Suspend, SwitchStatement, Throw, VariableProxy};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges, BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges,
    SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::scopes::Scope;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::small_vector::{
    CallTargetVector, SmallVector_i32_32, base_kInlineSize_ac348, base_kInlineSize_b0ac7, base_kInlineSize_be768,
};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::tnode::TNode;
use crate::src::common::code_memory_access::ThreadIsolation_JitPageReference;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::backend::instruction_scheduler::ArchInstResource;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::PropertyAccessTarget;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::machine_operator::{StoreRepresentation, op_eq_StoreRepresentation};
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_origin_table::NodeOrigin;
use crate::src::compiler::simplified_operator::FieldAccess;
use crate::src::compiler::turboshaft::assembler::{
    ScopedVar_Word64_0829, ScopedVar_Word64_6f5f, Var_Word64_4298, Var_Word64_50e4,
};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::operations::PhiOp;
use crate::src::compiler::turboshaft::sidetable::{FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::snapshot_table::turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6;
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{BaseData, OffsetListTraits};
use crate::src::copies::lib::__memory::unique_ptr::op_eq_DictionaryValue_1c20;
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2_3;
use crate::src::copies::lib::tuple::{get_0_7e61, get_0_9baf, get_1_1808, get_1_1a2c, get_2_5b5e, get_3_299c};
use crate::src::diagnostics::compilation_statistics::{
    CompilationStatistics_OrderedStats, CompilationStatistics_PhaseStats,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::injected_script::InjectedScript_ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_BreakpointInfo;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::libplatform::default_foreground_task_runner::{
    DefaultForegroundTaskRunner, DefaultForegroundTaskRunner_Nestability,
};
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{InlinedAllocation, LoadFixedArrayElement, PropertyKey, ValueNode, VirtualObject};
use crate::src::maglev::maglev_kna_map::{KnaMap_ValueNode_ptr_ValueNode_ptr_Pool, maglev_KnaMap_0a1cf};
use crate::src::maglev::maglev_known_node_aspects::NodeInfo;
use crate::src::objects::abstract_code::op_eq;
use crate::src::objects::backing_store::BackingStore;
use crate::src::objects::code::Code;
use crate::src::objects::hash_table::EphemeronHashTable;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSMessageObject;
use crate::src::objects::map::Map;
use crate::src::objects::module::Module_InState_SourceTextModule_1_2_3_5_6_7;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::source_text_module::{SourceTextModule, UnorderedStringSet};
use crate::src::objects::string::{ConsString, InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSPrototype, internal_Tagged_c3d49};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::profiler::allocation_tracker::AllocationTracker_ScriptData;
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_NativeContextTagInfo;
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::sandbox::sandbox_malloc::SandboxFreeDeleter;
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::module_compiler::AsyncCompileJob;
use crate::src::wasm::value_type::{HeapType, IndependentHeapType, IndependentValueType, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode, WasmCode_Kind};
use crate::src::wasm::wasm_debug::DebugInfoImpl_PerIsolateDebugData;
use crate::src::wasm::wasm_engine::{NativeModuleCache_Key, WasmEngine_IsolateInfo_CodeToLogPerModule};
use crate::src::wasm::wasm_module::{AdaptiveMap, FunctionTypeFeedback, WasmModuleSignatureStorage, WireBytesRef};
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{SmallZoneVector_InlinedAllocation_ptr_2, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_i32_Hash_i32_e113;
use crate::third_party::abseil_cpp::absl::container::internal::btree::{btree_iterator_d441, btree_iterator_d9da};
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher;

impl pair<i32, map_i32_V8InspectorSessionImpl_ptr> {
    #[inline]
    pub unsafe fn __Cr_dtor_93b08(this: *mut Self) {
        map_i32_V8InspectorSessionImpl_ptr::__Cr_dtor_d75ed(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_430fa(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_442ea(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_442ea(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut i32>(__first_args);
        map_i32_V8InspectorSessionImpl_ptr::ctor(&raw mut (*this).second);
    }
}

impl pair<i32, set_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_368e5(this: *mut Self) { set_i32::__Cr_dtor_92975(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_i32_ref_set_Builtin_0(this: *mut Self, __u1: i32, __u2: *mut set_i32) {
        (*this).first = __u1;
        set_i32::ctor_T(&raw mut (*this).second, __u2);
    }
}

impl pair<i32, unordered_set_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_77d55(this: *mut Self) { unordered_set_i32::__Cr_dtor_eee2f(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_2eccd(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_5636c(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_5636c(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args), second: unordered_set_i32::new() }
    }
}

impl rt::Destroy for pair_const_i32_534b {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_i32_534b) { pair_const_i32_534b::__Cr_dtor_ed655(this) }
}

impl pair<i32, AllocationTracker_ScriptData> {
    #[inline]
    pub unsafe fn __Cr_dtor_adfcb(this: *mut Self) { AllocationTracker_ScriptData::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_i32_ref_588a(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        mut __second_args: tuple_8fad,
    ) {
        Self::ctor_i32_ref_55dd(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0_1_2_3),
        );
    }

    #[inline]
    pub unsafe fn ctor_i32_ref_55dd(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: *mut tuple_8fad,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0_1_2_3,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*mut i32>(__first_args);
        AllocationTracker_ScriptData::ctor(
            &raw mut (*this).second,
            *get_0_9baf(__second_args),
            *get_1_1808(__second_args),
            *get_2_5b5e(__second_args),
            get_3_299c(__second_args),
        );
    }
}

impl pair<i32, V8ConsoleMessageStorage_PerContextData> {
    #[inline]
    pub unsafe fn __Cr_dtor_86f6d(this: *mut Self) {
        V8ConsoleMessageStorage_PerContextData::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_89384(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_ffc79(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_ffc79(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const i32>(__first_args);
        (*this).second = rt::zeroed!(V8ConsoleMessageStorage_PerContextData);
        V8ConsoleMessageStorage_PerContextData::ctor(&raw mut (*this).second);
    }
}

impl pair<isize, unique_ptr_ProtocolPromiseHandler> {
    #[inline]
    pub unsafe fn __Cr_dtor_b109c(this: *mut Self) {
        unique_ptr_ProtocolPromiseHandler::__Cr_dtor_bca00(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn new_isize_ref_6b23(__u1: isize, __u2: *mut InjectedScript_ProtocolPromiseHandler) -> Self {
        Self { first: __u1, second: unique_ptr_ProtocolPromiseHandler::new_165(__u2) }
    }
}

impl pair_const_string_MeasureUnit {
    #[inline]
    pub unsafe fn __Cr_dtor_926df(this: *mut Self) {
        icu_78_dtor_b2a7c(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_315ea(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_114b4(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_114b4(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        icu_78_ctor_b53b6(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair_const_string_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_i32) { pair_const_string_i32::__Cr_dtor_aa801(this) }
}

impl pair_const_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn __Cr_dtor_6cda5(this: *mut Self) {
        unique_ptr_Calendar::__Cr_dtor_0a303(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

impl pair_const_string_d470 {
    #[inline]
    pub unsafe fn __Cr_dtor_18611(this: *mut Self) {
        unique_ptr_DateTimePatternGenerator::__Cr_dtor_bd626(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

impl pair_const_string_efc8 {
    #[inline]
    pub unsafe fn __Cr_dtor_8bfc3(this: *mut Self) {
        unique_ptr_SimpleDateFormat::__Cr_dtor_0fcda(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }
}

impl pair_const_string_vector_Flag_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_a10c5(this: *mut Self) {
        vector_Flag_ptr::__Cr_dtor_6810b(&raw mut (*this).second);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_d0e34(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_8cbb6(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_8cbb6(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = vector_Flag_ptr::new();
    }
}

impl pair<u32, vector_pair_u32_CallTargetVector> {
    #[inline]
    pub unsafe fn __Cr_dtor_49c18(this: *mut Self) {
        vector_pair_u32_CallTargetVector::__Cr_dtor_8c2d2(&raw mut (*this).second);
    }
}

impl pair<u32, vector_UniqueArray_i8> {
    #[inline]
    pub unsafe fn __Cr_dtor_04885(this: *mut Self) { vector_UniqueArray_i8::__Cr_dtor_547c2(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_u32_ref_usize_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const u32>,
        mut __second_args: __Cr_tuple_39ed7<*mut usize>,
    ) {
        Self::ctor_u32_ref_usize_ref_0_0(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }

    #[inline]
    pub unsafe fn ctor_u32_ref_usize_ref_0_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const u32>,
        __second_args: *mut __Cr_tuple_39ed7<*mut usize>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const u32>(__first_args);
        vector_UniqueArray_i8::__Cr_ctor_usize_55ef3(
            &raw mut (*this).second,
            *__Cr_get_T_1086_dd313::<*mut usize>(__second_args),
        );
    }
}

impl pair<u32, BranchHintMap> {
    #[inline]
    pub unsafe fn __Cr_dtor_4772e(this: *mut Self) { BranchHintMap::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_u32_ref_BranchHintMap_0(this: *mut Self, __u1: u32, __u2: *mut BranchHintMap) {
        (*this).first = __u1;
        BranchHintMap::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair<u32, FunctionTypeFeedback> {
    #[inline]
    pub unsafe fn __Cr_dtor_99b75(this: *mut Self) { FunctionTypeFeedback::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_u32_ref_FunctionTypeFeedback_0(this: *mut Self, __u1: u32, __u2: *mut FunctionTypeFeedback) {
        (*this).first = __u1;
        FunctionTypeFeedback::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_0beea(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_f1ab9(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_4df75(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_65cc5(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_f1ab9(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const u32>(__first_args), second: FunctionTypeFeedback::new() }
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_65cc5(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut u32>(__first_args), second: FunctionTypeFeedback::new() }
    }
}

impl pair<usize, unique_ptr_AllocationNode> {
    #[inline]
    pub unsafe fn __Cr_dtor_91e44(this: *mut Self) {
        unique_ptr_AllocationNode::__Cr_dtor_ce4b5(&raw mut (*this).second);
    }
}

impl pair<usize, unique_ptr_WasmCode> {
    #[inline]
    pub unsafe fn __Cr_dtor_78bf5(this: *mut Self) { unique_ptr_WasmCode::__Cr_dtor_3f796(&raw mut (*this).second); }
}

impl pair<Builtin, unordered_map_i32_set_Builtin> {
    #[inline]
    pub unsafe fn __Cr_dtor_baa04(this: *mut Self) {
        unordered_map_i32_set_Builtin::__Cr_dtor_7de09(&raw mut (*this).second);
    }
}

impl pair<Builtin, CallProbabilities> {
    #[inline]
    pub unsafe fn __Cr_dtor_bc29a(this: *mut Self) { CallProbabilities::__Cr_dtor_0fbf7(&raw mut (*this).second); }
}

impl pair<InstanceType, unordered_map_string_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_bec62(this: *mut Self) {
        unordered_map_string_i32::__Cr_dtor_6a15f(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_InstanceType_ref_piecewise_construct_t_tuple_InstanceType_ref_tu_0c375(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const InstanceType>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_InstanceType_ref_0_piecewise_construct_t_tuple_InstanceType_ref_re_2ea91(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_InstanceType_ref_piecewise_construct_t_tuple_InstanceType_ref_tu_9341e(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut InstanceType>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_InstanceType_ref_0_piecewise_construct_t_tuple_InstanceType_ref_re_566c4(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_InstanceType_ref_0_piecewise_construct_t_tuple_InstanceType_ref_re_2ea91(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const InstanceType>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const InstanceType>(__first_args),
            second: unordered_map_string_i32::new(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_InstanceType_ref_0_piecewise_construct_t_tuple_InstanceType_ref_re_566c4(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut InstanceType>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut InstanceType>(__first_args),
            second: unordered_map_string_i32::new(),
        }
    }
}

impl rt::Destroy for pair_0cf4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_0cf4) { pair_0cf4::__Cr_dtor_16dee(this) }
}

impl pair_0cf4 {
    #[inline]
    pub unsafe fn __Cr_dtor_16dee(this: *mut Self) {
        flat_hash_set_i32_Hash_i32_e113::absl_dtor_e4b5b(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn new_pair_0cf4_ref(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: flat_hash_set_i32_Hash_i32_e113::absl_new_T_46921(&raw mut (*p1).second) }
    }

    #[inline]
    pub unsafe fn new_034b(
        __u1: internal_Tagged_c3d49<EphemeronHashTable>,
        __u2: *mut flat_hash_set_i32_Hash_i32_e113,
    ) -> Self {
        Self { first: __u1, second: flat_hash_set_i32_Hash_i32_e113::absl_new_T_46921(__u2) }
    }
}

impl pair<OpIndex, SmallMap_map_OpIndex_OpIndex_4_equal_key> {
    #[inline]
    pub unsafe fn __Cr_dtor_1107d(this: *mut Self) {
        SmallMap_map_OpIndex_OpIndex_4_equal_key::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_OpIndex_ref_piecewise_construct_t_tuple_OpIndex_ref_tuple_2_0e0ff(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const OpIndex>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_OpIndex_ref_0_piecewise_construct_t_tuple_OpIndex_ref_ref_tup_39f2a(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_OpIndex_ref_0_piecewise_construct_t_tuple_OpIndex_ref_ref_tup_39f2a(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const OpIndex>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const OpIndex>(__first_args),
            second: SmallMap_map_OpIndex_OpIndex_4_equal_key::new(),
        }
    }
}

impl pair<Bytecode, unique_ptr_BytecodeSequenceNode> {
    #[inline]
    pub unsafe fn __Cr_dtor_5df55(this: *mut Self) {
        unique_ptr_BytecodeSequenceNode::__Cr_dtor_05611(&raw mut (*this).second);
    }
}

impl pair<NativeModuleCache_Key, optional_weak_ptr_NativeModule> {
    #[inline]
    pub unsafe fn __Cr_dtor_b9a03(this: *mut Self) {
        optional_weak_ptr_NativeModule::__Cr_dtor_fc49d(&raw mut (*this).second);
        NativeModuleCache_Key::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_Key_ref_6c7d(
        this: *mut Self,
        __u1: *const NativeModuleCache_Key,
        __u2: *mut optional_weak_ptr_NativeModule,
    ) {
        NativeModuleCache_Key::ctor(&raw mut (*this).first, __u1);
        optional_weak_ptr_NativeModule::ctor_optional_weak_ptr_NativeModule_ref(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_Key_ref_nullopt_t_ref_0(
        this: *mut Self,
        __u1: *mut NativeModuleCache_Key,
        __u2: *const nullopt_t,
    ) {
        NativeModuleCache_Key::ctor(&raw mut (*this).first, __u1);
        (*this).second = optional_weak_ptr_NativeModule::__Cr_new_nullopt_t_77985(*__u2);
    }
}

impl pair<*const WasmCode, unique_ptr_DebugSideTable> {
    #[inline]
    pub unsafe fn __Cr_dtor_300e5(this: *mut Self) {
        unique_ptr_DebugSideTable::__Cr_dtor_2b1ef(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn new_WasmCode_ptr_ref_9cba(__u1: *mut WasmCode, __u2: *mut unique_ptr_DebugSideTable) -> Self {
        Self { first: __u1, second: unique_ptr_DebugSideTable::new(__u2) }
    }
}

impl pair_3afd {
    #[inline]
    pub unsafe fn __Cr_dtor_607d5(this: *mut Self) { <UniqueArray<u8>>::base_dtor_4cf7b(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn ctor_WasmCode_ptr_ref_d90f(this: *mut Self, __u1: *const WasmCode, __u2: *mut UniqueArray<u8>) {
        (*this).first = __u1;
        <UniqueArray<u8>>::base_ctor_T_79_06f03(&raw mut (*this).second, __u2);
    }
}

impl pair_const_String16_041c {
    #[inline]
    pub unsafe fn __Cr_dtor_3809a(this: *mut Self) {
        <shared_ptr<V8DebuggerScript>>::dtor(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__3952f(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_1e73e(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_1e73e(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = <shared_ptr<V8DebuggerScript>>::__Cr_new_2f63b();
    }
}

impl pair<String16, unique_ptr_Global_Script> {
    #[inline]
    pub unsafe fn __Cr_dtor_d49b6(this: *mut Self) {
        unique_ptr_Global_Script::__Cr_dtor_7ad3d(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }
}

impl pair<String16, unique_ptr_DisassemblyCollectorImpl> {
    #[inline]
    pub unsafe fn __Cr_dtor_1726f(this: *mut Self) {
        unique_ptr_DisassemblyCollectorImpl::__Cr_dtor_cb948(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }
}

impl pair<String16, unique_ptr_Location> {
    #[inline]
    pub unsafe fn __Cr_dtor_c3c18(this: *mut Self) {
        unique_ptr_Location::__Cr_dtor_f66eb(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }
}

impl pair<String16, unique_ptr_Value> {
    #[inline]
    pub unsafe fn __Cr_dtor_62613(this: *mut Self) {
        unique_ptr_Value::__Cr_dtor_4d067(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }
}

impl pair<String16, unordered_set_i32> {
    #[inline]
    pub unsafe fn __Cr_dtor_f57a4(this: *mut Self) {
        unordered_set_i32::__Cr_dtor_eee2f(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__f892d(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_d9401(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_d9401(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = unordered_set_i32::new();
    }
}

impl pair<String16, V8DebuggerAgentImpl_BreakpointInfo> {
    #[inline]
    pub unsafe fn __Cr_dtor_ab9fb(this: *mut Self) {
        V8DebuggerAgentImpl_BreakpointInfo::dtor(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__a5acd(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_2724d(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_2724d(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = rt::zeroed!(V8DebuggerAgentImpl_BreakpointInfo);
        V8DebuggerAgentImpl_BreakpointInfo::ctor(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair_const_void_ptr_c98d {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_void_ptr_c98d) { pair_const_void_ptr_c98d::__Cr_dtor_ed655(this) }
}

impl pair<*mut PageMemoryRegion, unique_ptr_PageMemoryRegion> {
    #[inline]
    pub unsafe fn __Cr_dtor_430a1(this: *mut Self) {
        unique_ptr_PageMemoryRegion::__Cr_dtor_2e208(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair<MeasureUnit, MeasureUnit> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<MeasureUnit, MeasureUnit>) {
        pair::<MeasureUnit, MeasureUnit>::__Cr_dtor_2e64d(this)
    }
}

impl pair<MeasureUnit, MeasureUnit> {
    #[inline]
    pub unsafe fn __Cr_dtor_2e64d(this: *mut Self) {
        icu_78_dtor_b2a7c(&raw mut (*this).second);
        icu_78_dtor_b2a7c(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_MeasureUnit_MeasureUnit_ref(this: *mut Self, p1: *const Self) {
        ctor_MeasureUnit_ref(&raw mut (*this).first, &raw const (*p1).first);
        ctor_MeasureUnit_ref(&raw mut (*this).second, &raw const (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_6fae(this: *mut Self) {
        icu_78_ctor_b53b6(&raw mut (*this).first);
        icu_78_ctor_b53b6(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn ctor_MeasureUnit_ref_f2e7(this: *mut Self, __u1: *mut MeasureUnit, __u2: *mut MeasureUnit) {
        ctor_MeasureUnit_ref(&raw mut (*this).first, __u1);
        ctor_MeasureUnit_ref(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn op_assign_pair_MeasureUnit_MeasureUnit_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        icu_78_op_assign_MeasureUnit_ref_d0cda(&raw mut (*this).first, &raw mut (*__p).first);
        icu_78_op_assign_MeasureUnit_ref_d0cda(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl rt::Destroy for pair<i32, unique_ptr_b4f2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, unique_ptr_b4f2>) { pair::<i32, unique_ptr_b4f2>::__Cr_dtor_6d5fb(this) }
}

impl rt::Destroy for pair<i32, unique_ptr_V8ConsoleMessageStorage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, unique_ptr_V8ConsoleMessageStorage>) {
        pair::<i32, unique_ptr_V8ConsoleMessageStorage>::__Cr_dtor_ff25d(this)
    }
}

impl rt::Destroy for pair<i32, String16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, String16>) { pair::<i32, String16>::__Cr_dtor_547fd(this) }
}

impl pair_9527 {
    #[inline]
    pub unsafe fn __Cr_dtor_d5517(this: *mut Self) {
        unique_ptr_LogCodesTask::__Cr_dtor_b39f0(&raw mut (*this).second);
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_53f5(__u1: shared_ptr<TaskRunner>, __u2: *mut unique_ptr_LogCodesTask) -> Self {
        Self { first: <shared_ptr<TaskRunner>>::__Cr_new_T_d58d3(__u1), second: unique_ptr_LogCodesTask::new(__u2) }
    }
}

impl pair_shared_ptr_NativeModule_bool {
    #[inline]
    pub unsafe fn __Cr_dtor_4a1c0(this: *mut Self) { <shared_ptr<NativeModule>>::dtor(&raw mut (*this).first); }

    #[inline]
    pub unsafe fn new_b71e(__u1: *mut shared_ptr<NativeModule>, __u2: *mut bool) -> Self {
        Self { first: <shared_ptr<NativeModule>>::__Cr_new_T_8c1f9(__u1), second: *__u2 }
    }
}

impl rt::Destroy for pair_span_const_u8_f2cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_span_const_u8_f2cd) { pair_span_const_u8_f2cd::__Cr_dtor_b453d(this) }
}

impl pair_span_const_u8_f2cd {
    #[inline]
    pub unsafe fn __Cr_dtor_b453d(this: *mut Self) {
        unique_ptr_DomainDispatcher::__Cr_dtor_57933(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn op_assign_pair_span_const_u8_f2cd_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        unique_ptr_DomainDispatcher::op_assign_unique_ptr_DomainDispatcher_ref(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn swap_pair_span_const_u8_f2cd_ref(this: *mut Self, __p: *mut Self) {
        __Cr_swap_T_T_41_4e003::<__Cr_span_af3c9<u8, *const u8>>(&raw mut (*this).first, &raw mut (*__p).first);
        swap::<DomainDispatcher>(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl rt::Destroy for pair_const_string_OrderedStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_OrderedStats) {
        pair_const_string_OrderedStats::__Cr_dtor_5e907(this)
    }
}

impl rt::Destroy for pair_const_string_PhaseStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_PhaseStats) { pair_const_string_PhaseStats::__Cr_dtor_94d25(this) }
}

impl rt::Destroy for pair_SandboxChars_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_SandboxChars_u32) { pair_SandboxChars_u32::__Cr_dtor_bc34d(this) }
}

impl pair_SandboxChars_u32 {
    #[inline]
    pub unsafe fn __Cr_dtor_bc34d(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<u8, SandboxFreeDeleter>::__Cr_dtor_90d56(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_SandboxChars_i32_0(
        __u1: *mut __Cr_unique_ptr_3dab3<u8, SandboxFreeDeleter>,
        __u2: *mut i32,
    ) -> Self {
        Self { first: __Cr_unique_ptr_3dab3::<u8, SandboxFreeDeleter>::new(__u1), second: *__u2 as u32 }
    }
}

impl rt::Destroy for pair_3721 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_3721) { pair_3721::__Cr_dtor_1b8fe(this) }
}

impl pair_3721 {
    #[inline]
    pub unsafe fn __Cr_dtor_1b8fe(this: *mut Self) {
        __Cr_unique_ptr_BackingStore_43bf7::__Cr_dtor_e07b9(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_858a(__u1: *mut __Cr_unique_ptr_BackingStore_43bf7, __u2: *const nullopt_t) -> Self {
        Self {
            first: __Cr_unique_ptr_BackingStore_43bf7::new(__u1),
            second: __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(*__u2),
        }
    }
}

impl rt::Destroy for pair<vector_WasmCode_ptr, vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<vector_WasmCode_ptr, vector_JsType>) {
        pair::<vector_WasmCode_ptr, vector_JsType>::__Cr_dtor_942e7(this)
    }
}

impl rt::Destroy for pair_const_u32_NameMap {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_u32_NameMap) { pair_const_u32_NameMap::__Cr_dtor_90bcd(this) }
}

impl rt::Destroy for pair<usize, unique_ptr_i8_array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<usize, unique_ptr_i8_array>) {
        pair::<usize, unique_ptr_i8_array>::__Cr_dtor_cea6d(this)
    }
}

impl pair_Global_Context_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_75c6f(this: *mut Self) { Global::<Context>::dtor(&raw mut (*this).first); }

    #[inline]
    pub unsafe fn ctor_pair_Global_Context_const_i8_ptr_ref(this: *mut Self, p1: *mut Self) {
        Global::<Context>::ctor(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }

    #[inline]
    pub unsafe fn ctor_Global_Context_i8_ptr_ref_0(this: *mut Self, __u1: *mut Global<Context>, __u2: *mut *const i8) {
        Global::<Context>::ctor(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl rt::Destroy for pair_Isolate_ptr_3e0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Isolate_ptr_3e0a) { pair_Isolate_ptr_3e0a::__Cr_dtor_b382b(this) }
}

impl rt::Destroy for pair_cca7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_cca7) { pair_cca7::__Cr_dtor_61e72(this) }
}

impl pair_cca7 {
    #[inline]
    pub unsafe fn __Cr_dtor_61e72(this: *mut Self) {
        LocalVector::<Message>::dtor(&raw mut (*this).second);
        LocalVector::<Module>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_e4e2(this: *mut Self, __u1: *mut LocalVector<Module>, __u2: *mut LocalVector<Message>) {
        LocalVector::<Module>::ctor(&raw mut (*this).first, __u1);
        LocalVector::<Message>::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair<*mut BasePage, unique_ptr_4834> {
    #[inline]
    pub unsafe fn __Cr_dtor_ae020(this: *mut Self) { unique_ptr_4834::__Cr_dtor_e7576(&raw mut (*this).second); }
}

impl rt::Destroy for pair_5b45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_5b45) { pair_5b45::__Cr_dtor_a5470(this) }
}

impl pair_5b45 {
    #[inline]
    pub unsafe fn __Cr_dtor_a5470(this: *mut Self) {
        DirectHandleVector::<JSMessageObject>::dtor(&raw mut (*this).second);
        DirectHandleVector::<SourceTextModule>::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_664d(
        this: *mut Self,
        __u1: *mut DirectHandleVector<SourceTextModule>,
        __u2: *mut DirectHandleVector<JSMessageObject>,
    ) {
        DirectHandleVector::<SourceTextModule>::ctor(&raw mut (*this).first, __u1);
        DirectHandleVector::<JSMessageObject>::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair<*mut Isolate, unique_ptr_IsolateInfo> {
    #[inline]
    pub unsafe fn __Cr_dtor_3a9d7(this: *mut Self) { unique_ptr_IsolateInfo::__Cr_dtor_81a4e(&raw mut (*this).second); }
}

impl pair<*mut Isolate, DebugInfoImpl_PerIsolateDebugData> {
    #[inline]
    pub unsafe fn __Cr_dtor_81b75(this: *mut Self) { DebugInfoImpl_PerIsolateDebugData::dtor(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_f65bb(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_f239b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_7f2f2(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_824fb(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_f239b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut *mut Isolate>(__first_args),
            second: DebugInfoImpl_PerIsolateDebugData::new(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_824fb(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut Isolate>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut Isolate>(__first_args),
            second: DebugInfoImpl_PerIsolateDebugData::new(),
        }
    }
}

impl pair<*mut SamplingHeapProfiler_Sample, unique_ptr_Sample> {
    #[inline]
    pub unsafe fn __Cr_dtor_3bd40(this: *mut Self) { unique_ptr_Sample::__Cr_dtor_612dd(&raw mut (*this).second); }
}

impl rt::Destroy for pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>) {
        pair::<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference>::__Cr_dtor_a8642(this)
    }
}

impl pair<ThreadIsolation_JitPageReference, ThreadIsolation_JitPageReference> {
    #[inline]
    pub unsafe fn __Cr_dtor_a8642(this: *mut Self) {
        ThreadIsolation_JitPageReference::dtor(&raw mut (*this).second);
        ThreadIsolation_JitPageReference::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_pair_JitPageReference_5d77_ref(p1: *mut Self) -> Self {
        Self {
            first: ThreadIsolation_JitPageReference::new(&raw mut (*p1).first),
            second: ThreadIsolation_JitPageReference::new(&raw mut (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn new_JitPageReference_6bda(
        __u1: *mut ThreadIsolation_JitPageReference,
        __u2: *mut ThreadIsolation_JitPageReference,
    ) -> Self {
        Self { first: ThreadIsolation_JitPageReference::new(__u1), second: ThreadIsolation_JitPageReference::new(__u2) }
    }
}

impl rt::Destroy for pair_ddc6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_ddc6) { pair_ddc6::__Cr_dtor_65ed6(this) }
}

impl pair_ddc6 {
    #[inline]
    pub unsafe fn __Cr_dtor_65ed6(this: *mut Self) {
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_dtor_8d9b7(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn ctor_efe6(
        this: *mut Self,
        __u1: *mut FixedOpIndexSidetable<u8>,
        __u2: *mut SparseOpIndexSideTable<BlockIndex>,
    ) {
        FixedOpIndexSidetable::<u8>::ctor(&raw mut (*this).first, __u1);
        (*this).second = SparseOpIndexSideTable::<BlockIndex>::new(__u2);
    }
}

impl pair_PropertyKey_809d {
    #[inline]
    pub unsafe fn __Cr_dtor_4d451(this: *mut Self) {
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::maglev_dtor_ca7bf(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_pair_PropertyKey_809d_ref_b1d5a(p1: *const Self) -> Self {
        Self {
            first: (*p1).first,
            second: <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new(&raw const (*p1).second),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_pair_PropertyKey_809d_ref_c3461(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new_KnaMap_ValueNode_ptr_ValueNode_ptr_ref(
                &raw mut (*p1).second,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_PropertyKey_ref_Pool_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const PropertyKey>,
        mut __second_args: __Cr_tuple_39ed7<*mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool>,
    ) -> Self {
        Self::new_PropertyKey_ref_Pool_ptr_ref_0_0(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn op_assign_pair_PropertyKey_809d_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::op_assign(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
        this
    }

    #[inline]
    pub unsafe fn new_PropertyKey_ref_Pool_ptr_ref_0_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const PropertyKey>,
        __second_args: *mut __Cr_tuple_39ed7<*mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const PropertyKey>(__first_args),
            second: <maglev_KnaMap_0a1cf<*mut ValueNode, *mut ValueNode>>::new_Pool_ptr(*__Cr_get_T_1086_dd313::<
                *mut *mut KnaMap_ValueNode_ptr_ValueNode_ptr_Pool,
            >(__second_args)),
        }
    }
}

impl pair<*mut AsyncCompileJob, unique_ptr_AsyncCompileJob> {
    #[inline]
    pub unsafe fn __Cr_dtor_3e543(this: *mut Self) {
        unique_ptr_AsyncCompileJob::__Cr_dtor_da1c8(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair<*mut NativeModule, unique_ptr_NativeModuleInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut NativeModule, unique_ptr_NativeModuleInfo>) {
        pair::<*mut NativeModule, unique_ptr_NativeModuleInfo>::__Cr_dtor_a9869(this)
    }
}

impl pair<*mut NativeModule, vector_WeakScriptHandle> {
    #[inline]
    pub unsafe fn __Cr_dtor_249dc(this: *mut Self) {
        vector_WeakScriptHandle::__Cr_dtor_9a9ed(&raw mut (*this).second);
    }
}

impl pair<*mut NativeModule, WasmEngine_IsolateInfo_CodeToLogPerModule> {
    #[inline]
    pub unsafe fn __Cr_dtor_bba22(this: *mut Self) {
        WasmEngine_IsolateInfo_CodeToLogPerModule::dtor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_new_NativeModule_ptr_ref_piecewise_construct_t_tuple_NativeModule_ptr_re_383dc(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut NativeModule>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_NativeModule_ptr_ref_0_piecewise_construct_t_tuple_NativeModule_ptr_re_216a2(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_NativeModule_ptr_ref_piecewise_construct_t_tuple_NativeModule_ptr_re_efde5(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut NativeModule>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_NativeModule_ptr_ref_0_piecewise_construct_t_tuple_NativeModule_ptr_re_c7bda(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_NativeModule_ptr_ref_0_piecewise_construct_t_tuple_NativeModule_ptr_re_216a2(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut NativeModule>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut *mut NativeModule>(__first_args),
            second: WasmEngine_IsolateInfo_CodeToLogPerModule::new(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_NativeModule_ptr_ref_0_piecewise_construct_t_tuple_NativeModule_ptr_re_c7bda(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut NativeModule>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut NativeModule>(__first_args),
            second: WasmEngine_IsolateInfo_CodeToLogPerModule::new(),
        }
    }
}

impl rt::Destroy for pair<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>) {
        pair::<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt>::__Cr_dtor_05313(this)
    }
}

impl pair<*mut WasmCode, unique_ptr_LiftoffFrameDescriptionForDeopt> {
    #[inline]
    pub unsafe fn __Cr_dtor_05313(this: *mut Self) {
        unique_ptr_LiftoffFrameDescriptionForDeopt::__Cr_dtor_40dcb(&raw mut (*this).second);
    }
}

impl rt::Destroy for pair<WasmCompilationResult, WasmCode_Kind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<WasmCompilationResult, WasmCode_Kind>) {
        pair::<WasmCompilationResult, WasmCode_Kind>::__Cr_dtor_370fe(this)
    }
}

impl pair<WasmCompilationResult, WasmCode_Kind> {
    #[inline]
    pub unsafe fn __Cr_dtor_370fe(this: *mut Self) { WasmCompilationResult::dtor(&raw mut (*this).first); }
}

impl rt::Destroy for pair_968c {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_968c) { pair_968c::__Cr_dtor_e003a(this) }
}

impl pair_968c {
    #[inline]
    pub unsafe fn __Cr_dtor_e003a(this: *mut Self) { WasmModuleSignatureStorage::dtor(&raw mut (*this).first); }

    #[inline]
    pub unsafe fn new_pair_968c_ref(p1: *mut Self) -> Self {
        Self {
            first: WasmModuleSignatureStorage::new_WasmModuleSignatureStorage_ref(&raw mut (*p1).first),
            second: (*p1).second,
        }
    }

    #[inline]
    pub unsafe fn new_1bf4() -> Self {
        Self { first: WasmModuleSignatureStorage::new(), second: std::ptr::null::<Signature<ValueType>>() }
    }

    #[inline]
    pub unsafe fn new_ce26(__u1: *mut WasmModuleSignatureStorage, __u2: *mut *const Signature<ValueType>) -> Self {
        Self { first: WasmModuleSignatureStorage::new_WasmModuleSignatureStorage_ref(__u1), second: *__u2 }
    }
}

impl rt::Destroy for pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>) {
        pair::<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1>::__Cr_dtor_23b77(this)
    }
}

impl rt::Destroy for pair<String16, unique_ptr_DictionaryValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, unique_ptr_DictionaryValue>) {
        pair::<String16, unique_ptr_DictionaryValue>::__Cr_dtor_b5848(this)
    }
}

impl pair<String16, unique_ptr_DictionaryValue> {
    #[inline]
    pub unsafe fn __Cr_dtor_b5848(this: *mut Self) {
        unique_ptr_DictionaryValue::__Cr_dtor_711f2(&raw mut (*this).second);
        String16::dtor(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn ctor_pair_String16_5977_ref(this: *mut Self, p1: *mut Self) {
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = unique_ptr_DictionaryValue::new(&raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_String16_ref_fd02(this: *mut Self, __u1: *mut String16, __u2: *mut unique_ptr_DictionaryValue) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).first, __u1);
        (*this).second = unique_ptr_DictionaryValue::new(__u2);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_mutrtcvoid_0(this: *mut Self, __p: *mut pair<*const i8, *mut rt::c_void>) {
        String16::ctor_i8_ptr(&raw mut (*this).first, (*__p).first);
        (*this).second = unique_ptr_DictionaryValue::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
}

impl rt::Destroy for pair<String16, *mut Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<String16, *mut Value>) { pair::<String16, *mut Value>::__Cr_dtor_eb9e7(this) }
}

impl pair_const_i32_71f1 {
    #[inline]
    pub unsafe fn ctor_pair_const_i32_71f1_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::ctor_DoublyThreadedList_49c2_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_i32_ref_a5b8(
        this: *mut Self,
        __u1: i32,
        __u2: *mut DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>,
    ) {
        (*this).first = __u1;
        DoublyThreadedList::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6, OffsetListTraits>::ctor_DoublyThreadedList_49c2_ref(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_const_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_string_string_ref_f990e(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_44ee(this: *mut Self, __t1: *const basic_string<i8>, __t2: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __t2);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_i8_ptr_ref_0(this: *mut Self, __u1: *mut basic_string<i8>, __u2: *mut *const i8) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        <basic_string<i8>>::ctor_0(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_ref_i8_ptr_ref_0(this: *mut Self, __u1: *const i8, __u2: *mut *const i8) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).second, *__u2, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_const_i8_ptr_0(this: *mut Self, __p: *mut pair<*const i8, *const i8>) {
        <basic_string<i8>>::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_0(&raw mut (*this).second, (*__p).second, rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn ctor_string_string_0(this: *mut Self, __p: *mut pair_const_string_const_string) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair<PropertyAccessTarget, PropertyAccessInfo> {
    #[inline]
    pub unsafe fn ctor_pair_454e_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_8bb63(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_33e1(this: *mut Self, __u1: *mut PropertyAccessTarget, __u2: *mut PropertyAccessInfo) {
        (*this).first = *__u1;
        PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_68478(&raw mut (*this).second, __u2);
    }
}

impl pair<OpIndex, BaseData> {
    #[inline]
    pub unsafe fn ctor_pair_const_OpIndex_BaseData_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        BaseData::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_OpIndex_ref_BaseData_0(this: *mut Self, __u1: OpIndex, __u2: *mut BaseData) {
        (*this).first = __u1;
        BaseData::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair<i32, String16> {
    #[inline]
    pub unsafe fn ctor_pair_i32_String16_ref(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).second, &raw mut (*p1).second);
    }

    #[inline]
    pub unsafe fn ctor_i32_ref_String16_ref_0(this: *mut Self, __u1: i32, __u2: *const String16) {
        (*this).first = __u1;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_usize_ref_String16_ref_0(this: *mut Self, __u1: usize, __u2: *mut String16) {
        (*this).first = __u1 as i32;
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_feeef(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_0edb8(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_0edb8(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const i32>(__first_args);
        String16::ctor(&raw mut (*this).second);
    }
}

impl pair<i32, i32> {
    #[inline]
    pub unsafe fn new_1a6b() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn new_u32_ref_i32_0(__u1: u32, __u2: i32) -> Self { Self { first: __u1 as i32, second: __u2 } }

    #[inline]
    pub unsafe fn new_usize_usize_0(__p: pair<usize, usize>) -> Self {
        Self { first: __p.first as i32, second: __p.second as i32 }
    }
}

impl pair<i32, u32> {
    #[inline]
    pub unsafe fn new_160a() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn op_assign_i32_i32_0(this: *mut Self, __p: *mut pair<i32, i32>) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second as u32;
        this
    }
}

impl pair<isize, u32> {
    #[inline]
    pub unsafe fn new_3a67() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn __Cr_new_i32_i32_0_i32_ref_i32_ref_155_89c6f(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1 as isize, second: __u2 as u32 }
    }
}

impl pair_6dbd {
    #[inline]
    pub unsafe fn new_9d6f() -> Self {
        Self { first: __wrap_iter::<*const i8>::new(), second: __wrap_iter::<*const i8>::new() }
    }
}

impl pair<u32, u32> {
    #[inline]
    pub unsafe fn new_04b7() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn __Cr_new_i32_i32_0_i32_ref_i32_ref_155_2ce67(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1 as u32, second: __u2 as u32 }
    }
}

impl pair<usize, *const i8> {
    #[inline]
    pub unsafe fn new_a8d1() -> Self { Self { first: 0, second: std::ptr::null::<i8>() } }
}

impl pair<usize, u32> {
    #[inline]
    pub unsafe fn new_8de2() -> Self { Self { first: 0, second: 0 } }

    #[inline]
    pub unsafe fn __Cr_new_i32_i32_0_i32_ref_i32_ref_155_1bc18(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1 as usize, second: __u2 as u32 }
    }
}

impl __Cr_pair_fn_void_ptr_6cd87 {
    #[inline]
    pub unsafe fn new_84fa() -> Self { Self { first: None, second: std::ptr::null_mut::<rt::c_void>() } }
}

impl pair<TimeDelta, usize> {
    #[inline]
    pub unsafe fn new_5892() -> Self { Self { first: TimeDelta::new(), second: 0 } }
}

impl pair<*mut Call, *mut Scope> {
    #[inline]
    pub unsafe fn new_608c() -> Self {
        Self { first: std::ptr::null_mut::<Call>(), second: std::ptr::null_mut::<Scope>() }
    }
}

impl pair_42fc {
    #[inline]
    pub unsafe fn new_fe1a() -> Self {
        Self { first: DirectHandle::<String_>::new(), second: DirectHandle::<Map>::new() }
    }

    #[inline]
    pub unsafe fn op_assign_Handle_String__Handle_Map_0(
        this: *mut Self,
        __p: *mut pair_Handle_String__Handle_Map,
    ) -> *mut Self {
        (*this).first = DirectHandle::<String_>::internal_new_T_674_f08ef((*__p).first);
        (*this).second = DirectHandle::<Map>::internal_new_T_674_f08ef((*__p).second);
        this
    }
}

impl pair_Tagged_Script_f480 {
    #[inline]
    pub unsafe fn new_9a9f() -> Self {
        Self {
            first: <internal_Tagged_c3d49<Script>>::new(),
            second: <internal_Tagged_c3d49<SharedFunctionInfo>>::new(),
        }
    }
}

impl pair<*mut VariableProxy, i32> {
    #[inline]
    pub unsafe fn new_2a54() -> Self { Self { first: std::ptr::null_mut::<VariableProxy>(), second: 0 } }
}

impl __Cr_pair_fn_void_ptr_77475 {
    #[inline]
    pub unsafe fn new_e660() -> Self { Self { first: None, second: std::ptr::null_mut::<rt::c_void>() } }
}

impl pair<*const i8, i32> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_i32_0(__u1: *mut *mut rt::c_void, __u2: i32) -> Self {
        Self { first: std::ptr::null::<i8>(), second: __u2 }
    }
}

impl pair<i32, MaglevGraphBuilder_OsrPrewalk_OsrScopeState> {
    #[inline]
    pub unsafe fn new_i32_ref_OsrScopeState_ref_0(
        __u1: i32,
        __u2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> Self {
        Self { first: __u1, second: *__u2 }
    }
}

impl pair<i32, SmallVector_i32_32> {
    #[inline]
    pub unsafe fn ctor_i32_ref_SmallVector_i32_32_0(this: *mut Self, __u1: i32, __u2: *mut SmallVector_i32_32) {
        (*this).first = __u1;
        SmallVector_i32_32::base_ctor_T_7725f::<{ base_kInlineSize_ac348 }>(&raw mut (*this).second, __u2);
    }
}

impl pair<u8, u8> {
    #[inline]
    pub unsafe fn new_u8_ref_i32_0(__u1: u8, __u2: i32) -> Self { Self { first: __u1, second: __u2 as u8 } }

    #[inline]
    pub unsafe fn __Cr_new_i32_i32_0_i32_ref_i32_ref_155_9c0ba(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1 as u8, second: __u2 as u8 }
    }
}

impl pair<u32, vector_BigO> {
    #[inline]
    pub unsafe fn new_i32_ref_vector_u32_0(__u1: i32, __u2: *mut vector_BigO) -> Self {
        Self { first: __u1 as u32, second: vector_BigO::__Cr_new_T_8c437(__u2) }
    }
}

impl pair<u32, MovableLabel> {
    #[inline]
    pub unsafe fn new_u32_ref_Zone_ptr_ref_0(__u1: u32, __u2: *mut Zone) -> Self {
        Self { first: __u1, second: MovableLabel::new(__u2) }
    }
}

impl pair_0776 {
    #[inline]
    pub unsafe fn new_ead8(
        __u1: Handle<Module_InState_SourceTextModule_1_2_3_5_6_7>,
        __u2: *mut *mut rt::c_void,
    ) -> Self {
        Self {
            first: Handle::<crate::src::objects::module::Module>::new_T_172::<
                Module_InState_SourceTextModule_1_2_3_5_6_7,
            >(__u1),
            second: std::ptr::null_mut::<UnorderedStringSet>(),
        }
    }
}

impl pair<Tagged_HeapObject, V8HeapExplorer_NativeContextTagInfo> {
    #[inline]
    pub unsafe fn new_0644(__u1: Tagged_JSPrototype, __u2: V8HeapExplorer_NativeContextTagInfo) -> Self {
        Self { first: __u1.base, second: __u2 }
    }
}

impl pair_const_MapRef_ZoneVector_MapRef {
    #[inline]
    pub unsafe fn ctor_MapRef_ref_5f96(this: *mut Self, __u1: MapRef, __u2: *mut ZoneVector<MapRef>) {
        (*this).first = __u1;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(&raw mut (*this).second, __u2);
    }
}

impl pair_const_void_ptr_c98d {
    #[inline]
    pub unsafe fn new_void_ptr_900f(__u1: *mut rt::c_void, __u2: weak_ptr<BackingStore>) -> Self {
        Self { first: __u1, second: weak_ptr::<BackingStore>::__Cr_new_T_fe45d(__u2) }
    }
}

impl pair_const_string_OrderedStats {
    #[inline]
    pub unsafe fn ctor_string_ref_OrderedStats_ref_0(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut CompilationStatistics_OrderedStats,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        CompilationStatistics_OrderedStats::internal_ctor_OrderedStats_ref_9fcf8(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_OrderedStats_0(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        CompilationStatistics_OrderedStats::internal_ctor_OrderedStats_ref_79c26(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }
}

impl pair_const_string_PhaseStats {
    #[inline]
    pub unsafe fn ctor_string_ref_PhaseStats_ref_0(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut CompilationStatistics_PhaseStats,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        CompilationStatistics_PhaseStats::internal_ctor_PhaseStats_ref_06bdd(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_PhaseStats_0(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        CompilationStatistics_PhaseStats::internal_ctor_PhaseStats_ref_f46a5(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
    }
}

impl pair<vector_WasmCode_ptr, vector_JsType> {
    #[inline]
    pub unsafe fn new_72f5(__u1: *mut vector_WasmCode_ptr, __u2: *mut vector_JsType) -> Self {
        Self { first: vector_WasmCode_ptr::__Cr_new_T_8c437(__u1), second: vector_JsType::__Cr_new_T_8c437(__u2) }
    }
}

impl pair<u32, CallTargetVector> {
    #[inline]
    pub unsafe fn ctor_u32_ref_CallTargetVector_ref_0(this: *mut Self, __u1: u32, __u2: *mut CallTargetVector) {
        (*this).first = __u1;
        CallTargetVector::base_ctor_T_2eba1::<{ base_kInlineSize_b0ac7 }>(&raw mut (*this).second, __u2);
    }
}

impl pair_const_u32_NameMap {
    #[inline]
    pub unsafe fn ctor_u32_ref_NameMap_0(this: *mut Self, __u1: u32, __u2: *mut AdaptiveMap<WireBytesRef>) {
        (*this).first = __u1;
        AdaptiveMap::<WireBytesRef>::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_u32_NameMap_0(this: *mut Self, __p: *mut Self) {
        (*this).first = (*__p).first;
        AdaptiveMap::<WireBytesRef>::ctor(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair<usize, unique_ptr_i8_array> {
    #[inline]
    pub unsafe fn new_usize_ref_unique_ptr_i8_array_0(__u1: usize, __u2: *mut unique_ptr_i8_array) -> Self {
        Self { first: __u1, second: unique_ptr_i8_array::__Cr_new_T_79e49(__u2) }
    }

    #[inline]
    pub unsafe fn new_usize_unique_ptr_i8_array_0(__p: *mut pair<usize, unique_ptr_i8_array>) -> Self {
        Self { first: (*__p).first, second: unique_ptr_i8_array::__Cr_new_T_79e49(&raw mut (*__p).second) }
    }

    #[inline]
    pub unsafe fn new_usize_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const usize>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_usize_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_usize_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const usize>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const usize>(__first_args),
            second: unique_ptr_i8_array::__Cr_new_435_2f58f(),
        }
    }
}

impl pair<usize, usize> {
    #[inline]
    pub unsafe fn new_usize_ref_u32_ref_0(__u1: usize, __u2: u32) -> Self {
        Self { first: __u1, second: __u2 as usize }
    }

    #[inline]
    pub unsafe fn new_i32_i32_0(__p: pair<i32, i32>) -> Self {
        Self { first: __p.first as usize, second: __p.second as usize }
    }
}

impl pair_DirectHandle_String__f64_ptr {
    #[inline]
    pub unsafe fn new_a510(__u1: Handle<InternalizedString>, __u2: *mut f64) -> Self {
        Self { first: DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(__u1), second: __u2 }
    }
}

impl pair_MaybeDirectHandle_String__bool {
    #[inline]
    pub unsafe fn new_Handle_String__bool_0(__u1: Handle<String_>, __u2: bool) -> Self {
        Self { first: MaybeDirectHandle::<String_>::new_T_263::<String_>(__u1), second: __u2 }
    }
}

impl pair_MaybeHandle_Code_BailoutReason {
    #[inline]
    pub unsafe fn new_Handle_Code_ref_BailoutReason_0(__u1: Handle<Code>, __u2: BailoutReason) -> Self {
        Self { first: MaybeHandle::<Code>::new_T_39::<Code>(__u1), second: __u2 }
    }
}

impl pair_Tagged_String__i32 {
    #[inline]
    pub unsafe fn new_ConsString_ptr_i32_0(__u1: *mut ConsString, __u2: i32) -> Self {
        Self { first: <internal_Tagged_c3d49<String_>>::new_T(__u1 as *const String_), second: __u2 }
    }
}

impl pair<*mut ZoneObject, *mut AstNodeSourceRanges> {
    #[inline]
    pub unsafe fn new_Block_ptr_ref_43a0(__u1: *mut Block, __u2: *mut BlockSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn new_07b9(__u1: *mut JumpStatement, __u2: *mut JumpStatementSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn new_Suspend_ptr_ref_464c(__u1: *mut Suspend, __u2: *mut SuspendSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn new_b9f6(__u1: *mut SwitchStatement, __u2: *mut SwitchStatementSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }

    #[inline]
    pub unsafe fn new_Throw_ptr_ref_8517(__u1: *mut Throw, __u2: *mut ThrowSourceRanges) -> Self {
        Self { first: __u1 as *mut ZoneObject, second: &raw mut (*__u2).base.base }
    }
}

impl pair<ArchInstResource, i8> {
    #[inline]
    pub unsafe fn new_ArchInstResource_i32_0(__u1: ArchInstResource, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 as i8 }
    }
}

impl pair<FieldAccess, *mut Node> {
    #[inline]
    pub unsafe fn new_FieldAccess_ref_Node_ptr_ref_0(__u1: *mut FieldAccess, __u2: *mut Node) -> Self {
        Self { first: *__u1, second: __u2 }
    }
}

impl pair<*mut Node, Representation> {
    #[inline]
    pub unsafe fn new_TNode_Undefined_Representation_0(__u1: TNode<Undefined>, __u2: Representation) -> Self {
        Self { first: __u1.to_Node_ptr(), second: __u2 }
    }
}

impl pair<*mut Node, *mut Node> {
    #[inline]
    pub unsafe fn new_Effect_Control_0(__u1: Effect, __u2: Control) -> Self {
        Self { first: __u1.base.to_Node_ptr(), second: __u2.base.to_Node_ptr() }
    }
}

impl pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote> {
    #[inline]
    pub unsafe fn ctor_TopLevelLiveRange_ptr_ref_i32_0(this: *mut Self, __u1: *mut TopLevelLiveRange, __u2: i32) {
        (*this).first = __u1;
        LinearScanAllocator_ComputeStateFromManyPredecessors_Vote::ctor(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_b950(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        mut __second_args: __Cr_tuple_39ed7<*mut i32>,
    ) {
        Self::ctor_8355(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }

    #[inline]
    pub unsafe fn ctor_8355(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut TopLevelLiveRange>,
        __second_args: *mut __Cr_tuple_39ed7<*mut i32>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const *mut TopLevelLiveRange>(__first_args);
        LinearScanAllocator_ComputeStateFromManyPredecessors_Vote::ctor(
            &raw mut (*this).second,
            *__Cr_get_T_1086_dd313::<*mut i32>(__second_args),
        );
    }
}

impl pair<OpIndex, OpIndex> {
    #[inline]
    pub unsafe fn new_V_Simd128_ref_V_Simd128_ref_0(__u1: V<WordWithBits<128>>, __u2: V<WordWithBits<128>>) -> Self {
        Self { first: __u1.base, second: __u2.base }
    }
}

impl pair<Type, Type> {
    #[inline]
    pub unsafe fn new_Float64Type_Float64Type_0(__u1: *mut FloatType<64>, __u2: *mut FloatType<64>) -> Self {
        Self { first: (*__u1).base, second: (*__u2).base }
    }

    #[inline]
    pub unsafe fn new_Word32Type_Word32Type_0(__u1: *mut WordType<32>, __u2: *mut WordType<32>) -> Self {
        Self { first: (*__u1).base, second: (*__u2).base }
    }
}

impl pair_V_Word32_V_HeapObject {
    #[inline]
    pub unsafe fn new_V_Word32_ref_34e6(__u1: V<WordWithBits<32>>, __u2: V<ExposedTrustedObject>) -> Self {
        Self { first: __u1, second: V::<HeapObject>::new_T::<ExposedTrustedObject>(__u2) }
    }
}

impl pair_V_Word64_V_Word64 {
    #[inline]
    pub unsafe fn new_6213(__u1: *mut ScopedVar_Word64_6f5f, __u2: *mut ScopedVar_Word64_6f5f) -> Self {
        Self {
            first: Var_Word64_4298::turboshaft_to_V_Word64_Word64_const_1055_afb2f(__u1 as *const Var_Word64_4298),
            second: Var_Word64_4298::turboshaft_to_V_Word64_Word64_const_1055_afb2f(__u2 as *const Var_Word64_4298),
        }
    }

    #[inline]
    pub unsafe fn new_845a(__u1: *mut ScopedVar_Word64_0829, __u2: *mut ScopedVar_Word64_0829) -> Self {
        Self {
            first: Var_Word64_50e4::turboshaft_to_V_Word64_Word64_const_1055_c71c3(__u1 as *const Var_Word64_50e4),
            second: Var_Word64_50e4::turboshaft_to_V_Word64_Word64_const_1055_c71c3(__u2 as *const Var_Word64_50e4),
        }
    }
}

impl pair<*mut InlinedAllocation, SmallZoneVector_InlinedAllocation_ptr_2> {
    #[inline]
    pub unsafe fn ctor_49a2(this: *mut Self, __u1: *mut InlinedAllocation, __u2: *mut Zone) {
        (*this).first = __u1;
        SmallZoneVector_InlinedAllocation_ptr_2::ctor::<{ base_kInlineSize_be768 }>(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_d084(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        mut __second_args: __Cr_tuple_39ed7<*mut *mut Zone>,
    ) {
        Self::ctor_afc6(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }

    #[inline]
    pub unsafe fn ctor_afc6(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut InlinedAllocation>,
        __second_args: *mut __Cr_tuple_39ed7<*mut *mut Zone>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const *mut InlinedAllocation>(__first_args);
        SmallZoneVector_InlinedAllocation_ptr_2::ctor::<{ base_kInlineSize_be768 }>(
            &raw mut (*this).second,
            *__Cr_get_T_1086_dd313::<*mut *mut Zone>(__second_args),
        );
    }
}

impl pair<*mut ValueNode, *mut VirtualObject> {
    #[inline]
    pub unsafe fn new_1e66(__u1: *mut InlinedAllocation, __u2: *mut VirtualObject) -> Self {
        Self { first: &raw mut (*__u1).base.base.base.base, second: __u2 }
    }
}

impl pair<HeapType, u32> {
    #[inline]
    pub unsafe fn __Cr_new_IndependentHeapType_ref_i32_0_IndependentHeapType_ref_i32_ref_155_d87a3(
        __u1: IndependentHeapType,
        __u2: i32,
    ) -> Self {
        Self { first: __u1.to_HeapType(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn new_dcca(__u1: IndependentHeapType, __u2: u32) -> Self {
        Self { first: __u1.to_HeapType(), second: __u2 }
    }
}

impl pair<ValueType, u32> {
    #[inline]
    pub unsafe fn __Cr_new_IndependentHeapType_ref_i32_0_IndependentHeapType_ref_i32_ref_155_8af3a(
        __u1: IndependentHeapType,
        __u2: i32,
    ) -> Self {
        Self { first: __u1.base.to_ValueType(), second: __u2 as u32 }
    }

    #[inline]
    pub unsafe fn new_IndependentValueType_ref_i32_0(__u1: IndependentValueType, __u2: i32) -> Self {
        Self { first: __u1.to_ValueType(), second: __u2 as u32 }
    }
}

impl pair<String16, *mut Value> {
    #[inline]
    pub unsafe fn ctor_String16_ref_Value_ptr_0(this: *mut Self, __u1: *const String16, __u2: *mut *mut Value) {
        String16::v8_inspector_ctor_String16_ref_58ce5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair<btree_iterator_d441, btree_iterator_d441> {
    #[inline]
    pub unsafe fn new_0a61(__p: *mut pair<btree_iterator_d9da, btree_iterator_d9da>) -> Self {
        Self {
            first: btree_iterator_d441::new_a783((*__p).first),
            second: btree_iterator_d441::new_a783((*__p).second),
        }
    }
}

impl pair<*const PendingAssessment, i32> {
    #[inline]
    pub unsafe fn new_PendingAssessment_ptr_i32_0(__p: pair<*mut PendingAssessment, i32>) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair_cad7 {
    #[inline]
    pub unsafe fn new_9291(__p: pair_807c) -> Self {
        Self {
            first: __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::new_T(__p.first),
            second: __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::new_T(__p.second),
        }
    }
}

impl pair_897a {
    #[inline]
    pub unsafe fn new_ad91(__p: pair<__tree_iterator_8a06, __tree_iterator_8a06>) -> Self {
        Self {
            first: __map_iterator::<__tree_iterator_8a06>::new_T(__p.first),
            second: __map_iterator::<__tree_iterator_8a06>::new_T(__p.second),
        }
    }
}

impl pair_Isolate_ptr_3e0a {
    #[inline]
    pub unsafe fn new_Isolate_ptr_b9e2(__p: *mut pair_Isolate_ptr_3e0a) -> Self {
        Self {
            first: (*__p).first,
            second: <shared_ptr<DefaultForegroundTaskRunner>>::__Cr_new_T_8c1f9(&raw mut (*__p).second),
        }
    }
}

impl pair_8f24 {
    #[inline]
    pub unsafe fn new_235d(__p: pair_2165) -> Self {
        Self { first: MaybeDirectHandle::<JSFunction>::new_T_263::<JSFunction>(__p.first), second: __p.second }
    }

    #[inline]
    pub unsafe fn new_3378(__p: pair_Handle_JSFunction_Handle_String_) -> Self {
        Self {
            first: MaybeDirectHandle::<JSFunction>::new_T_263::<JSFunction>(__p.first),
            second: DirectHandle::<String_>::internal_new_T_674_f08ef(__p.second),
        }
    }

    #[inline]
    pub unsafe fn new_c70d(__p: pair_1afd) -> Self {
        Self {
            first: MaybeDirectHandle::<JSFunction>::internal_new_T_271_1b3f5(__p.first),
            second: DirectHandle::<String_>::internal_new_T_674_f08ef(__p.second),
        }
    }
}

impl pair<i32, Stack_Segment> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_95a56(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_b74a4(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_b74a4(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args), second: Stack_Segment::new() }
    }
}

impl pair_const_i32_Global_Value {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_96515(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_37fa1(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_37fa1(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args),
            second: Global::<crate::include::v8_value::Value>::new(),
        }
    }
}

impl pair_const_i32_Handle_ScopeInfo {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_7d910(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_58635(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_58635(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args), second: Handle::<ScopeInfo>::new() }
    }
}

impl pair<i32, JumpOptimizationInfo_JumpInfo> {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_41284(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_b4b2d(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_b4b2d(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const i32>(__first_args),
            second: rt::zeroed!(JumpOptimizationInfo_JumpInfo),
        }
    }
}

impl pair_const_i32_Tagged_ScopeInfo {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_65bfd(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_efb9b(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_efb9b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut i32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut i32>(__first_args),
            second: <internal_Tagged_c3d49<ScopeInfo>>::new(),
        }
    }
}

impl pair_const_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn ctor_pair_i32_String16_ref_f64_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_pair_i32_String16_ref,
        mut __second_args: __Cr_tuple_39ed7<*mut f64>,
    ) {
        Self::ctor_7578(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }

    #[inline]
    pub unsafe fn ctor_7578(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_pair_i32_String16_ref,
        __second_args: *mut __Cr_tuple_39ed7<*mut f64>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) {
        pair::<i32, String16>::ctor_pair_i32_String16_ref(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut pair<i32, String16>>(__first_args),
        );
        (*this).second = *__Cr_get_T_1086_dd313::<*mut f64>(__second_args);
    }
}

impl pair_const_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn ctor_pair_i32_String16_ref_piecewise_construct_t_tuple_pair_i32_String16_r(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_pair_i32_String16_ref,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_pair_i32_String16_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_pair_i32_String16_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_pair_i32_String16_ref,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        pair::<i32, String16>::ctor_pair_i32_String16_ref(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut pair<i32, String16>>(__first_args),
        );
        (*this).second = 0;
    }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_9d032(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_d2c37(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_d2c37(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = 0;
    }
}

impl pair_const_string_pair_usize_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f07ee(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_a1e6c(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_a1e6c(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const basic_string<i8>>(__first_args),
        );
        (*this).second = pair::<usize, usize>::__Cr_new_134_cc165();
    }
}

impl pair_const_string_InstanceType {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_15f7b(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_deb02(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_deb02(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut basic_string<i8>>(__first_args),
        );
        (*this).second = 0;
    }
}

impl pair_const_u32_e47d {
    #[inline]
    pub unsafe fn __Cr_new_u32_ref_piecewise_construct_t_tuple_u32_ref_tuple_213_528af(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_29bbd(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_u32_ref_0_piecewise_construct_t_tuple_u32_ref_ref_tuple_r_29bbd(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut u32>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut u32>(__first_args),
            second: base_Vector_02473::<*mut InliningTree>::new(),
        }
    }
}

impl pair_const_usize_Global_Context {
    #[inline]
    pub unsafe fn new_usize_ref_0f09(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut usize>,
        mut __second_args: tuple_Isolate_ptr_ref_f986,
    ) -> Self {
        Self::new_usize_ref_0a6b(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0_1),
        )
    }

    #[inline]
    pub unsafe fn new_usize_ref_0a6b(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut usize>,
        __second_args: *mut tuple_Isolate_ptr_ref_f986,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0_1,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*mut usize>(__first_args),
            second: Global::<Context>::new_Isolate_ptr_T_367(*get_0_7e61(__second_args), *get_1_1a2c(__second_args)),
        }
    }
}

impl pair<OpIndex, ValueType> {
    #[inline]
    pub unsafe fn __Cr_new_OpIndex_ref_piecewise_construct_t_tuple_OpIndex_ref_tuple_2_00ead(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut OpIndex>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_OpIndex_ref_0_piecewise_construct_t_tuple_OpIndex_ref_ref_tup_abc58(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_OpIndex_ref_0_piecewise_construct_t_tuple_OpIndex_ref_ref_tup_abc58(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut OpIndex>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut OpIndex>(__first_args), second: ValueType::new() }
    }
}

impl pair<String16, *mut PropertyPreview> {
    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__235eb(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_349b6(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_piecewise_construct_t_tuple_String16_ref_tuple__7473e(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut String16>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::__Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_42174(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_349b6(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_58ce5(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*const String16>(__first_args),
        );
        (*this).second = std::ptr::null_mut::<PropertyPreview>();
    }

    #[inline]
    pub unsafe fn __Cr_ctor_String16_ref_0_piecewise_construct_t_tuple_String16_ref_ref_tu_42174(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut String16>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        String16::v8_inspector_ctor_String16_ref_63135(
            &raw mut (*this).first,
            __Cr_get_T_1086_dd313::<*mut String16>(__first_args),
        );
        (*this).second = std::ptr::null_mut::<PropertyPreview>();
    }
}

impl __Cr_pair_0767_40767 {
    #[inline]
    pub unsafe fn new_1c01(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_eafd,
        mut __second_args: __Cr_tuple_39ed7<*mut *mut LoadFixedArrayElement>,
    ) -> Self {
        Self::new_c791(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn op_assign_pair_0767_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        pair::<*mut ValueNode, *mut ValueNode>::__Cr_op_assign_T_a1b69(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn new_c791(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_eafd,
        __second_args: *mut __Cr_tuple_39ed7<*mut *mut LoadFixedArrayElement>,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const pair<*mut ValueNode, *mut ValueNode>>(__first_args),
            second: &raw mut (**__Cr_get_T_1086_dd313::<*mut *mut LoadFixedArrayElement>(__second_args))
                .base
                .base
                .base
                .base,
        }
    }
}

impl pair<*mut crate::include::v8_isolate::Isolate, WasmCompileControls> {
    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_piecewise_construct_t_tuple_Isolate_ptr_ref_tup_aa196(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_b0ca6(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Isolate_ptr_ref_0_piecewise_construct_t_tuple_Isolate_ptr_ref_ref_b0ca6(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut crate::include::v8_isolate::Isolate>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut crate::include::v8_isolate::Isolate>(__first_args),
            second: WasmCompileControls::new(),
        }
    }
}

impl pair<*mut MutablePage, isize> {
    #[inline]
    pub unsafe fn new_MutablePage_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*mut *mut MutablePage>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::new_MutablePage_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn new_MutablePage_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*mut *mut MutablePage>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_T_1086_dd313::<*mut *mut MutablePage>(__first_args), second: 0 }
    }
}

impl pair_Node_ptr_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn __Cr_new_Node_ptr_ref_piecewise_construct_t_tuple_Node_ptr_ref_tuple__2d467(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut Node>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Node_ptr_ref_0_piecewise_construct_t_tuple_Node_ptr_ref_ref_tu_2e184(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Node_ptr_ref_0_piecewise_construct_t_tuple_Node_ptr_ref_ref_tu_2e184(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut Node>(__first_args),
            second: ZoneCompactSet::<MapRef>::new(),
        }
    }
}

impl pair<*mut Node, LoadElimination_FieldInfo> {
    #[inline]
    pub unsafe fn __Cr_new_Node_ptr_ref_piecewise_construct_t_tuple_Node_ptr_ref_tuple__25c23(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut Node>,
        __second_args: __Cr_tuple_ae173,
    ) -> Self {
        Self::__Cr_new_Node_ptr_ref_0_piecewise_construct_t_tuple_Node_ptr_ref_ref_tu_95686(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Node_ptr_ref_0_piecewise_construct_t_tuple_Node_ptr_ref_ref_tu_95686(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut Node>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_T_1086_dd313::<*const *mut Node>(__first_args),
            second: LoadElimination_FieldInfo::new(),
        }
    }
}

impl pair<*mut ValueNode, NodeInfo> {
    #[inline]
    pub unsafe fn ctor_ValueNode_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_39ed7<*const *mut ValueNode>,
        __second_args: __Cr_tuple_ae173,
    ) {
        Self::ctor_ValueNode_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_ValueNode_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_39ed7<*const *mut ValueNode>,
        __second_args: __Cr_tuple_ae173,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_T_1086_dd313::<*const *mut ValueNode>(__first_args);
        (*this).second = rt::zeroed!(NodeInfo);
        NodeInfo::ctor(&raw mut (*this).second);
    }
}

impl pair<tuple_ValueNode_ptr_i32, *mut ValueNode> {
    #[inline]
    pub unsafe fn op_assign_pair_5aab_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        tuple_ValueNode_ptr_i32::__Cr_op_assign_tuple_ValueNode_ptr_i32_ref_95695(
            &raw mut (*this).first,
            &raw mut (*__p).first,
        );
        (*this).second = (*__p).second;
        this
    }
}

impl pair<DefaultForegroundTaskRunner_Nestability, __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn op_assign_pair_Nestability_unique_ptr_Task_ref(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(
            &raw mut (*this).second,
            &raw mut (*__p).second,
        );
        this
    }
}

impl pair<usize, i32> {
    #[inline]
    pub unsafe fn op_assign_const_usize_i32_0(this: *mut Self, __p: *const pair<usize, i32>) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn op_eq_i8_i8_i8_i8(__x: pair<i8, i8>, __y: pair<i8, i8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_f64_f64_f64_f64(__x: pair<f64, f64>, __y: pair<f64, f64>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_f32_f32_f32_f32(__x: pair<f32, f32>, __y: pair<f32, f32>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_i32_i8_i32_i8(__x: pair<i32, i8>, __y: pair<i32, i8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_isize_i8_isize_i8(__x: pair<isize, i8>, __y: pair<isize, i8>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_isize_isize_isize_isize(__x: pair<isize, isize>, __y: pair<isize, isize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_u32_cffd(__x: pair_u32_36f2, __y: pair_u32_36f2) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_4aa6(__x: pair_d290, __y: pair_d290) -> bool {
    __x.first.base.base.op_eq::<1>(__y.first.base.base) && op_eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn op_eq_Node_ptr_usize_Node_ptr_usize(__x: pair<*mut Node, usize>, __y: pair<*mut Node, usize>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_const_Node_ptr_76cf(
    __x: pair_Node_ptr_ZoneCompactSet_MapRef,
    __y: pair_Node_ptr_ZoneCompactSet_MapRef,
) -> bool {
    __x.first == __y.first && crate::src::zone::zone_compact_set::op_eq(__x.second, __y.second)
}

#[inline]
pub unsafe fn op_eq_const_Node_ptr_cca1(
    __x: *const pair<*mut Node, LoadElimination_FieldInfo>,
    __y: *const pair<*mut Node, LoadElimination_FieldInfo>,
) -> bool {
    (*__x).first == (*__y).first && LoadElimination_FieldInfo::op_eq(&raw const (*__x).second, &raw const (*__y).second)
}

#[inline]
pub unsafe fn op_eq_ade7(
    __x: *const pair<StoreRepresentation, StoreRepresentation>,
    __y: *const pair<StoreRepresentation, StoreRepresentation>,
) -> bool {
    op_eq_StoreRepresentation((*__x).first, (*__y).first) && op_eq_StoreRepresentation((*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn op_eq_OpIndex_i32_OpIndex_i32(__x: pair<OpIndex, i32>, __y: pair<OpIndex, i32>) -> bool {
    __x.first.op_eq(__y.first) && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_ValueNode_ptr_daa7(
    __x: pair<*mut ValueNode, *mut ValueNode>,
    __y: pair<*mut ValueNode, *mut ValueNode>,
) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_String16_66e3(
    __x: *const pair<String16, unique_ptr_DictionaryValue>,
    __y: *const pair<String16, unique_ptr_DictionaryValue>,
) -> bool {
    String16::op_eq(&raw const (*__x).first, &raw const (*__y).first)
        && op_eq_DictionaryValue_1c20((*__x).second, (*__y).second)
}

#[inline]
pub unsafe fn op_cmp_f64_u32_f64_u32(__x: pair<f64, u32>, __y: pair<f64, u32>) -> partial_ordering {
    let c = Lambda::call_f64_f64(__synth_three_way_.p(), __x.first, __y.first);
    if !op_eq_partial_ordering(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_u32_u32(__synth_three_way_.p(), __x.second, __y.second).to_partial_ordering()
}

#[inline]
pub unsafe fn op_cmp_i32_String16_i32_String16(
    __x: *const pair<i32, String16>,
    __y: *const pair<i32, String16>,
) -> weak_ordering {
    let c = Lambda::__Cr_call_T_T_const_28_aacb5(__synth_three_way_.p(), (*__x).first, (*__y).first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c.__Cr_to_weak_ordering_const_64f6b();
    }
    Lambda::call_String16_String16(__synth_three_way_.p(), &raw const (*__x).second, &raw const (*__y).second)
}

#[inline]
pub unsafe fn op_cmp_isize_isize_isize_isize(__x: pair<isize, isize>, __y: pair<isize, isize>) -> strong_ordering {
    let c = Lambda::call_isize_isize(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_isize_isize(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn op_cmp_usize_usize_usize_usize(__x: pair<usize, usize>, __y: pair<usize, usize>) -> strong_ordering {
    let c = Lambda::call_usize_usize(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_usize_usize(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn op_cmp_Node_ptr_usize_Node_ptr_usize(
    __x: pair<*mut Node, usize>,
    __y: pair<*mut Node, usize>,
) -> strong_ordering {
    let c = Lambda::__Cr_call_T_T_const_28_7435d::<Node>(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_usize_usize(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn op_cmp_ValueNode_ptr_1701(
    __x: pair<*mut ValueNode, *mut ValueNode>,
    __y: pair<*mut ValueNode, *mut ValueNode>,
) -> strong_ordering {
    let c = Lambda::__Cr_call_T_T_const_28_7435d::<ValueNode>(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::__Cr_call_T_T_const_28_7435d::<ValueNode>(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn swap_span_const_u8_3808(__x: *mut pair_span_const_u8_f2cd, __y: *mut pair_span_const_u8_f2cd) {
    pair_span_const_u8_f2cd::swap_pair_span_const_u8_f2cd_ref(__x, __y);
}

#[inline]
pub unsafe fn make_pair_i8_ptr_ref_mutrtcvoid(
    __t1: *const i8,
    __t2: *mut *mut rt::c_void,
) -> pair<*const i8, *mut rt::c_void> {
    pair::<*const i8, *mut rt::c_void>::new_T_mutrtcvoid_ref_155(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_usize_ref_NodeOrigin_ref(__t1: usize, __t2: *const NodeOrigin) -> pair<usize, NodeOrigin> {
    pair::<usize, NodeOrigin>::__Cr_new_T_T_141_c1d35(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_String16_ref_a23f(
    ret: *mut pair<String16, unique_ptr_DictionaryValue>,
    __t1: *const String16,
    __t2: *mut unique_ptr_DictionaryValue,
) {
    pair::<String16, unique_ptr_DictionaryValue>::ctor_String16_ref_T_155(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_String16_ref_Value_ptr(
    ret: *mut pair<String16, *mut Value>,
    __t1: *const String16,
    __t2: *mut *mut Value,
) {
    pair::<String16, *mut Value>::ctor_String16_ref_Value_ptr_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_i32_ref_String16_ref(ret: *mut pair<i32, String16>, __t1: i32, __t2: *const String16) {
    pair::<i32, String16>::ctor_i32_ref_String16_ref_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_OrderedStats_ref(
    ret: *mut pair_const_string_OrderedStats,
    __t1: *mut basic_string<i8>,
    __t2: *mut CompilationStatistics_OrderedStats,
) {
    pair_const_string_OrderedStats::ctor_string_ref_OrderedStats_ref_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_ref_PhaseStats_ref(
    ret: *mut pair_const_string_PhaseStats,
    __t1: *mut basic_string<i8>,
    __t2: *mut CompilationStatistics_PhaseStats,
) {
    pair_const_string_PhaseStats::ctor_string_ref_PhaseStats_ref_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_u32_ref_NameMap(
    ret: *mut pair_const_u32_NameMap,
    __t1: u32,
    __t2: *mut AdaptiveMap<WireBytesRef>,
) {
    pair_const_u32_NameMap::ctor_u32_ref_NameMap_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_usize_ref_unique_ptr_i8_array(
    __t1: usize,
    __t2: *mut unique_ptr_i8_array,
) -> pair<usize, unique_ptr_i8_array> {
    pair::<usize, unique_ptr_i8_array>::new_usize_ref_unique_ptr_i8_array_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_Isolate_ptr_ref_ecac(
    __t1: *mut crate::include::v8_isolate::Isolate,
    __t2: *mut shared_ptr<DefaultForegroundTaskRunner>,
) -> pair_Isolate_ptr_3e0a {
    pair_Isolate_ptr_3e0a::__Cr_new_T_T_155_6645f(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_FieldAccess_ref_Node_ptr_ref(
    __t1: *mut FieldAccess,
    __t2: *mut Node,
) -> pair<FieldAccess, *mut Node> {
    pair::<FieldAccess, *mut Node>::new_FieldAccess_ref_Node_ptr_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_bf57(
    ret: *mut pair_968c,
    __t1: *mut WasmModuleSignatureStorage,
    __t2: *mut *const Signature<ValueType>,
) {
    *ret = pair_968c::new_ce26(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_String16_ref_6db0(
    ret: *mut pair<String16, unique_ptr_DictionaryValue>,
    __t1: *mut String16,
    __t2: *mut unique_ptr_DictionaryValue,
) {
    pair::<String16, unique_ptr_DictionaryValue>::ctor_String16_ref_fd02(ret, __t1, __t2);
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_PhiOp_ptr_const_OpIndex(__p: *mut pair<*const PhiOp, OpIndex>) -> *const OpIndex {
        &raw const (*__p).second
    }
}

#[inline]
pub unsafe fn get_1_const_PhiOp_ptr_const_OpIndex(__p: *mut pair<*const PhiOp, OpIndex>) -> *const OpIndex {
    __get_pair_1::get_const_PhiOp_ptr_const_OpIndex(__p)
}
