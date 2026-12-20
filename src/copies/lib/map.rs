// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_isolate::Isolate;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__memory::pointer_traits::__Cr___static_fancy_pointer_cast_T_245_164bf;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_AllocationNode, unique_ptr_DisassemblyCollectorImpl, unique_ptr_Location,
    unique_ptr_WasmCode,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::optional_weak_ptr_NativeModule;
use crate::lib::__tree::{
    __tree_02d0, __tree_0a02, __tree_0adf, __tree_0e2a, __tree_108d, __tree_10dd, __tree_141c, __tree_1444,
    __tree_1744, __tree_203a, __tree_22e9, __tree_25a5, __tree_2817, __tree_2d39, __tree_315e, __tree_32b9,
    __tree_3773, __tree_394d, __tree_3988, __tree_3bfc, __tree_3d9c, __tree_41f9, __tree_4209, __tree_42da,
    __tree_44a0, __tree_44c8, __tree_4858, __tree_48ae, __tree_495b, __tree_4a9c, __tree_4b89, __tree_4d58,
    __tree_4dd3, __tree_4e81, __tree_5132, __tree_51c6, __tree_52ea, __tree_5517, __tree_60ba, __tree_60fd,
    __tree_6128, __tree_6390, __tree_697a, __tree_6a1b, __tree_6abb, __tree_6b46, __tree_6eee, __tree_6fc1,
    __tree_72db, __tree_7884, __tree_7a55, __tree_7e15, __tree_8929, __tree_8a3e, __tree_9077, __tree_9bbe,
    __tree_9db1, __tree_9fc5, __tree_a276, __tree_a684, __tree_a883, __tree_a94c, __tree_a958, __tree_a9e4,
    __tree_a9f2, __tree_abb5, __tree_af6c, __tree_b11a, __tree_b4ae, __tree_b5e7, __tree_b65c, __tree_bd99,
    __tree_c0e8, __tree_c15b, __tree_c4d6, __tree_c9f0, __tree_ca2a, __tree_cc9d, __tree_cf6a,
    __tree_const_iterator_055c, __tree_const_iterator_127a, __tree_const_iterator_1824, __tree_const_iterator_1f29,
    __tree_const_iterator_238d, __tree_const_iterator_3291, __tree_const_iterator_32cd, __tree_const_iterator_357b,
    __tree_const_iterator_39c5, __tree_const_iterator_4e56, __tree_const_iterator_58f6, __tree_const_iterator_5a0c,
    __tree_const_iterator_5da7, __tree_const_iterator_6421, __tree_const_iterator_7fff, __tree_const_iterator_81d0,
    __tree_const_iterator_85c9, __tree_const_iterator_8717, __tree_const_iterator_ad51, __tree_const_iterator_b3e7,
    __tree_const_iterator_b46a, __tree_const_iterator_b8db, __tree_const_iterator_bc52, __tree_const_iterator_dbcb,
    __tree_const_iterator_e8ab, __tree_const_iterator_e979, __tree_const_iterator_f790, __tree_const_iterator_feec,
    __tree_const_iterator_ff28, __tree_d122, __tree_d3a3, __tree_d40f, __tree_d41f, __tree_d519, __tree_d801,
    __tree_d895, __tree_dd07, __tree_dd27, __tree_dd37, __tree_e066, __tree_e08b, __tree_e27c, __tree_e423,
    __tree_e626, __tree_e684, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_f258, __tree_f2f9, __tree_f63c,
    __tree_f9f2, __tree_fa61, __tree_ffef, __tree_iterator_02cb, __tree_iterator_0811, __tree_iterator_0941,
    __tree_iterator_0e90, __tree_iterator_2329, __tree_iterator_26cf, __tree_iterator_3062, __tree_iterator_3734,
    __tree_iterator_398c, __tree_iterator_3d01, __tree_iterator_401f, __tree_iterator_48e7, __tree_iterator_4a4b,
    __tree_iterator_4a96, __tree_iterator_50e4, __tree_iterator_5588, __tree_iterator_5bfd, __tree_iterator_5dd4,
    __tree_iterator_6757, __tree_iterator_6f39, __tree_iterator_730f, __tree_iterator_7fcd, __tree_iterator_846b,
    __tree_iterator_85ef, __tree_iterator_8a06, __tree_iterator_8c32, __tree_iterator_8fad, __tree_iterator_9571,
    __tree_iterator_96fd, __tree_iterator_9e58, __tree_iterator_a2d6, __tree_iterator_a7fc, __tree_iterator_a99e,
    __tree_iterator_af71, __tree_iterator_ba7b, __tree_iterator_bb2d, __tree_iterator_be99, __tree_iterator_ce59,
    __tree_iterator_d127, __tree_iterator_d174, __tree_iterator_d237, __tree_iterator_d404, __tree_iterator_d90d,
    __tree_iterator_db61, __tree_iterator_e025, __tree_iterator_e942, __tree_iterator_e97e, __tree_iterator_e9f8,
    __tree_iterator_f3ff, __tree_iterator_f943, __tree_iterator_fd13, __tree_iterator_ff84, __tree_node_11e7,
    __tree_node_5714, __tree_node___value_type_i32_i32_void_ptr, __tree_node_a337, __tree_node_adf4, __tree_node_b2bc,
    __tree_node_base_void_ptr,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_3ab3, __lazy_synth_three_way_comparator_less_7024,
    __lazy_synth_three_way_comparator_less_f64_f64, __lazy_synth_three_way_comparator_less_i32_i32,
    __lazy_synth_three_way_comparator_less_u8_u8, __lazy_synth_three_way_comparator_less_usize_usize,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_598_ee0ff, __Cr_get_T_598_fcd71, __Cr_get_T_610_df36d, __Cr_pair_0767_10767, pair, pair_012b, pair_0a1b,
    pair_0e50, pair_1b37, pair_1f71, pair_1ffd, pair_242c, pair_298f, pair_2a61, pair_3357, pair_36ac, pair_3821,
    pair_3839, pair_4c09, pair_537f, pair_542e, pair_5e38, pair_5efe, pair_6494, pair_64d8, pair_7043, pair_7720,
    pair_7ec6, pair_82a9, pair_82aa, pair_8305, pair_8664, pair_8881, pair_897a, pair_8d4e, pair_8d97,
    pair_Isolate_ptr_3e0a, pair_Node_ptr_ZoneCompactSet_MapRef, pair_a1bc, pair_a41a, pair_af7f, pair_b314, pair_b505,
    pair_b5d2, pair_bc55, pair_c26d, pair_c35d, pair_cc80, pair_const_MapRef_ZoneVector_MapRef,
    pair_const_Node_ptr_e8ba, pair_const_Vector_const_u32_Tree_ptr, pair_const_pair_isize_isize_i32,
    pair_const_string_OrderedStats, pair_const_string_PhaseStats, pair_const_string_const_string,
    pair_const_u32_NameMap, pair_const_usize_0dee, pair_d1c9, pair_d44d, pair_d632, pair_d660, pair_d741, pair_da25,
    pair_e197, pair_e2bc, pair_ea04, pair_ee4d, pair_f221, pair_f45c, pair_f4f5, pair_f571, pair_f590, pair_f75d,
    pair_fa6c, pair_fdb2, pair_ffea,
};
use crate::lib::__utility::piecewise_construct::{piecewise_construct, piecewise_construct_};
use crate::lib::__vector::vector::{__Cr_vector_Node_ptr_6063a, vector_i32};
use crate::lib::map::{
    CompilationPriorities, WasmCompileControlsMap, __Cr_op_ne_T_T_02a41, __lazy_synth_three_way_comparator_2433,
    __lazy_synth_three_way_comparator_419a, __lazy_synth_three_way_comparator_44c5,
    __lazy_synth_three_way_comparator_4840, __lazy_synth_three_way_comparator_78ea,
    __lazy_synth_three_way_comparator_c61e, __map_const_iterator, __map_iterator, __map_value_compare_594b,
    __map_value_compare_Vector_const_u32_3f02, __map_value_compare_c6e9, __map_value_compare_f64_6a9c,
    __map_value_compare_usize_564f, __map_value_compare_usize_76fd, map_2ef9, map_310c, map_40e3, map_44a7, map_7e33,
    map_BasicBlock_ptr_1fcb, map_Impl_ptr_Node_ptr_ImplComparator, map_Impl_ptr_e5d5, map_Isolate_ptr_b792,
    map_Key_20a9, map_Label_ptr_vector_i32, map_MapRef_3bac, map_MoveKey_Dummy_d057, map_MoveKey_usize_5ca7,
    map_Node_ptr_06b6, map_Node_ptr_30b0, map_Node_ptr_63ab, map_Node_ptr_653b, map_OpIndex_5337, map_OpIndex_OpIndex,
    map_OpIndex_usize_9cb4, map_RootIndex_a9c6, map_RpoNumber_a069, map_RpoNumber_b94b, map_String16_0b86,
    map_String16_BreakpointInfo, map_String16_unique_ptr_Location, map_Tagged_Smi_u32_a618, map_ValueNode_ptr_2be6,
    map_ValueNode_ptr_NodeUse, map_Variable_1886, map_Vector_const_u32_40d0, map_ZoneObject_ptr_ba08,
    map_Zone_ptr_usize, map_acea, map_b801, map_const_string_MeasureUnit_less, map_const_string_const_string_less,
    map_const_u8_ptr_15b2, map_ea5a, map_f593, map_f64_u32_less_f64_d453, map_ff67, map_i32_1478, map_i32_2cce,
    map_i32_2fe8, map_i32_3f10, map_i32_6c5d, map_i32_7ec7, map_i32_CaseClause_ptr, map_i32_Handle_Script,
    map_i32_JumpInfo, map_i32_PerContextData, map_i32_Segment, map_i32_V8InspectorSessionImpl_ptr, map_i32_i32,
    map_i32_i32_less_i32_9142, map_i32_unordered_set_i32, map_isize_6e5c, map_isize_9533, map_pair_i32_String16_f64,
    map_pair_i32_String16_i32, map_pair_isize_isize_i32, map_pair_usize_usize_bool, map_pair_usize_usize_u32,
    map_string_41f4, map_string_7210, map_string_OrderedStats, map_string_PhaseStats, map_string_pair_usize_usize,
    map_string_string, map_string_unique_ptr_Calendar, map_string_usize, map_u32_07c7, map_u32_2fd9, map_u32_4b6c,
    map_u32_7b37, map_u32_8547, map_u32_MovableLabel_763d, map_u32_NameMap, map_u32_WireBytesRef, map_u32_bool_962b,
    map_u32_i32, map_u32_string, map_u32_u32, map_u32_vector_UniqueArray_i8, map_u32_vector_pair_u32_u8, map_u8_u8,
    map_usize_6abe, map_usize_83d6, map_usize_RangeStack, map_usize_WasmCodePointer, map_usize_WasmCode_ptr,
    map_usize_eb65, map_usize_u32, map_usize_unique_ptr_AllocationNode, map_usize_unique_ptr_WasmCode, map_usize_usize,
    map_void_ptr_ptr_u8_ptr, multimap_c7b2, multimap_f64_unique_ptr_Task, multimap_usize_CodeEntryMapInfo,
    multimap_usize_i32,
};
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tuple::{
    __Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple,
    tuple_SlotKind_i32_const_void_ptr,
};
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::ast::ast::{Block, CaseClause, JumpStatement, Suspend, SwitchStatement, Throw};
use crate::src::ast::ast_source_ranges::{
    BlockSourceRanges, JumpStatementSourceRanges, SuspendSourceRanges, SwitchStatementSourceRanges, ThrowSourceRanges,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{SourceTextModuleDescriptor_AstRawStringComparer, SourceTextModuleDescriptor_Entry};
use crate::src::base::small_map::SmallMap_map_OpIndex_OpIndex_4_equal_key;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::assembler::JumpOptimizationInfo_JumpInfo;
use crate::src::codegen::label::Label;
use crate::src::common::code_memory_access::{
    ThreadIsolation_JitAllocation, ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation,
    op_eq_pair_const_usize_JitAllocation,
};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Vote, RegisterAllocationData_PhiMapValue, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, BlockAssessments, OperandAsKeyLess};
use crate::src::compiler::code_assembler::CodeAssemblerVariable_Impl;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination_FieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::loop_variable_optimizer::InductionVariable;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::NodeObservation;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7e2e3;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination_FieldOrElementValue;
use crate::src::copies::lib::__algorithm::equal::{equal_647f, equal_89ea};
use crate::src::handles::handles::Handle;
use crate::src::heap::base::stack::Stack_Segment;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::injected_script::InjectedScript_ProtocolPromiseHandler;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStorage_PerContextData;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_BreakpointInfo;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_compilation_unit::ContextScopeInfo;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_OsrPrewalk_OsrScopeState;
use crate::src::maglev::maglev_ir::{InlinedAllocation, IntPtrConstant, RootConstant, Uint32Constant, ValueNode};
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_NodeUse;
use crate::src::maglev::maglev_range::Range;
use crate::src::objects::script::Script;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::profiler::allocation_tracker::AddressToTraceMap_RangeStack;
use crate::src::profiler::profile_generator::InstructionStreamMap_CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::CharacterClassStringLess;
use crate::src::roots::roots::RootIndex;
use crate::src::runtime::runtime_test_wasm::WasmCompileControls;
use crate::src::wasm::inlining_tree::InliningTree;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator_523c;
use crate::src::zone::zone_compact_set::ZoneCompactSet;

impl __map_value_compare_c6e9 {
    #[inline]
    pub unsafe fn call_pair_const_AstRawString_ptr_Entry_ptr_ref_pair_(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptor_Entry>,
    ) -> bool {
        SourceTextModuleDescriptor_AstRawStringComparer::call(
            this as *const SourceTextModuleDescriptor_AstRawStringComparer,
            __x.first,
            __y.first,
        )
    }
}

impl __map_value_compare_f64_6a9c {
    #[inline]
    pub unsafe fn call_pair_const_f64_unique_ptr_Task_ref(
        self,
        __x: pair<f64, __Cr_unique_ptr_Task_abff1>,
        __y: pair<f64, __Cr_unique_ptr_Task_abff1>,
    ) -> bool {
        __Cr_less_755af::<f64> { _empty: 0, _of: std::marker::PhantomData }.call_f64_ref(__x.first, __y.first)
    }
}

impl __map_value_compare_usize_76fd {
    #[inline]
    pub unsafe fn call_pair_const_usize_i32_ref(self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref(__x.first, __y.first)
    }
}

impl __map_value_compare_usize_564f {
    #[inline]
    pub unsafe fn call_pair_const_usize_CodeEntryMapInfo_ref(
        self,
        __x: *const pair<usize, InstructionStreamMap_CodeEntryMapInfo>,
        __y: *const pair<usize, InstructionStreamMap_CodeEntryMapInfo>,
    ) -> bool {
        __Cr_less_755af::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize_ref((*__x).first, (*__y).first)
    }
}

impl __map_value_compare_Vector_const_u32_3f02 {
    #[inline]
    pub unsafe fn call_pair_const_Vector_const_u32_Tree_ptr_ref(
        self,
        __x: *const pair_const_Vector_const_u32_Tree_ptr,
        __y: base_Vector_d161b<u32>,
    ) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, __y)
    }
}

impl __map_value_compare_594b {
    #[inline]
    pub unsafe fn call_pair_1e97_ref(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const InstructionOperand,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl __lazy_synth_three_way_comparator_4840 {
    #[inline]
    pub unsafe fn call_pair_const_i32_i32_ref(
        this: *const Self,
        __lhs: pair<i32, i32>,
        __rhs: pair<i32, i32>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call_i32_ref(__lhs.first, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_419a {
    #[inline]
    pub unsafe fn call_pair_const_usize_JitAllocation_ref(
        this: *const Self,
        __lhs: *const pair<usize, ThreadIsolation_JitAllocation>,
        __rhs: *const pair<usize, ThreadIsolation_JitAllocation>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_usize_usize::call_usize_ref((*__lhs).first, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_c61e {
    #[inline]
    pub unsafe fn call_f64_ref(this: *const Self, __lhs: f64, __rhs: pair<f64, u32>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_f64_f64::call_f64_ref(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_44c5 {
    #[inline]
    pub unsafe fn call_pair_isize_isize_ref(
        this: *const Self,
        __lhs: pair<isize, isize>,
        __rhs: *const pair_const_pair_isize_isize_i32,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_3ab3::call_pair_isize_isize_ref(__lhs, (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_78ea {
    #[inline]
    pub unsafe fn call_tuple_SlotKind_i32_const_void_ptr_ref(
        this: *const Self,
        __lhs: *const tuple_SlotKind_i32_const_void_ptr,
        __rhs: *const pair<tuple_SlotKind_i32_const_void_ptr, i32>,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_7024::call_tuple_SlotKind_i32_const_void_ptr_ref(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_2433 {
    #[inline]
    pub unsafe fn call_u8_ref(this: *const Self, __lhs: u8, __rhs: pair<u8, u8>) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_u8_u8::call_u8_ref(__lhs, __rhs.first)
    }
}

impl rt::Destroy for map_const_string_MeasureUnit_less {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_const_string_MeasureUnit_less) {
        map_const_string_MeasureUnit_less::__Cr_dtor_d9f65(this)
    }
}

impl rt::Destroy for map_i32_unordered_set_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_unordered_set_i32) { map_i32_unordered_set_i32::__Cr_dtor_bb805(this) }
}

impl rt::Destroy for map_i32_Handle_Script {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_Handle_Script) { map_i32_Handle_Script::__Cr_dtor_d75ed(this) }
}

impl rt::Destroy for map_u8_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u8_u8) { map_u8_u8::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for map_u32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_i32) { map_u32_i32::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for map_u32_vector_pair_u32_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_vector_pair_u32_u8) { map_u32_vector_pair_u32_u8::__Cr_dtor_9490b(this) }
}

impl rt::Destroy for map_u32_8547 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_8547) { map_u32_8547::__Cr_dtor_1fe7b(this) }
}

impl rt::Destroy for map_u32_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_u32_u32) { map_u32_u32::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for CompilationPriorities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationPriorities) { CompilationPriorities::__Cr_dtor_d26fd(this) }
}

impl rt::Destroy for map_usize_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_u32) { map_usize_u32::__Cr_dtor_d75ed(this) }
}

impl rt::Destroy for map_usize_eb65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_usize_eb65) { map_usize_eb65::__Cr_dtor_2dc5f(this) }
}

impl rt::Destroy for map_String16_unique_ptr_Location {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_String16_unique_ptr_Location) {
        map_String16_unique_ptr_Location::__Cr_dtor_fe228(this)
    }
}

impl map_const_string_const_string_less {
    #[inline]
    pub unsafe fn ctor_map_const_string_const_string_less_ref(this: *mut Self, __m: *const Self) {
        __tree_9077::ctor___tree_9077_ref(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn insert_pair_const_i8_ptr_const_i8_ptr_0(
        this: *mut Self,
        __p: *mut pair<*const i8, *const i8>,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(__tree_9077::__emplace_unique_pair_const_i8_ptr_const_i8_ptr(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl map_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_map_string_string_ref_33e9a(this: *mut Self, __m: *const Self) {
        __tree_2d39::__Cr_ctor___tree_2d39_ref_46500(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn op_assign_map_string_string_ref(this: *mut Self, __m: *const Self) -> *mut Self {
        __tree_2d39::op_assign___tree_2d39_ref(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn insert_pair_string_string_0(this: *mut Self, __p: *mut pair_const_string_const_string) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(__tree_2d39::__emplace_unique_pair_string_string(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_string_string_ref_87da0(
        this: *mut Self,
        __v: *mut pair_const_string_const_string,
    ) -> pair_b505 {
        pair_b505::__Cr_new_T_185_7f1c3(
            __tree_2d39::__Cr___emplace_unique_pair_const_string_string_pair_const_string_string_ref_1076_82d09(
                &raw mut (*this).__tree_,
                __v,
            ),
        )
    }
}

impl map_Node_ptr_30b0 {
    #[inline]
    pub unsafe fn ctor_map_Node_ptr_30b0_ref(this: *mut Self, __m: *const Self) {
        __tree_d801::__Cr_ctor_T_0ba99(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn insert_70e8(this: *mut Self, __p: *mut pair_Node_ptr_ZoneCompactSet_MapRef) -> pair_3357 {
        pair_3357::__Cr_new_T_185_7f1c3(__tree_d801::__Cr___emplace_unique_T_1076_09751::<
            *mut pair_Node_ptr_ZoneCompactSet_MapRef,
        >(&raw mut (*this).__tree_, __p))
    }

    pub unsafe fn __Cr_op_index_Node_ptr_ref_fc5db(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> *mut ZoneCompactSet<MapRef> {
        &raw mut (*__tree_iterator_85ef::__Cr_op_arrow_const_e5f95(
            &__tree_d801::__emplace_unique_10c2(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Node>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Node_ptr_06b6 {
    #[inline]
    pub unsafe fn ctor_map_Node_ptr_06b6_ref(this: *mut Self, __m: *const Self) {
        __tree_52ea::ctor___tree_52ea_ref(&raw mut (*this).__tree_, &raw const (*__m).__tree_);
    }

    #[inline]
    pub unsafe fn insert_pair_Node_ptr_FieldInfo_0(
        this: *mut Self,
        __p: *mut pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> pair_8d97 {
        pair_8d97::__Cr_new_T_185_7f1c3(__tree_52ea::__emplace_unique_pair_Node_ptr_FieldInfo(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn insert_c0f0(this: *mut Self, __p: *mut pair<*mut Node, LoadElimination_FieldInfo>) -> pair_8d97 {
        pair_8d97::__Cr_new_T_185_7f1c3(__tree_52ea::__emplace_unique_f63e(&raw mut (*this).__tree_, __p))
    }

    pub unsafe fn __Cr_op_index_Node_ptr_ref_b5a1c(
        this: *mut Self,
        __k: *const *mut Node,
    ) -> *mut LoadElimination_FieldInfo {
        &raw mut (*__tree_iterator_e97e::__Cr_op_arrow_const_e5f95(
            &__tree_52ea::__emplace_unique_e2f4(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Node>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_vector_pair_u32_u8 {
    #[inline]
    pub unsafe fn op_assign_map_u32_vector_pair_u32_u8_ref(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_6128::op_assign___tree_6128_ref(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }
}

impl map_u32_8547 {
    #[inline]
    pub unsafe fn op_assign_map_u32_8547_ref(this: *mut Self, __m: *mut Self) -> *mut Self {
        __tree_d40f::op_assign___tree_d40f_ref(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1fe7b(this: *mut Self) { __tree_d40f::__Cr_dtor_34b66(&raw mut (*this).__tree_); }
}

impl map_const_string_MeasureUnit_less {
    #[inline]
    pub unsafe fn __Cr_dtor_d9f65(this: *mut Self) { __tree_315e::__Cr_dtor_b2fc7(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_string_ref_cf1cf(this: *mut Self, __k: *const basic_string<i8>) -> *mut MeasureUnit {
        &raw mut (*__tree_iterator_3d01::__Cr_op_arrow_const_e5f95(
            &__tree_315e::__emplace_unique_e50d(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_unordered_set_i32 {
    #[inline]
    pub unsafe fn __Cr_dtor_bb805(this: *mut Self) { __tree_d3a3::__Cr_dtor_0fbd7(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_i32_ref_de511(this: *mut Self, __k: *const i32) -> *mut unordered_set_i32 {
        &raw mut (*__tree_iterator_be99::__Cr_op_arrow_const_e5f95(
            &__tree_d3a3::__emplace_unique_676c(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_PerContextData {
    #[inline]
    pub unsafe fn __Cr_dtor_f06fc(this: *mut Self) { __tree_a958::__Cr_dtor_18344(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_7f801(this: *mut Self, __k: *const i32) -> usize {
        __tree_a958::__Cr___erase_unique_i32_i32_ref_2222_d5ace(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_i32_ref_c35f3(
        this: *mut Self,
        __k: *const i32,
    ) -> *mut V8ConsoleMessageStorage_PerContextData {
        &raw mut (*__tree_iterator_e942::__Cr_op_arrow_const_e5f95(
            &__tree_a958::__emplace_unique_a4cb(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_isize_6e5c {
    #[inline]
    pub unsafe fn __Cr_dtor_2a842(this: *mut Self) { __tree_495b::__Cr_dtor_a5582(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_isize_ref_73b4(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut InjectedScript_ProtocolPromiseHandler,
    ) -> pair_d1c9 {
        pair_d1c9::__Cr_new_T_185_7f1c3(__tree_495b::__emplace_unique_isize_ref_cacc(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase_isize_ref(this: *mut Self, __k: *const isize) -> usize {
        __tree_495b::__erase_unique_isize(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_isize_ref(this: *mut Self, __k: *const isize) -> __map_iterator<__tree_iterator_a7fc> {
        __map_iterator::<__tree_iterator_a7fc>::new_T(__tree_495b::__Cr_find_isize_isize_ref_1259_3dd49(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn find_isize_ref_const(
        this: *const Self,
        __k: *const isize,
    ) -> __map_const_iterator<__tree_const_iterator_055c> {
        __map_const_iterator::<__tree_const_iterator_055c>::__Cr_new_T_dfe2f(__tree_495b::find_isize_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn __Cr_dtor_592bb(this: *mut Self) { __tree_abb5::__Cr_dtor_3f7d6(&raw mut (*this).__tree_); }
}

impl map_string_41f4 {
    #[inline]
    pub unsafe fn __Cr_dtor_0c69e(this: *mut Self) { __tree_394d::__Cr_dtor_b6468(&raw mut (*this).__tree_); }
}

impl map_string_7210 {
    #[inline]
    pub unsafe fn __Cr_dtor_1d491(this: *mut Self) { __tree_b65c::__Cr_dtor_60246(&raw mut (*this).__tree_); }
}

impl map_string_OrderedStats {
    #[inline]
    pub unsafe fn __Cr_dtor_fadd7(this: *mut Self) { __tree_6fc1::__Cr_dtor_08c44(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_string_OrderedStats_0(
        this: *mut Self,
        __p: *mut pair_const_string_OrderedStats,
    ) -> pair_3821 {
        pair_3821::__Cr_new_T_185_7f1c3(__tree_6fc1::__emplace_unique_pair_string_OrderedStats(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl map_string_PhaseStats {
    #[inline]
    pub unsafe fn __Cr_dtor_e235b(this: *mut Self) { __tree_d41f::__Cr_dtor_d8d14(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_string_PhaseStats_0(
        this: *mut Self,
        __p: *mut pair_const_string_PhaseStats,
    ) -> pair_d660 {
        pair_d660::__Cr_new_T_185_7f1c3(__tree_d41f::__emplace_unique_pair_string_PhaseStats(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl map_u32_vector_UniqueArray_i8 {
    #[inline]
    pub unsafe fn __Cr_dtor_371e9(this: *mut Self) { __tree_1744::__Cr_dtor_04e57(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn try_emplace_usize(this: *mut Self, __k: *const u32, __args: *mut usize) -> pair_f4f5 {
        pair_f4f5::__Cr_new_T_185_7f1c3(__tree_1744::__emplace_unique_10e3(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut usize>(__args),
        ))
    }
}

impl map_u32_NameMap {
    #[inline]
    pub unsafe fn __Cr_dtor_c2830(this: *mut Self) { __tree_c4d6::__Cr_dtor_1a05a(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_pair_u32_NameMap_0(this: *mut Self, __p: *mut pair_const_u32_NameMap) -> pair_1b37 {
        pair_1b37::__Cr_new_T_185_7f1c3(__tree_c4d6::__emplace_unique_pair_u32_NameMap(&raw mut (*this).__tree_, __p))
    }
}

impl map_usize_unique_ptr_AllocationNode {
    #[inline]
    pub unsafe fn __Cr_dtor_19055(this: *mut Self) { __tree_3988::__Cr_dtor_20401(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_usize_ref_e9fa(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut unique_ptr_AllocationNode,
    ) -> pair_8881 {
        pair_8881::__Cr_new_T_185_7f1c3(__tree_3988::__emplace_unique_usize_ref_72c2(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_35071(this: *mut Self, __k: *const usize) -> usize {
        __tree_3988::__Cr___erase_unique_usize_usize_ref_2222_b9ea4(&raw mut (*this).__tree_, __k)
    }
}

impl map_usize_unique_ptr_WasmCode {
    #[inline]
    pub unsafe fn __Cr_dtor_42eaf(this: *mut Self) { __tree_4dd3::__Cr_dtor_49095(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_hint_usize_unique_ptr_WasmCode(
        this: *mut Self,
        __p: __map_const_iterator<__tree_const_iterator_238d>,
        __args: *mut usize,
        __args_3: *mut unique_ptr_WasmCode,
    ) -> __map_iterator<__tree_iterator_af71> {
        __map_iterator::<__tree_iterator_af71>::new_T(
            __tree_4dd3::__emplace_hint_unique_usize_unique_ptr_WasmCode(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_35e5b(this: *mut Self, __k: *const usize) -> usize {
        __tree_4dd3::__Cr___erase_unique_usize_usize_ref_2222_189c9(&raw mut (*this).__tree_, __k)
    }
}

impl map_Isolate_ptr_b792 {
    #[inline]
    pub unsafe fn __Cr_dtor_9b77b(this: *mut Self) { __tree_c0e8::__Cr_dtor_3f269(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn insert_3221(this: *mut Self, __p: *mut pair_Isolate_ptr_3e0a) -> pair_0a1b {
        pair_0a1b::__Cr_new_T_185_7f1c3(__tree_c0e8::__emplace_unique_859f(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_d297(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_5bfd>,
    ) -> __map_iterator<__tree_iterator_5bfd> {
        __map_iterator::<__tree_iterator_5bfd>::new_T(__tree_c0e8::erase___tree_const_iterator_b46a(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b46a::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_03bcf(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut shared_ptr<DefaultForegroundTaskRunner> {
        &raw mut (*__tree_iterator_5bfd::__Cr_op_arrow_const_e5f95(
            &__tree_c0e8::__emplace_unique_2b65(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_OpIndex_5337 {
    #[inline]
    pub unsafe fn __Cr_dtor_4bc79(this: *mut Self) { __tree_e08b::__Cr_dtor_c8b3c(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_1c6c(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_96fd>,
    ) -> __map_iterator<__tree_iterator_96fd> {
        __map_iterator::<__tree_iterator_96fd>::new_T(__tree_e08b::erase___tree_const_iterator_8717(
            &raw mut (*this).__tree_,
            __tree_const_iterator_8717::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn find_OpIndex_ref(this: *mut Self, __k: *const OpIndex) -> __map_iterator<__tree_iterator_96fd> {
        __map_iterator::<__tree_iterator_96fd>::new_T(__tree_e08b::find_OpIndex(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn __Cr_op_index_OpIndex_ref_ce992(
        this: *mut Self,
        __k: *const OpIndex,
    ) -> *mut SmallMap_map_OpIndex_OpIndex_4_equal_key {
        &raw mut (*__tree_iterator_96fd::__Cr_op_arrow_const_e5f95(
            &__tree_e08b::__emplace_unique_f21e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Key_20a9 {
    #[inline]
    pub unsafe fn __Cr_dtor_7621f(this: *mut Self) { __tree_697a::__Cr_dtor_00cdb(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_Key_ref_63d3(
        this: *mut Self,
        __args: *const NativeModuleCache_Key,
        __args_2: *mut optional_weak_ptr_NativeModule,
    ) -> pair_1f71 {
        pair_1f71::__Cr_new_T_185_7f1c3(__tree_697a::__emplace_unique_Key_ref_bc02(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_Key_ref_nullopt_t_ref(
        this: *mut Self,
        __args: *mut NativeModuleCache_Key,
        __args_2: *const nullopt_t,
    ) -> pair_1f71 {
        pair_1f71::__Cr_new_T_185_7f1c3(__tree_697a::__emplace_unique_Key_ref_nullopt_t_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_c526(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_4a96>,
    ) -> __map_iterator<__tree_iterator_4a96> {
        __map_iterator::<__tree_iterator_4a96>::new_T(__tree_697a::erase___tree_const_iterator_81d0(
            &raw mut (*this).__tree_,
            __tree_const_iterator_81d0::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_Key_ref_86bda(this: *mut Self, __k: *const NativeModuleCache_Key) -> usize {
        __tree_697a::__Cr___erase_unique_Key_Key_ref_2222_7c40c(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_Key_ref(
        this: *mut Self,
        __k: *const NativeModuleCache_Key,
    ) -> __map_iterator<__tree_iterator_4a96> {
        __map_iterator::<__tree_iterator_4a96>::new_T(__tree_697a::__Cr_find_Key_Key_ref_1259_be432(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(
        this: *mut Self,
        __k: *const NativeModuleCache_Key,
    ) -> __map_iterator<__tree_iterator_4a96> {
        __map_iterator::<__tree_iterator_4a96>::new_T(__tree_697a::__lower_bound_unique_Key(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_String16_0b86 {
    #[inline]
    pub unsafe fn __Cr_dtor_cdc9b(this: *mut Self) { __tree_9bbe::__Cr_dtor_ecb02(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_183c(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_ff84>,
    ) -> __map_iterator<__tree_iterator_ff84> {
        __map_iterator::<__tree_iterator_ff84>::new_T(__tree_9bbe::erase___tree_const_iterator_5a0c(
            &raw mut (*this).__tree_,
            __tree_const_iterator_5a0c::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_34fb2(this: *mut Self) { __tree_9bbe::__Cr_clear_a75a7(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_String16_ref_e45e5(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut unique_ptr_DisassemblyCollectorImpl {
        &raw mut (*__tree_iterator_ff84::__Cr_op_arrow_const_e5f95(
            &__tree_9bbe::__emplace_unique_5e26(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_String16_unique_ptr_Location {
    #[inline]
    pub unsafe fn __Cr_dtor_fe228(this: *mut Self) { __tree_0a02::__Cr_dtor_3dfca(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_String16_ref_unique_ptr_Location(
        this: *mut Self,
        __args: *const String16,
        __args_2: *mut unique_ptr_Location,
    ) -> pair_3839 {
        pair_3839::__Cr_new_T_185_7f1c3(__tree_0a02::__emplace_unique_String16_ref_unique_ptr_Location(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_String16_BreakpointInfo {
    #[inline]
    pub unsafe fn __Cr_dtor_987bd(this: *mut Self) { __tree_5132::__Cr_dtor_f8972(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn erase___map_iterator_1bb1(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_48e7>,
    ) -> __map_iterator<__tree_iterator_48e7> {
        __map_iterator::<__tree_iterator_48e7>::new_T(__tree_5132::erase___tree_const_iterator_b8db(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b8db::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_clear_aa382(this: *mut Self) { __tree_5132::__Cr_clear_3de75(&raw mut (*this).__tree_); }

    pub unsafe fn __Cr_op_index_String16_ref_92196(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut V8DebuggerAgentImpl_BreakpointInfo {
        &raw mut (*__tree_iterator_48e7::__Cr_op_arrow_const_e5f95(
            &__tree_5132::__emplace_unique_d98d(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const String16>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_CaseClause_ptr {
    #[inline]
    pub unsafe fn rbegin_const(
        this: *const Self,
    ) -> reverse_iterator<__map_const_iterator<__tree_const_iterator_e8ab>> {
        reverse_iterator::<__map_const_iterator<__tree_const_iterator_e8ab>>::new(Self::end_const::<__tree_node_11e7>(
            this,
        ))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const i32) -> bool {
        __Cr_op_ne_T_T_02a41::<i32, *mut CaseClause, __tree_node_11e7>(
            Self::__Cr_find_i32_ref_const_dff29(this, __k),
            Self::end_const::<__tree_node_11e7>(this),
        )
    }
}

impl map_ff67 {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator<__tree_const_iterator_32cd> {
        Self::begin_const(this)
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator<__tree_const_iterator_32cd> { Self::end_const(this) }

    #[inline]
    pub unsafe fn insert_9560(this: *mut Self, __p: *mut pair_e2bc) -> pair_242c {
        pair_242c::__Cr_new_T_185_7f1c3(__tree_6a1b::__emplace_unique_a182(&raw mut (*this).__tree_, __p))
    }
}

impl map_usize_eb65 {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ThreadIsolation_StlAllocator_pair_const_usize_JitAllocation {
        __tree_ca2a::__Cr___alloc_const_24d52(&raw const (*this).__tree_)
    }

    #[inline]
    pub unsafe fn emplace_usize_ref_JitAllocation(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut ThreadIsolation_JitAllocation,
    ) -> pair_a1bc {
        pair_a1bc::__Cr_new_T_185_7f1c3(__tree_ca2a::__emplace_unique_usize_ref_JitAllocation(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_hint_usize_ref_JitAllocation_ref(
        this: *mut Self,
        __p: __map_const_iterator<__tree_const_iterator_7fff>,
        __args: *const usize,
        __args_3: *mut ThreadIsolation_JitAllocation,
    ) -> __map_iterator<__tree_iterator_a99e> {
        __map_iterator::<__tree_iterator_a99e>::new_T(
            __tree_ca2a::__emplace_hint_unique_usize_ref_JitAllocation_ref(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn insert_5b84(
        this: *mut Self,
        __first: __map_iterator<__tree_iterator_a99e>,
        __last: __map_iterator<__tree_iterator_a99e>,
    ) {
        __tree_ca2a::__insert_range_unique_192b(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_fadcc(this: *mut Self, __k: *const usize) -> usize {
        __tree_ca2a::__Cr___erase_unique_usize_usize_ref_2222_fb9c3(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn merge_less_usize(this: *mut Self, __source: *mut Self) {
        rt::check!(op_eq_pair_const_usize_JitAllocation(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        __tree_ca2a::__node_handle_merge_unique_8a38(&raw mut (*this).__tree_, &raw mut (*__source).__tree_);
    }

    #[inline]
    pub unsafe fn lower_bound_usize_ref(this: *mut Self, __k: *const usize) -> __map_iterator<__tree_iterator_a99e> {
        __map_iterator::<__tree_iterator_a99e>::new_T(__tree_ca2a::__lower_bound_unique_usize(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_const_u8_ptr_15b2 {
    #[inline]
    pub unsafe fn emplace_u8_ptr_PageMemoryRegion_ptr_ref(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> pair_ee4d {
        pair_ee4d::__Cr_new_T_185_7f1c3(__tree_f258::__emplace_unique_u8_ptr_PageMemoryRegion_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase_u8_ptr_ref(this: *mut Self, __k: *const *const u8) -> usize {
        __tree_f258::__erase_unique_const_u8_ptr(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn upper_bound_u8_ptr_ref(
        this: *const Self,
        __k: *const *const u8,
    ) -> __map_const_iterator<__tree_const_iterator_bc52> {
        __map_const_iterator::<__tree_const_iterator_bc52>::__Cr_new_T_dfe2f(
            __tree_f258::__upper_bound_unique_const_u8_ptr(&raw const (*this).__tree_, __k),
        )
    }
}

impl map_40e3 {
    #[inline]
    pub unsafe fn emplace_7e26(
        this: *mut Self,
        __args: *const *const AstRawString,
        __args_2: *mut *const SourceTextModuleDescriptor_Entry,
    ) -> pair_af7f {
        pair_af7f::__Cr_new_T_185_7f1c3(__tree_a9f2::__emplace_unique_989c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_7e33 {
    #[inline]
    pub unsafe fn emplace_3dd1(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> pair_8664 {
        pair_8664::__Cr_new_T_185_7f1c3(__tree_b5e7::__emplace_unique_248c(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_void_ptr_ptr_u8_ptr {
    #[inline]
    pub unsafe fn emplace_void_ptr_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *mut *const rt::c_void,
        __args_2: *mut *mut rt::c_void,
    ) -> pair_36ac {
        pair_36ac::__Cr_new_T_185_7f1c3(__tree_dd37::__emplace_unique_void_ptr_ptr_ref_mutrtcvoid(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound_void_ptr_ptr_ref(
        this: *mut Self,
        __k: *const *mut *const rt::c_void,
    ) -> __map_iterator<__tree_iterator_5588> {
        __map_iterator::<__tree_iterator_5588>::new_T(__tree_dd37::__lower_bound_unique_void_ptr_ptr(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_6c5d {
    #[inline]
    pub unsafe fn emplace_i32_ref_OsrScopeState_ref(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *const MaglevGraphBuilder_OsrPrewalk_OsrScopeState,
    ) -> pair_7043 {
        pair_7043::__Cr_new_T_185_7f1c3(__tree_1444::__emplace_unique_i32_ref_OsrScopeState_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_i32_i32_less_i32_9142 {
    #[inline]
    pub unsafe fn emplace_i32_ref_i32_ref(this: *mut Self, __args: *const i32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_6390::__emplace_unique_i32_ref_i32_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_i32(this: *mut Self, __args: *mut u32, __args_2: *mut i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_6390::__emplace_unique_u32_ref_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn insert_pair_const_i32_i32_ref(this: *mut Self, __v: *mut pair<i32, i32>) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_6390::__emplace_unique_pair_const_i32_i32(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn try_emplace_i32(this: *mut Self, __k: *const i32, __args: *mut i32) -> pair_b5d2 {
        pair_b5d2::__Cr_new_T_185_7f1c3(__tree_6390::__emplace_unique_04bb(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__args),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_ref_8767c(this: *mut Self, __k: *const i32) -> __map_iterator<__tree_iterator_730f> {
        __map_iterator::<__tree_iterator_730f>::new_T(__tree_6390::__Cr_find_i32_ref_1259_36919(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const i32) -> __map_iterator<__tree_iterator_730f> {
        __map_iterator::<__tree_iterator_730f>::new_T(__tree_6390::__lower_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound_const(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<__tree_const_iterator_5da7> {
        __map_const_iterator::<__tree_const_iterator_5da7>::__Cr_new_T_dfe2f(
            __tree_6390::__lower_bound_unique_i32_const(&raw const (*this).__tree_, __k),
        )
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const i32) -> __map_iterator<__tree_iterator_730f> {
        __map_iterator::<__tree_iterator_730f>::new_T(__tree_6390::__upper_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound_const(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<__tree_const_iterator_5da7> {
        __map_const_iterator::<__tree_const_iterator_5da7>::__Cr_new_T_dfe2f(
            __tree_6390::__upper_bound_unique_i32_const(&raw const (*this).__tree_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_i32_ref_73ce8(this: *mut Self, __k: *const i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::__Cr_op_arrow_const_c6c03(
            &__tree_6390::__emplace_unique_7d92(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at(this: *const Self, __k: *const i32) -> *const i32 {
        let mut parts = __tree_6390::__find_equal_i32_ref_const_1437(&raw const (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw const (*__tree_node___value_type_i32_i32_void_ptr::__get_value(
            __Cr___static_fancy_pointer_cast_T_245_164bf::<
                __tree_node_base_void_ptr,
                __tree_node___value_type_i32_i32_void_ptr,
            >(*child),
        ))
        .second
    }
}

impl map_i32_2cce {
    #[inline]
    pub unsafe fn emplace_i32_ref_51c8(
        this: *mut Self,
        __args: *const i32,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair_82a9 {
        pair_82a9::__Cr_new_T_185_7f1c3(__tree_e423::__emplace_unique_i32_ref_395c(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_i32_ref_7dbf(
        this: *mut Self,
        __args: *mut i32,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, WasmLoadElimination_FieldOrElementValue>,
    ) -> pair_82a9 {
        pair_82a9::__Cr_new_T_185_7f1c3(__tree_e423::__emplace_unique_i32_ref_28a3(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_b4705(this: *mut Self, __k: *const i32) -> usize {
        __tree_e423::__erase_unique_i32(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_309c6(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<__tree_const_iterator_58f6> {
        __map_const_iterator::<__tree_const_iterator_58f6>::__Cr_new_T_dfe2f(
            __tree_e423::__Cr_find_i32_i32_ref_const_1267_66ea8(&raw const (*this).__tree_, __k),
        )
    }
}

impl map_isize_9533 {
    #[inline]
    pub unsafe fn emplace_isize_ref_IntPtrConstant_ptr_ref(
        this: *mut Self,
        __args: *mut isize,
        __args_2: *mut *mut IntPtrConstant,
    ) -> pair_e197 {
        pair_e197::__Cr_new_T_185_7f1c3(__tree_d519::__emplace_unique_isize_ref_IntPtrConstant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_isize_ref(this: *mut Self, __k: *const isize) -> __map_iterator<__tree_iterator_4a4b> {
        __map_iterator::<__tree_iterator_4a4b>::new_T(__tree_d519::find_isize(&raw mut (*this).__tree_, __k))
    }
}

impl map_u8_u8 {
    #[inline]
    pub unsafe fn emplace_u8_ref_i32(this: *mut Self, __args: *mut u8, __args_2: *mut i32) -> pair_f75d {
        pair_f75d::__Cr_new_T_185_7f1c3(__tree_cc9d::__emplace_unique_u8_ref_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_u8_ref(this: *const Self, __k: *const u8) -> __map_const_iterator<__tree_const_iterator_357b> {
        __map_const_iterator::<__tree_const_iterator_357b>::__Cr_new_T_dfe2f(__tree_cc9d::find_u8(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_u32_bool_962b {
    #[inline]
    pub unsafe fn emplace_u32_ref_bool_ref(this: *mut Self, __args: *mut u32, __args_2: *mut bool) -> pair_b314 {
        pair_b314::__Cr_new_T_185_7f1c3(__tree_a684::__emplace_unique_u32_ref_bool_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    pub unsafe fn __Cr_op_index_u32_ref_2a593(this: *mut Self, __k: *mut u32) -> *mut bool {
        &raw mut (*__tree_iterator_398c::__Cr_op_arrow_const_c6c03(
            &__tree_a684::__emplace_unique_e5ae(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_4b6c {
    #[inline]
    pub unsafe fn emplace_u32_ref_cdf0(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut base_Vector_02473<*mut InliningTree>,
    ) -> pair_d44d {
        pair_d44d::__Cr_new_T_185_7f1c3(__tree_4d58::__emplace_unique_u32_ref_8a1a(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_u32_ref_48476(this: *mut Self, __k: *const u32) -> __map_iterator<__tree_iterator_5dd4> {
        __map_iterator::<__tree_iterator_5dd4>::new_T(__tree_4d58::__Cr_find_u32_ref_1259_92b6f(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_u32_ref_5e8c0(
        this: *mut Self,
        __k: *mut u32,
    ) -> *mut base_Vector_02473<*mut InliningTree> {
        &raw mut (*__tree_iterator_5dd4::__Cr_op_arrow_const_e5f95(
            &__tree_4d58::__emplace_unique_7c99(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_2fd9 {
    #[inline]
    pub unsafe fn emplace_u32_ref_d064(
        this: *mut Self,
        __args: *const u32,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair_f221 {
        pair_f221::__Cr_new_T_185_7f1c3(__tree_3bfc::__emplace_unique_u32_ref_845d(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_u32_ref_4518(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair_f221 {
        pair_f221::__Cr_new_T_185_7f1c3(__tree_3bfc::__emplace_unique_u32_ref_2b5d(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_erase_u32_ref_b91fc(this: *mut Self, __k: *const u32) -> usize {
        __tree_3bfc::__Cr___erase_unique_u32_u32_ref_2222_bd5a9(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_u32_ref_const(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<__tree_const_iterator_3291> {
        __map_const_iterator::<__tree_const_iterator_3291>::__Cr_new_T_dfe2f(__tree_3bfc::find_u32_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_u32_07c7 {
    #[inline]
    pub unsafe fn emplace_u32_ref_Uint32Constant_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Uint32Constant,
    ) -> pair_bc55 {
        pair_bc55::__Cr_new_T_185_7f1c3(__tree_f9f2::__emplace_unique_u32_ref_Uint32Constant_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_u32_MovableLabel_763d {
    #[inline]
    pub unsafe fn emplace_u32_ref_Zone_ptr_ref(
        this: *mut Self,
        __args: *mut u32,
        __args_2: *mut *mut Zone,
    ) -> pair_f590 {
        pair_f590::__Cr_new_T_185_7f1c3(__tree_4e81::__emplace_unique_u32_ref_Zone_ptr_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_usize {
    #[inline]
    pub unsafe fn emplace_usize_ref_usize_ref(this: *mut Self, __args: *mut usize, __args_2: *mut usize) -> pair_5efe {
        pair_5efe::__Cr_new_T_185_7f1c3(__tree_e684::__emplace_unique_usize_ref_usize_ref(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase___map_const_iterator_5da6(
        this: *mut Self,
        __p: __map_const_iterator<__tree_const_iterator_85c9>,
    ) -> __map_iterator<__tree_iterator_8c32> {
        __map_iterator::<__tree_iterator_8c32>::new_T(__tree_e684::__Cr_erase_T_fe707::<__tree_node_5714>(
            &raw mut (*this).__tree_,
            __p.__i_,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound_usize_ref_const(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<__tree_const_iterator_85c9> {
        __map_const_iterator::<__tree_const_iterator_85c9>::__Cr_new_T_dfe2f(
            __tree_e684::__lower_bound_unique_usize_const(&raw const (*this).__tree_, __k),
        )
    }
}

impl map_RootIndex_a9c6 {
    #[inline]
    pub unsafe fn emplace_RootIndex_ref_73d7(
        this: *mut Self,
        __args: *mut RootIndex,
        __args_2: *mut *mut RootConstant,
    ) -> pair_0e50 {
        pair_0e50::__Cr_new_T_185_7f1c3(__tree_10dd::__emplace_unique_RootIndex_ref_39aa(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_RootIndex_ref(this: *mut Self, __k: *const RootIndex) -> __map_iterator<__tree_iterator_7fcd> {
        __map_iterator::<__tree_iterator_7fcd>::new_T(__tree_10dd::find_RootIndex(&raw mut (*this).__tree_, __k))
    }
}

impl map_Tagged_Smi_u32_a618 {
    #[inline]
    pub unsafe fn emplace_Tagged_Smi_ref_u32(
        this: *mut Self,
        __args: *mut Tagged_Smi,
        __args_2: *mut u32,
    ) -> pair_d632 {
        pair_d632::__Cr_new_T_185_7f1c3(__tree_4b89::__emplace_unique_Tagged_Smi_ref_u32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn find_Tagged_Smi_ref(this: *mut Self, __k: *const Tagged_Smi) -> __map_iterator<__tree_iterator_26cf> {
        __map_iterator::<__tree_iterator_26cf>::new_T(__tree_4b89::find_Tagged_Smi(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn op_index_Tagged_Smi_ref(this: *mut Self, __k: *const Tagged_Smi) -> *mut u32 {
        &raw mut (*__tree_iterator_26cf::__Cr_op_arrow_const_e5f95(
            &__tree_4b89::__emplace_unique_7402(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const Tagged_Smi>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_ZoneObject_ptr_ba08 {
    #[inline]
    pub unsafe fn emplace_Block_ptr_ref_6f61(
        this: *mut Self,
        __args: *mut *mut Block,
        __args_2: *mut *mut BlockSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__emplace_unique_Block_ptr_ref_0d04(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_c4aa(
        this: *mut Self,
        __args: *mut *mut JumpStatement,
        __args_2: *mut *mut JumpStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__emplace_unique_3aff(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Suspend_ptr_ref_726b(
        this: *mut Self,
        __args: *mut *mut Suspend,
        __args_2: *mut *mut SuspendSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__emplace_unique_Suspend_ptr_ref_30ca(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_eff8(
        this: *mut Self,
        __args: *mut *mut SwitchStatement,
        __args_2: *mut *mut SwitchStatementSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__emplace_unique_8a05(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_Throw_ptr_ref_b099(
        this: *mut Self,
        __args: *mut *mut Throw,
        __args_2: *mut *mut ThrowSourceRanges,
    ) -> pair_5e38 {
        pair_5e38::__Cr_new_T_185_7f1c3(__tree_3773::__emplace_unique_Throw_ptr_ref_02a7(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_MoveKey_Dummy_d057 {
    #[inline]
    pub unsafe fn emplace_MoveKey_ref_Dummy(
        this: *mut Self,
        __args: *mut MoveKey,
        __args_2: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> pair_298f {
        pair_298f::__Cr_new_T_185_7f1c3(__tree_44a0::__emplace_unique_MoveKey_ref_Dummy(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_MoveKey_usize_5ca7 {
    #[inline]
    pub unsafe fn emplace_MoveKey_ref_i32(this: *mut Self, __args: *mut MoveKey, __args_2: *mut i32) -> pair_4c09 {
        pair_4c09::__Cr_new_T_185_7f1c3(__tree_6abb::__emplace_unique_MoveKey_ref_i32(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_Node_ptr_63ab {
    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_4f0b(
        this: *mut Self,
        __args: *mut *mut Node,
        __args_2: *mut compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair_542e {
        pair_542e::__Cr_new_T_185_7f1c3(__tree_6b46::__emplace_unique_Node_ptr_ref_2044(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn emplace_Node_ptr_ref_4376(
        this: *mut Self,
        __args: *const *mut Node,
        __args_2: *const compiler_PersistentMap_7e2e3<*mut Node, CsaLoadElimination_FieldInfo>,
    ) -> pair_542e {
        pair_542e::__Cr_new_T_185_7f1c3(__tree_6b46::__emplace_unique_Node_ptr_ref_3f03(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_44a7 {
    #[inline]
    pub unsafe fn emplace_9c50(
        this: *mut Self,
        __args: *const *mut TopLevelLiveRange,
        __args_2: *mut i32,
    ) -> pair_012b {
        pair_012b::__Cr_new_T_185_7f1c3(__tree_d122::__Cr___emplace_unique_T_T_1076_afe97(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_Variable_1886 {
    #[inline]
    pub unsafe fn __Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_b12f2(
        this: *mut Self,
        __args: *const Variable,
        __args_2: *const *mut Node,
    ) -> pair_ea04 {
        pair_ea04::__Cr_new_T_185_7f1c3(
            __tree_af6c::__Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_aba7d(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn __Cr_emplace_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1185_d7adb(
        this: *mut Self,
        __args: *mut Variable,
        __args_2: *mut *mut Node,
    ) -> pair_ea04 {
        pair_ea04::__Cr_new_T_185_7f1c3(
            __tree_af6c::__Cr___emplace_unique_Variable_ref_Node_ptr_ref_Variable_ref_Node_ptr_ref_1076_2ac14(
                &raw mut (*this).__tree_,
                __args,
                __args_2,
            ),
        )
    }

    #[inline]
    pub unsafe fn erase_Variable_ref(this: *mut Self, __k: *const Variable) -> usize {
        __tree_af6c::__erase_unique_Variable(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_Variable_ref(
        this: *const Self,
        __k: *const Variable,
    ) -> __map_const_iterator<__tree_const_iterator_127a> {
        __map_const_iterator::<__tree_const_iterator_127a>::__Cr_new_T_dfe2f(__tree_af6c::find_Variable_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_f593 {
    #[inline]
    pub unsafe fn emplace_f0e0(
        this: *mut Self,
        __args: *mut *mut InlinedAllocation,
        __args_2: *mut *mut Zone,
    ) -> pair_6494 {
        pair_6494::__Cr_new_T_185_7f1c3(__tree_b11a::__emplace_unique_1803(&raw mut (*this).__tree_, __args, __args_2))
    }

    #[inline]
    pub unsafe fn try_emplace_Zone_ptr(
        this: *mut Self,
        __k: *const *mut InlinedAllocation,
        __args: *mut *mut Zone,
    ) -> pair_6494 {
        pair_6494::__Cr_new_T_185_7f1c3(__tree_b11a::__emplace_unique_9e2a(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut InlinedAllocation>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut *mut Zone>(__args),
        ))
    }
}

impl map_ValueNode_ptr_NodeUse {
    #[inline]
    pub unsafe fn emplace_ValueNode_ptr_ref_NodeUse(
        this: *mut Self,
        __args: *mut *mut ValueNode,
        __args_2: *mut LiveRangeAndNextUseProcessor_NodeUse,
    ) -> pair_fdb2 {
        pair_fdb2::__Cr_new_T_185_7f1c3(__tree_02d0::__emplace_unique_ValueNode_ptr_ref_NodeUse(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_usize_WasmCode_ptr {
    #[inline]
    pub unsafe fn emplace_hint_usize_WasmCode_ptr_ref(
        this: *mut Self,
        __p: __map_const_iterator<__tree_const_iterator_dbcb>,
        __args: *mut usize,
        __args_3: *mut *mut WasmCode,
    ) -> __map_iterator<__tree_iterator_d237> {
        __map_iterator::<__tree_iterator_d237>::new_T(
            __tree_f2f9::__emplace_hint_unique_usize_WasmCode_ptr_ref(
                &raw mut (*this).__tree_,
                __p.__i_,
                __args,
                __args_3,
            )
            .first,
        )
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_78e69(this: *mut Self, __k: *const usize) -> usize {
        __tree_f2f9::__Cr___erase_unique_usize_usize_ref_2222_33a40(&raw mut (*this).__tree_, __k)
    }
}

impl map_ea5a {
    #[inline]
    pub unsafe fn insert_28d2(
        this: *mut Self,
        __p: *mut pair<*const AstRawString, *const SourceTextModuleDescriptor_Entry>,
    ) -> pair_af7f {
        pair_af7f::__Cr_new_T_185_7f1c3(__tree_c15b::__emplace_unique_1945(&raw mut (*this).__tree_, __p))
    }
}

impl map_i32_1478 {
    #[inline]
    pub unsafe fn insert_pair_i32_PhiMapValue_ptr_0(
        this: *mut Self,
        __p: *mut pair<i32, *mut RegisterAllocationData_PhiMapValue>,
    ) -> pair_f45c {
        pair_f45c::__Cr_new_T_185_7f1c3(__tree_fa61::__emplace_unique_pair_i32_PhiMapValue_ptr(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl map_pair_isize_isize_i32 {
    #[inline]
    pub unsafe fn insert_pair_pair_isize_isize_i32_0(
        this: *mut Self,
        __p: *mut pair_const_pair_isize_isize_i32,
    ) -> pair_537f {
        pair_537f::__Cr_new_T_185_7f1c3(__tree_3d9c::__emplace_unique_pair_pair_isize_isize_i32(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn erase_pair_isize_isize_ref(this: *mut Self, __k: *const pair<isize, isize>) -> usize {
        __tree_3d9c::__erase_unique_pair_isize_isize(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn find_pair_isize_isize_ref(
        this: *const Self,
        __k: *const pair<isize, isize>,
    ) -> __map_const_iterator<__tree_const_iterator_4e56> {
        __map_const_iterator::<__tree_const_iterator_4e56>::__Cr_new_T_dfe2f(__tree_3d9c::find_pair_isize_isize_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_310c {
    #[inline]
    pub unsafe fn insert_3d9f(this: *mut Self, __p: *mut pair_fa6c) -> pair_64d8 {
        pair_64d8::__Cr_new_T_185_7f1c3(__tree_41f9::__emplace_unique_a1c7(&raw mut (*this).__tree_, __p))
    }
}

impl map_acea {
    #[inline]
    pub unsafe fn insert_5004(this: *mut Self, __p: *mut pair<tuple_SlotKind_i32_const_void_ptr, i32>) -> pair_d741 {
        pair_d741::__Cr_new_T_185_7f1c3(__tree_2817::__emplace_unique_0aa3(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn find_tuple_SlotKind_i32_const_void_ptr_ref(
        this: *const Self,
        __k: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> __map_const_iterator<__tree_const_iterator_feec> {
        __map_const_iterator::<__tree_const_iterator_feec>::__Cr_new_T_dfe2f(__tree_2817::find_955d(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_usize_6abe {
    #[inline]
    pub unsafe fn insert_338d(this: *mut Self, __p: *mut pair_const_usize_0dee) -> pair_7720 {
        pair_7720::__Cr_new_T_185_7f1c3(__tree_a9e4::__emplace_unique_b5b3(&raw mut (*this).__tree_, __p))
    }

    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_ead86(this: *mut Self, __k: *const usize) -> usize {
        __tree_a9e4::__Cr___erase_unique_usize_usize_ref_2222_9eae6(&raw mut (*this).__tree_, __k)
    }
}

impl map_Zone_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_Zone_ptr_usize_0(this: *mut Self, __p: *mut pair<*mut Zone, usize>) -> pair_c26d {
        pair_c26d::__Cr_new_T_185_7f1c3(__tree_7884::__emplace_unique_pair_Zone_ptr_usize(
            &raw mut (*this).__tree_,
            __p,
        ))
    }
}

impl map_b801 {
    #[inline]
    pub unsafe fn insert_pair_1e97_ref(
        this: *mut Self,
        __v: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair_ffea {
        pair_ffea::__Cr_new_T_185_7f1c3(__tree_22e9::__emplace_unique_9976(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn insert_c046(
        this: *mut Self,
        __first: __map_const_iterator<__tree_const_iterator_ad51>,
        __last: __map_const_iterator<__tree_const_iterator_ad51>,
    ) {
        __tree_22e9::__insert_range_unique_cc9b(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn erase_InstructionOperand_ref(this: *mut Self, __k: *const InstructionOperand) -> usize {
        __tree_22e9::__Cr___erase_unique_InstructionOperand_InstructionOperand_ref_2222_a210d(
            &raw mut (*this).__tree_,
            __k,
        )
    }

    #[inline]
    pub unsafe fn find_InstructionOperand_ref_const(
        this: *const Self,
        __k: *const InstructionOperand,
    ) -> __map_const_iterator<__tree_const_iterator_ad51> {
        __map_const_iterator::<__tree_const_iterator_ad51>::__Cr_new_T_dfe2f(
            __tree_22e9::__Cr_find_InstructionOperand_InstructionOperand_ref_const_1267_db463(
                &raw const (*this).__tree_,
                __k,
            ),
        )
    }

    pub unsafe fn op_index_InstructionOperand_ref(
        this: *mut Self,
        __k: *const InstructionOperand,
    ) -> *mut *mut Assessment {
        &raw mut (*__tree_iterator_02cb::__Cr_op_arrow_const_e5f95(
            &__tree_22e9::__emplace_unique_1746(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const InstructionOperand>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b(
        this: *mut Self,
        __v: *const pair<OpIndex, OpIndex>,
    ) -> pair_a41a {
        pair_a41a::__Cr_new_T_185_7f1c3(__tree_7e15::__emplace_unique_pair_const_OpIndex_OpIndex_ref(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_OpIndex_OpIndex_ref_44393(
        this: *mut Self,
        __v: *mut pair<OpIndex, OpIndex>,
    ) -> pair_a41a {
        pair_a41a::__Cr_new_T_185_7f1c3(__tree_7e15::__emplace_unique_pair_const_OpIndex_OpIndex(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    pub unsafe fn __Cr_op_index_OpIndex_ref_74a7c(this: *mut Self, __k: *const OpIndex) -> *mut OpIndex {
        &raw mut (*__tree_iterator_3734::__Cr_op_arrow_const_c6c03(
            &__tree_7e15::__emplace_unique_c4b2(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_7ec7 {
    #[inline]
    pub unsafe fn insert_pair_const_i32_BasicBlock_ptr_ref(
        this: *mut Self,
        __v: *mut pair<i32, *mut BasicBlock>,
    ) -> pair_2a61 {
        pair_2a61::__Cr_new_T_185_7f1c3(__tree_bd99::__emplace_unique_pair_const_i32_BasicBlock_ptr(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_i32_2fe8 {
    #[inline]
    pub unsafe fn insert_pair_const_i32_ContextScopeInfo_ref(
        this: *mut Self,
        __v: *mut pair<i32, ContextScopeInfo>,
    ) -> pair_cc80 {
        pair_cc80::__Cr_new_T_185_7f1c3(__tree_25a5::__emplace_unique_pair_const_i32_ContextScopeInfo(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_usize_RangeStack {
    #[inline]
    pub unsafe fn insert_pair_const_usize_RangeStack_ref(
        this: *mut Self,
        __v: *mut pair<usize, AddressToTraceMap_RangeStack>,
    ) -> pair_c35d {
        pair_c35d::__Cr_new_T_185_7f1c3(__tree_0e2a::__emplace_unique_pair_const_usize_RangeStack(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn erase___map_const_iterator_4407(
        this: *mut Self,
        __f: __map_const_iterator<__tree_const_iterator_1824>,
        __l: __map_const_iterator<__tree_const_iterator_1824>,
    ) -> __map_iterator<__tree_iterator_401f> {
        __map_iterator::<__tree_iterator_401f>::new_T(__tree_0e2a::__Cr_erase_T_T_025b5(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }
}

impl map_usize_WasmCodePointer {
    #[inline]
    pub unsafe fn insert_pair_const_usize_WasmCodePointer_ref(
        this: *mut Self,
        __v: *mut pair<usize, WasmCodePointer>,
    ) -> pair_7ec6 {
        pair_7ec6::__Cr_new_T_185_7f1c3(__tree_a883::__emplace_unique_pair_const_usize_WasmCodePointer(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl map_MapRef_3bac {
    #[inline]
    pub unsafe fn insert_pair_const_MapRef_ZoneVector_MapRef_ref(
        this: *mut Self,
        __v: *mut pair_const_MapRef_ZoneVector_MapRef,
    ) -> pair_f571 {
        pair_f571::__Cr_new_T_185_7f1c3(__tree_60ba::__emplace_unique_f79f(&raw mut (*this).__tree_, __v))
    }
}

impl map_Node_ptr_653b {
    #[inline]
    pub unsafe fn insert_pair_const_Node_ptr_e8ba_ref(
        this: *mut Self,
        __v: *mut pair_const_Node_ptr_e8ba,
    ) -> pair_1ffd {
        pair_1ffd::__Cr_new_T_185_7f1c3(__tree_60fd::__emplace_unique_4ba7(&raw mut (*this).__tree_, __v))
    }
}

impl map_2ef9 {
    #[inline]
    pub unsafe fn insert_pair_const_TopLevelLiveRange_ptr_Vote_ref(
        this: *mut Self,
        __v: *mut pair<*mut TopLevelLiveRange, LinearScanAllocator_ComputeStateFromManyPredecessors_Vote>,
    ) -> pair_8305 {
        pair_8305::__Cr_new_T_185_7f1c3(__tree_dd07::__emplace_unique_4c3b(&raw mut (*this).__tree_, __v))
    }

    #[inline]
    pub unsafe fn try_emplace_i32_TopLevelLiveRange_ptr_ref(
        this: *mut Self,
        __k: *const *mut TopLevelLiveRange,
        __args: *mut i32,
    ) -> pair_8305 {
        pair_8305::__Cr_new_T_185_7f1c3(__tree_dd07::__emplace_unique_97df(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut TopLevelLiveRange>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__args),
        ))
    }
}

impl map_OpIndex_usize_9cb4 {
    #[inline]
    pub unsafe fn insert_pair_const_OpIndex_usize_ref(
        this: *mut Self,
        __v: *mut pair<OpIndex, usize>,
    ) -> __Cr_pair_0767_10767 {
        __Cr_pair_0767_10767::__Cr_new_T_185_7f1c3(__tree_141c::__emplace_unique_pair_const_OpIndex_usize(
            &raw mut (*this).__tree_,
            __v,
        ))
    }

    #[inline]
    pub unsafe fn erase_OpIndex_ref(this: *mut Self, __k: *const OpIndex) -> usize {
        __tree_141c::__Cr___erase_unique_OpIndex_OpIndex_ref_2222_c138c(&raw mut (*this).__tree_, __k)
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        __tree_141c::__Cr___count_unique_OpIndex_OpIndex_ref_const_2244_b85c3(&raw const (*this).__tree_, __k)
    }

    pub unsafe fn op_index_OpIndex_ref(this: *mut Self, __k: *const OpIndex) -> *mut usize {
        &raw mut (*__tree_iterator_6757::__Cr_op_arrow_const_e5f95(
            &__tree_141c::__emplace_unique_82d9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const OpIndex>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Vector_const_u32_40d0 {
    #[inline]
    pub unsafe fn insert_f076(
        this: *mut Self,
        __first: __map_iterator<__tree_iterator_8fad>,
        __last: __map_iterator<__tree_iterator_8fad>,
    ) {
        __tree_48ae::__insert_range_unique_ff2c(&raw mut (*this).__tree_, __first, __last);
    }

    #[inline]
    pub unsafe fn find_Vector_const_u32_ref(
        this: *mut Self,
        __k: *const base_Vector_d161b<u32>,
    ) -> __map_iterator<__tree_iterator_8fad> {
        __map_iterator::<__tree_iterator_8fad>::new_T(__tree_48ae::find_Vector_const_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_RpoNumber_a069 {
    #[inline]
    pub unsafe fn try_emplace(this: *mut Self, __k: *const RpoNumber) -> pair_82aa {
        pair_82aa::__Cr_new_T_185_7f1c3(__tree_dd27::__emplace_unique_piecewise_construct_t_ref_tuple_RpoNumber_ref_r(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const RpoNumber>(__k),
            &mut forward_as_tuple(),
        ))
    }
}

impl map_pair_i32_String16_f64 {
    #[inline]
    pub unsafe fn try_emplace_f64(this: *mut Self, __k: *mut pair<i32, String16>, __args: *mut f64) -> pair_8d4e {
        pair_8d4e::__Cr_new_T_185_7f1c3(__tree_51c6::__emplace_unique_172d(
            &raw mut (*this).__tree_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut pair<i32, String16>>(__k),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut f64>(__args),
        ))
    }
}

impl map_ValueNode_ptr_2be6 {
    #[inline]
    pub unsafe fn insert_or_assign_Range_ref(
        this: *mut Self,
        __k: *const *mut ValueNode,
        __v: *mut Range,
    ) -> pair_da25 {
        let mut result = __tree_e27c::__Cr___emplace_unique_T_T_1076_afe97(&raw mut (*this).__tree_, __k, __v);
        let parts = &raw mut result;
        let iter = __Cr_get_T_598_fcd71::<__tree_iterator_d404, bool>(parts);
        let inserted = __Cr_get_T_598_ee0ff::<__tree_iterator_d404, bool>(parts);
        if !*inserted {
            (*__tree_iterator_d404::__Cr_op_arrow_const_e5f95(iter)).second = *__v;
        }
        pair_da25::__Cr_new_T_185_7f1c3(result)
    }
}

impl map_Label_ptr_vector_i32 {
    #[inline]
    pub unsafe fn erase___map_iterator_9930(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_db61>,
    ) -> __map_iterator<__tree_iterator_db61> {
        __map_iterator::<__tree_iterator_db61>::new_T(__tree_72db::erase___tree_const_iterator_39c5(
            &raw mut (*this).__tree_,
            __tree_const_iterator_39c5::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    pub unsafe fn op_index_Label_ptr_ref(this: *mut Self, __k: *const *mut Label) -> *mut vector_i32 {
        &raw mut (*__tree_iterator_db61::__Cr_op_arrow_const_e5f95(
            &__tree_72db::__emplace_unique_77b6(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Label>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_Segment {
    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_3a83e(this: *mut Self, __k: *const i32) -> usize {
        __tree_44c8::__Cr___erase_unique_i32_i32_ref_2222_6f8fc(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_i32_ref_a3c7a(this: *mut Self, __k: *const i32) -> *mut Stack_Segment {
        &raw mut (*__tree_iterator_50e4::__Cr_op_arrow_const_e5f95(
            &__tree_44c8::__emplace_unique_f8c4(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_V8InspectorSessionImpl_ptr {
    #[inline]
    pub unsafe fn __Cr_erase_i32_ref_f8e94(this: *mut Self, __k: *const i32) -> usize {
        __tree_8a3e::__Cr___erase_unique_i32_i32_ref_2222_87d32(&raw mut (*this).__tree_, __k)
    }
}

impl map_pair_usize_usize_u32 {
    #[inline]
    pub unsafe fn erase_pair_usize_usize_ref(this: *mut Self, __k: *const pair<usize, usize>) -> usize {
        __tree_c9f0::__erase_unique_pair_usize_usize(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_pair_usize_usize_ref_98668(
        this: *mut Self,
        __k: *const pair<usize, usize>,
    ) -> *mut u32 {
        &raw mut (*__tree_iterator_a2d6::__Cr_op_arrow_const_e5f95(
            &__tree_c9f0::__emplace_unique_6016(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const pair<usize, usize>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_pair_usize_usize_ref_39a35(this: *mut Self, __k: *mut pair<usize, usize>) -> *mut u32 {
        &raw mut (*__tree_iterator_a2d6::__Cr_op_arrow_const_e5f95(
            &__tree_c9f0::__emplace_unique_6b7a(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut pair<usize, usize>>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_7b37 {
    #[inline]
    pub unsafe fn __Cr_erase_u32_ref_d4a4b(this: *mut Self, __k: *const u32) -> usize {
        __tree_f63c::__Cr___erase_unique_u32_u32_ref_2222_4b473(&raw mut (*this).__tree_, __k)
    }

    pub unsafe fn __Cr_op_index_u32_ref_b0cd2(this: *mut Self, __k: *mut u32) -> *mut *mut NodeObservation {
        &raw mut (*__tree_iterator_f943::__Cr_op_arrow_const_e5f95(
            &__tree_f63c::__emplace_unique_9fd9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_83d6 {
    #[inline]
    pub unsafe fn __Cr_erase_usize_ref_655b6(this: *mut Self, __k: *const usize) -> usize {
        __tree_9fc5::__Cr___erase_unique_usize_usize_ref_2222_3296d(&raw mut (*this).__tree_, __k)
    }
}

impl map_pair_i32_String16_i32 {
    #[inline]
    pub unsafe fn __Cr_clear_1b845(this: *mut Self) { __tree_7a55::__Cr_clear_f9f1f(&raw mut (*this).__tree_); }

    pub unsafe fn op_index_pair_i32_String16_ref(this: *mut Self, __k: *mut pair<i32, String16>) -> *mut i32 {
        &raw mut (*__tree_iterator_9e58::__Cr_op_arrow_const_e5f95(
            &__tree_7a55::__emplace_unique_e7e0(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut pair<i32, String16>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_f64_u32_less_f64_d453 {
    #[inline]
    pub unsafe fn find_f64_ref(this: *mut Self, __k: *const f64) -> __map_iterator<__tree_iterator_3062> {
        __map_iterator::<__tree_iterator_3062>::new_T(__tree_8929::find_f64(&raw mut (*this).__tree_, __k))
    }

    pub unsafe fn op_index(this: *mut Self, __k: *const f64) -> *mut u32 {
        &raw mut (*__tree_iterator_3062::__Cr_op_arrow_const_e5f95(
            &__tree_8929::__emplace_unique_358e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const f64>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_WireBytesRef {
    #[inline]
    pub unsafe fn __Cr_find_u32_ref_484df(this: *mut Self, __k: *const u32) -> __map_iterator<__tree_iterator_0811> {
        __map_iterator::<__tree_iterator_0811>::new_T(__tree_ffef::find_u32(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_3f10 {
    #[inline]
    pub unsafe fn __Cr_find_i32_ref_const_f506b(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<__tree_const_iterator_f790> {
        __map_const_iterator::<__tree_const_iterator_f790>::__Cr_new_T_dfe2f(
            __tree_e626::__Cr_find_i32_i32_ref_const_1267_55bd4(&raw const (*this).__tree_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_i32_ref_9a5ea(this: *mut Self, __k: *mut i32) -> *mut *mut InductionVariable {
        &raw mut (*__tree_iterator_d127::__Cr_op_arrow_const_e5f95(
            &__tree_e626::__emplace_unique_7764(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn find_pair_usize_usize_ref(
        this: *const Self,
        __k: *const pair<usize, usize>,
    ) -> __map_const_iterator<__tree_const_iterator_b3e7> {
        __map_const_iterator::<__tree_const_iterator_b3e7>::__Cr_new_T_dfe2f(__tree_4a9c::find_pair_usize_usize_const(
            &raw const (*this).__tree_,
            __k,
        ))
    }
}

impl map_i32_i32 {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const i32) -> __map_iterator<__tree_iterator_730f> {
        __map_iterator::<__tree_iterator_730f>::new_T(__tree_b4ae::__upper_bound_unique_i32(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    pub unsafe fn __Cr_op_index_i32_ref_9c362(this: *mut Self, __k: *mut i32) -> *mut i32 {
        &raw mut (*__tree_iterator_730f::__Cr_op_arrow_const_c6c03(
            &__tree_b4ae::__emplace_unique_9a3a(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_u32 {
    #[inline]
    pub unsafe fn upper_bound_u32_ref_const(
        this: *const Self,
        __k: *const u32,
    ) -> __map_const_iterator<__tree_const_iterator_6421> {
        __map_const_iterator::<__tree_const_iterator_6421>::__Cr_new_T_dfe2f(
            __tree_32b9::__upper_bound_unique_u32_const(&raw const (*this).__tree_, __k),
        )
    }

    pub unsafe fn __Cr_op_index_u32_ref_69cb0(this: *mut Self, __k: *const u32) -> *mut u32 {
        &raw mut (*__tree_iterator_ce59::__Cr_op_arrow_const_c6c03(
            &__tree_32b9::__emplace_unique_5dc0(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_JumpInfo {
    pub unsafe fn __Cr_op_index_i32_ref_6eb12(this: *mut Self, __k: *const i32) -> *mut JumpOptimizationInfo_JumpInfo {
        &raw mut (*__tree_iterator_f3ff::__Cr_op_arrow_const_c6c03(
            &__tree_108d::__emplace_unique_7a85(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_pair_usize_usize {
    pub unsafe fn __Cr_op_index_string_ref_bba52(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut pair<usize, usize> {
        &raw mut (*__tree_iterator_fd13::__Cr_op_arrow_const_e5f95(
            &__tree_d895::__emplace_unique_5db1(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_string_usize {
    pub unsafe fn __Cr_op_index_string_ref_8ef5c(this: *mut Self, __k: *const basic_string<i8>) -> *mut usize {
        &raw mut (*__tree_iterator_846b::__Cr_op_arrow_const_e5f95(
            &__tree_6eee::__emplace_unique_fe02(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_u32_string {
    pub unsafe fn __Cr_op_index_u32_ref_5dbd2(this: *mut Self, __k: *const u32) -> *mut basic_string<i8> {
        &raw mut (*__tree_iterator_2329::__Cr_op_arrow_const_e5f95(
            &__tree_cf6a::__emplace_unique_8064(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const u32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_usize_u32 {
    pub unsafe fn __Cr_op_index_usize_ref_1294f(this: *mut Self, __k: *const usize) -> *mut u32 {
        &raw mut (*__tree_iterator_e9f8::__Cr_op_arrow_const_e5f95(
            &__tree_0adf::__emplace_unique_9f58(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl WasmCompileControlsMap {
    pub unsafe fn __Cr_op_index_Isolate_ptr_ref_97dfa(
        this: *mut Self,
        __k: *const *mut Isolate,
    ) -> *mut WasmCompileControls {
        &raw mut (*__tree_iterator_ba7b::__Cr_op_arrow_const_e5f95(
            &__tree_a276::__emplace_unique_76fe(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut Isolate>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn at_Isolate_ptr_ref(this: *mut Self, __k: *const *mut Isolate) -> *mut WasmCompileControls {
        let mut parts = __tree_a276::__Cr___find_equal_T_1944_fda33(&raw mut (*this).__tree_, __k);
        let child = __Cr_get_T_610_df36d::<__tree_end_node___tree_node_base_void_ptr_ptr, *mut __tree_node_base_void_ptr>(
            &raw mut parts,
        );
        if (*child).is_null() {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"map::at:  key not found".as_ptr());
        }
        &raw mut (*__tree_node_adf4::__get_value(__Cr___static_fancy_pointer_cast_T_245_164bf::<
            __tree_node_base_void_ptr,
            __tree_node_adf4,
        >(*child)))
        .second
    }
}

impl map_BasicBlock_ptr_1fcb {
    pub unsafe fn op_index_BasicBlock_ptr_ref(this: *mut Self, __k: *const *mut BasicBlock) -> *mut *mut Node {
        &raw mut (*__tree_iterator_9571::__Cr_op_arrow_const_e5f95(
            &__tree_a94c::__emplace_unique_73f9(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut BasicBlock>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Impl_ptr_e5d5 {
    pub unsafe fn __Cr_op_index_Impl_ptr_ref_2b4f0(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariable_Impl,
    ) -> *mut __Cr_vector_Node_ptr_6063a {
        &raw mut (*__tree_iterator_6f39::__Cr_op_arrow_const_e5f95(
            &__tree_5517::__emplace_unique_a45e(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut CodeAssemblerVariable_Impl>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_Impl_ptr_Node_ptr_ImplComparator {
    pub unsafe fn __Cr_op_index_Impl_ptr_ref_31749(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariable_Impl,
    ) -> *mut *mut Node {
        &raw mut (*__tree_iterator_bb2d::__Cr_op_arrow_const_e5f95(
            &__tree_4858::__emplace_unique_39ec(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const *mut CodeAssemblerVariable_Impl>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_RpoNumber_b94b {
    pub unsafe fn __Cr_op_index_RpoNumber_ref_d9301(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> *mut *mut BlockAssessments {
        &raw mut (*__tree_iterator_0e90::__Cr_op_arrow_const_e5f95(
            &__tree_e066::__emplace_unique_piecewise_construct_t_ref_tuple_RpoNumber_ref_r(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_3845f::<*const RpoNumber>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }

    pub unsafe fn __Cr_op_index_RpoNumber_ref_69cb5(
        this: *mut Self,
        __k: *mut RpoNumber,
    ) -> *mut *mut BlockAssessments {
        &raw mut (*__tree_iterator_0e90::__Cr_op_arrow_const_e5f95(
            &__tree_e066::__emplace_unique_7308(
                &raw mut (*this).__tree_,
                piecewise_construct_.p(),
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut RpoNumber>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl map_i32_Handle_Script {
    pub unsafe fn __Cr_op_index_i32_ref_373f4(this: *mut Self, __k: *mut i32) -> *mut Handle<Script> {
        &raw mut (*__tree_iterator_d90d::__Cr_op_arrow_const_e5f95(
            &__tree_42da::__emplace_unique_8661(
                &raw mut (*this).__tree_,
                piecewise_construct,
                &mut __Cr_forward_as_tuple_T_1154_70407::<*mut i32>(__k),
                forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn op_eq_Node_ptr_630d(__x: *const map_Node_ptr_30b0, __y: *const map_Node_ptr_30b0) -> bool {
    map_Node_ptr_30b0::size(__x) == map_Node_ptr_30b0::size(__y)
        && equal_89ea(
            map_Node_ptr_30b0::begin_const(__x),
            map_Node_ptr_30b0::end_const(__x),
            map_Node_ptr_30b0::begin_const(__y),
        )
}

#[inline]
pub unsafe fn op_eq_Node_ptr_f5e4(__x: *const map_Node_ptr_06b6, __y: *const map_Node_ptr_06b6) -> bool {
    map_Node_ptr_06b6::size(__x) == map_Node_ptr_06b6::size(__y)
        && equal_647f(
            map_Node_ptr_06b6::begin_const(__x),
            map_Node_ptr_06b6::end_const(__x),
            map_Node_ptr_06b6::begin_const(__y),
        )
}

impl multimap_c7b2 {
    #[inline]
    pub unsafe fn ctor_AstRawStringComparer_ref(
        this: *mut Self,
        __comp: SourceTextModuleDescriptor_AstRawStringComparer,
        __a: ZoneAllocator_523c,
    ) {
        __tree_b5e7::ctor_T_T(&raw mut (*this).__tree_, __map_value_compare_c6e9::new_T(__comp), __a);
    }

    #[inline]
    pub unsafe fn __Cr_begin_3e4ee(this: *mut Self) -> __map_iterator<__tree_iterator_d174> {
        __map_iterator::<__tree_iterator_d174>::new_T(__tree_b5e7::begin::<__tree_node_a337>(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_8918a(this: *const Self) -> __map_const_iterator<__tree_const_iterator_ff28> {
        __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__tree_b5e7::begin_const(
            &raw const (*this).__tree_,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_end_55f0d(this: *mut Self) -> __map_iterator<__tree_iterator_d174> {
        __map_iterator::<__tree_iterator_d174>::new_T(__tree_b5e7::end::<__tree_node_a337>(&raw mut (*this).__tree_))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_fa16b(this: *const Self) -> __map_const_iterator<__tree_const_iterator_ff28> {
        __map_const_iterator::<__tree_const_iterator_ff28>::__Cr_new_T_dfe2f(__tree_b5e7::end_const(
            &raw const (*this).__tree_,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_size_const_9618a(this: *const Self) -> usize { __tree_b5e7::size(&raw const (*this).__tree_) }

    #[inline]
    pub unsafe fn emplace_7ab2(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptor_Entry,
    ) -> __map_iterator<__tree_iterator_d174> {
        __map_iterator::<__tree_iterator_d174>::new_T(__tree_b5e7::__emplace_multi_7c04(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_4512(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_d174>,
    ) -> __map_iterator<__tree_iterator_d174> {
        __map_iterator::<__tree_iterator_d174>::new_T(__tree_b5e7::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_ff28::__Cr_new_T_f762f(__p.__i_),
        ))
    }
}

impl multimap_f64_unique_ptr_Task {
    #[inline]
    pub unsafe fn __Cr_dtor_aa572(this: *mut Self) { __tree_4209::__Cr_dtor_b0a93(&raw mut (*this).__tree_); }

    #[inline]
    pub unsafe fn emplace_f64_ref_unique_ptr_Task(
        this: *mut Self,
        __args: *mut f64,
        __args_2: *mut __Cr_unique_ptr_Task_abff1,
    ) -> __map_iterator<__tree_iterator_0941> {
        __map_iterator::<__tree_iterator_0941>::new_T(__tree_4209::__emplace_multi_f64_ref_unique_ptr_Task(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }

    #[inline]
    pub unsafe fn erase___map_iterator_6fe5(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_0941>,
    ) -> __map_iterator<__tree_iterator_0941> {
        __map_iterator::<__tree_iterator_0941>::new_T(__tree_4209::erase___tree_const_iterator_1f29(
            &raw mut (*this).__tree_,
            __tree_const_iterator_1f29::__Cr_new_T_f762f(__p.__i_),
        ))
    }
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn __Cr_begin_const_e47ca(this: *const Self) -> __map_const_iterator<__tree_const_iterator_e979> {
        __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_dfe2f(
            __tree_203a::begin_const::<__tree_node_b2bc>(&raw const (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn __Cr_end_const_03d4f(this: *const Self) -> __map_const_iterator<__tree_const_iterator_e979> {
        __map_const_iterator::<__tree_const_iterator_e979>::__Cr_new_T_dfe2f(
            __tree_203a::end_const::<__tree_node_b2bc>(&raw const (*this).__tree_),
        )
    }

    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __map_iterator<__tree_iterator_8a06>,
    ) -> __map_iterator<__tree_iterator_8a06> {
        __map_iterator::<__tree_iterator_8a06>::new_T(__tree_203a::__Cr_erase_T_fe707::<__tree_node_b2bc>(
            &raw mut (*this).__tree_,
            __tree_const_iterator_e979::__Cr_new_T_f762f(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn erase___map_const_iterator_e3c1(
        this: *mut Self,
        __f: __map_const_iterator<__tree_const_iterator_e979>,
        __l: __map_const_iterator<__tree_const_iterator_e979>,
    ) -> __map_iterator<__tree_iterator_8a06> {
        __map_iterator::<__tree_iterator_8a06>::new_T(__tree_203a::__Cr_erase_T_T_025b5(
            &raw mut (*this).__tree_,
            __f.__i_,
            __l.__i_,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator<__tree_iterator_8a06> {
        __map_iterator::<__tree_iterator_8a06>::new_T(__tree_203a::__upper_bound_multi_usize(
            &raw mut (*this).__tree_,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn equal_range(this: *mut Self, __k: *const usize) -> pair_897a {
        pair_897a::new_ad91(__tree_203a::__equal_range_multi_usize(&raw mut (*this).__tree_, __k))
    }
}

impl multimap_usize_i32 {
    #[inline]
    pub unsafe fn insert_pair_usize_i32_0(
        this: *mut Self,
        __p: pair<usize, i32>,
    ) -> __map_iterator<__tree_iterator_e025> {
        __map_iterator::<__tree_iterator_e025>::new_T(__tree_9db1::__emplace_multi_pair_usize_i32(
            &raw mut (*this).__tree_,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator<__tree_iterator_e025> {
        __map_iterator::<__tree_iterator_e025>::new_T(__tree_9db1::__Cr_find_usize_ref_1259_091df(
            &raw mut (*this).__tree_,
            __k,
        ))
    }
}
