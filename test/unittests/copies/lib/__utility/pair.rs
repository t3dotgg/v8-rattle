//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphTest_ExportSnapshot, OpKind,
    SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenSettleKind, WrapperKind,
};
use crate::imports::{Json_ctor_Value_ref_6eaf1, Json_ctor_Value_ref_e9d08, Json_dtor_2e845};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{Local_Promise, Local_String_};
use crate::include::v8_persistent_handle::{Global_Module, Persistent_Value};
use crate::include::v8_script::ScriptCompiler_FlexibleExternalSourceStream_Chunk;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_WasmStreaming;
use crate::lib::__utility::integer_sequence::{
    __integer_sequence_usize, __integer_sequence_usize_0, __integer_sequence_usize_0_1,
};
use crate::lib::__utility::pair::{
    __get_pair_0, __get_pair_1, pair_const_string_usize, pair_i32_i32, pair_string_ptr_bool, pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::{__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1, swap_usize};
use crate::lib::__vector::vector::vector_string;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::{string, swap_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple, tuple_usize_ref,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::{ByteSize, SharedFlag};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::VariableAllocationInfo;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand, LocationOperand,
};
use crate::src::compiler::backend::simd_shuffle::SimdShuffle_CanonicalShuffle;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{V_BigInt, V_Number, V_Smi, V_String_, V_Undefined};
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_i32_ptr, __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_BoundedPageAllocator, unique_ptr_MaglevCompilationInfo,
    unique_ptr_vector_i32,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_ff28;
use crate::src::copies::lib::__utility::pair::{
    pair_2ed6, pair_968c, pair_MachineType_Node_ptr, pair_VariableAllocationInfo_i32, pair_b5d2,
    pair_const_i32_Constant, pair_const_i32_String16, pair_const_i32_i32, pair_const_i8_ptr_i32, pair_const_string_i32,
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u8_ptr_const_u8_ptr,
    pair_const_usize_i32, pair_ea30, pair_i32_u32, pair_i8_ptr_i8_ptr, pair_string_view_string_view, pair_u16_ptr_bool,
    pair_u32_u8, pair_u8_ptr_bool, pair_usize_i32,
};
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::{array_i8_16, array_u8_16, array_u8_32, array_u8_8, array_usize_4};
use crate::src::copies::lib::map::{__map_const_iterator_e014, __map_iterator_8192};
use crate::src::copies::lib::span::span_const_u8;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e, __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033,
    __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035, __Cr_tuple_i32_ref_2c637, __Cr_tuple_i32_ref_42602,
    __Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_08377, __Cr_tuple_u32_ref_e6c8d, __Cr_tuple_usize_ref_70780,
    get_0_string_view_ref, tuple_bool, tuple_i32, tuple_string_view_ref, tuple_u32,
};
use crate::src::copies::lib::unordered_map::__hash_map_iterator_2f15;
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::handles::handles::{
    DirectHandle_String_, Handle_Boolean, Handle_False, Handle_FixedArray, Handle_HeapNumber,
    Handle_InternalizedString, Handle_JSAny, Handle_JSArray, Handle_Null, Handle_Number, Handle_Object, Handle_Smi,
    Handle_String_, Handle_Symbol, Handle_True, Handle_Undefined,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_String_, MaybeHandle_String_};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::script::Script_Type;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::torque::copies::lib::__hash_table::{__hash_iterator_0631, __hash_iterator_8302};
use crate::src::torque::copies::lib::__tree::__tree_iterator_1821;
use crate::src::torque::copies::lib::__utility::pair::{
    pair_2a40, pair_35fc, pair_8f2c, pair_const_string_JsonValue, pair_const_string_bool, pair_d049,
};
use crate::src::torque::copies::lib::unordered_map::{__hash_map_iterator_8d45, __hash_map_iterator_d263};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::LineAndColumn;
use crate::src::utils::allocation::VirtualMemory;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Iterator_;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::value_type::{CanonicalTypeIndex, GenericKind, IndependentValueType, Nullability, ValueType};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::{AddressType, CompilationPriority, WasmModuleSignatureStorage};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__utility::pair::{
    pair_00ad, pair_a803, pair_const_i32_u32, pair_pair_i32_i32_ptr_bool,
};
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::api::api_test_utils::LocalContext;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::base::smallmap_unittest::{MoveOnlyType_i32, MoveOnlyType_usize};
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::InstructionSequenceTest_VReg;
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__bit_reference::__bit_iterator_vector_bool_1;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_const_iterator_1e82, __hash_const_iterator_348c, __hash_const_iterator_5ee0, __hash_const_iterator_6a76,
    __hash_const_iterator_74fe, __hash_const_iterator_a657, __hash_iterator_17f6, __hash_iterator_18ce,
    __hash_iterator_25b4, __hash_iterator_2bb7, __hash_iterator_41bc, __hash_iterator_4dd6, __hash_iterator_677f,
    __hash_iterator_83a0, __hash_iterator_9625, __hash_iterator_c526, __hash_iterator_fa54,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::reverse_iterator_pair_usize_i32_ptr;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_usize_i32_ptr;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_Entry, unique_ptr_GcHistogram, unique_ptr_MoveOnlyAny, unique_ptr_TestObject,
};
use crate::test_::unittests::copies::lib::__tree::{
    __tree_const_iterator_62c7, __tree_const_iterator_9ef8, __tree_const_iterator_BasePage_ptr_d6b5,
    __tree_const_iterator_Node_ptr_e559, __tree_const_iterator_NormalPage_ptr_5424,
    __tree_const_iterator_RuneRange_47c9, __tree_const_iterator_Tagged_Smi_9902, __tree_const_iterator_e4f5,
    __tree_const_iterator_f32_d918, __tree_const_iterator_f64_282d, __tree_const_iterator_i16_f842,
    __tree_const_iterator_i64_5b45, __tree_const_iterator_i8_db20, __tree_const_iterator_isize_503c,
    __tree_const_iterator_u16_46ca, __tree_const_iterator_u64_2eff, __tree_const_iterator_u8_7503,
    __tree_iterator_00d9, __tree_iterator_03f3, __tree_iterator_1ae8, __tree_iterator_33c5, __tree_iterator_35ef,
    __tree_iterator_42c5, __tree_iterator_5040, __tree_iterator_5292, __tree_iterator_5447, __tree_iterator_5d76,
    __tree_iterator_669c, __tree_iterator_7924, __tree_iterator_94fa, __tree_iterator_9bf2,
    __tree_iterator_BasePage_ptr_5387, __tree_iterator_Node_ptr_4aab, __tree_iterator_NormalPage_ptr_4177,
    __tree_iterator_RuneRange_33a8, __tree_iterator_Tagged_Smi_4960, __tree_iterator_a5d0, __tree_iterator_a877,
    __tree_iterator_ae44, __tree_iterator_b035, __tree_iterator_b2cb, __tree_iterator_c95c, __tree_iterator_dbbf,
    __tree_iterator_e4d2, __tree_iterator_f32_0d29, __tree_iterator_f4c3, __tree_iterator_f64_cf1f,
    __tree_iterator_fc4b, __tree_iterator_i16_fd76, __tree_iterator_i64_2685, __tree_iterator_i8_f7c6,
    __tree_iterator_isize_eb40, __tree_iterator_u16_63a2, __tree_iterator_u64_778a, __tree_iterator_u8_07f8,
};
use crate::test_::unittests::copies::lib::__utility::swap::swap_Regexp_ptr;
use crate::test_::unittests::copies::lib::__vector::vector::{
    vector_ASTNode_ptr, vector_AllocatedOperand, vector_ConstantOperand, vector_Edge, vector_i8,
};
use crate::test_::unittests::copies::lib::array::{
    array_f32_16, array_f32_8, array_f64_8, array_i16_16, array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::map::{
    __map_iterator_0d1f, __map_iterator_1f0f, __map_iterator_2351, __map_iterator_63d6, __map_iterator_64c2,
    __map_iterator_66a8, __map_iterator_72d2, __map_iterator_7356, __map_iterator_80fc, __map_iterator_af62,
    __map_iterator_b80f, __map_iterator_c48a, __map_iterator_f3a7, __map_iterator_fbad,
};
use crate::test_::unittests::copies::lib::tuple::{
    get_0_Key_ref, get_0_MachineRepresentation_ref, get_0_Pool_ptr_ref, get_0_ShuffleKey_ref, get_0_Type_ref,
    get_0_UseCounterFeature_ref, get_0_fn_ref_fn_ref, get_0_i32_ref, get_1_fn_ref_fn_ref, tuple_07ea, tuple_1705,
    tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_7caf, tuple_8356, tuple_8365, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny,
    tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType,
    tuple_ElementOfImplCorpusType_u8, tuple_Key_ref, tuple_MachineRepresentation_ref, tuple_Pool_ptr_ref,
    tuple_ShuffleKey_ref, tuple_Type_ref, tuple_UseCounterFeature_ref, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_c20e, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1,
    tuple_fn_ref_fn_ref, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8,
    tuple_list_CopyableAny, tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string,
    tuple_string_CopyableAny, tuple_string_string, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::unordered_map::{
    __hash_map_iterator_6473, __hash_map_iterator_bca2, __hash_map_iterator_cdbb,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::base::small_map::{SmallMap_3b85_iterator, SmallMap_a279_iterator};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::heap::local_heap::{
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
    internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
};
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_iterator, KnaMap_i32_i32_4, KnaMap_i32_i32_4_iterator, KnaMap_i32_i32_iterator,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_FastTypeIdType_fn, map_slot_type_Regexp_ptr_i32, map_slot_type_SnapshotScopeId_9cc0,
    map_slot_type_State_ptr_i32, map_slot_type_i32_i32, map_slot_type_i32_vector_ASTNode_ptr,
    map_slot_type_string_pair_fn_fn, map_slot_type_string_unique_ptr_MoveOnlyAny, map_slot_type_usize_i32,
};
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_2414_iterator, raw_hash_set_2a54_iterator, raw_hash_set_3b56_iterator, raw_hash_set_4579_iterator,
    raw_hash_set_5a1e_iterator, raw_hash_set_79d1_iterator, raw_hash_set_939e_iterator, raw_hash_set_9456_iterator,
    raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator, raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
    raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
    raw_hash_set_FlatHashSetPolicy_string_iterator, raw_hash_set_FlatHashSetPolicy_u16_iterator,
    raw_hash_set_FlatHashSetPolicy_u32_iterator, raw_hash_set_FlatHashSetPolicy_u8_iterator,
    raw_hash_set_dc7d_iterator, raw_hash_set_e872_iterator, raw_hash_set_ea0c_iterator,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_Node_ptr, PolymorphicMatcher_HasSubstrMatcher_string,
};
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::heap_unittest::{
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::interpreter::interpreter_unittest::LiteralForTest;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::regexp::Regexp;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Value_ptr_Value_ptr {
    pub first: *mut Value,
    pub second: *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_FastTypeIdType_fn {
    pub first: FastTypeIdType,
    pub second: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_78a7 {
    pub first: *mut map_slot_type_FastTypeIdType_fn,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_map_slot_type_i32_i32_ptr_bool {
    pub first: *mut map_slot_type_i32_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fec9 {
    pub first: *mut map_slot_type_i32_vector_ASTNode_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1434 {
    pub first: *mut map_slot_type_State_ptr_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f535 {
    pub first: *mut map_slot_type_Regexp_ptr_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7eef {
    pub first: *mut map_slot_type_string_pair_fn_fn,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6328 {
    pub first: *mut map_slot_type_string_unique_ptr_MoveOnlyAny,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_map_slot_type_usize_i32_ptr_bool {
    pub first: *mut map_slot_type_usize_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f942 {
    pub first: *mut map_slot_type_SnapshotScopeId_9cc0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_68a6c {
    pub first: raw_hash_set_2414_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_6d2a4 {
    pub first: raw_hash_set_FlatHashMapPolicy_i32_i32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_13ac6 {
    pub first: raw_hash_set_4579_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_e8c7d {
    pub first: raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_c46ac {
    pub first: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_073cb {
    pub first: raw_hash_set_e872_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_d3967 {
    pub first: raw_hash_set_79d1_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_47649 {
    pub first: raw_hash_set_FlatHashMapPolicy_usize_i32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_4a2cc {
    pub first: raw_hash_set_5a1e_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_ae5c7 {
    pub first: raw_hash_set_2a54_iterator,
    pub second: raw_hash_set_2a54_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_ea733 {
    pub first: raw_hash_set_2a54_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_22bc0 {
    pub first: raw_hash_set_9456_iterator,
    pub second: raw_hash_set_9456_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_8a149 {
    pub first: raw_hash_set_9456_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_4ef03 {
    pub first: raw_hash_set_939e_iterator,
    pub second: raw_hash_set_939e_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_37e7a {
    pub first: raw_hash_set_939e_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_820f3 {
    pub first: raw_hash_set_ea0c_iterator,
    pub second: raw_hash_set_ea0c_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_2fbb2 {
    pub first: raw_hash_set_ea0c_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_3db24 {
    pub first: raw_hash_set_3b56_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_1aaec {
    pub first: raw_hash_set_dc7d_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_9a77d {
    pub first: raw_hash_set_FlatHashSetPolicy_string_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_42e88 {
    pub first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    pub second: raw_hash_set_FlatHashSetPolicy_u8_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_6c0d3 {
    pub first: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_a4628 {
    pub first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    pub second: raw_hash_set_FlatHashSetPolicy_u32_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_065a6 {
    pub first: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_iterator_f18ce {
    pub first: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    pub second: raw_hash_set_FlatHashSetPolicy_u16_iterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_573c0 {
    pub first: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bool_V_BigInt {
    pub first: bool,
    pub second: V_BigInt,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bool_V_Smi {
    pub first: bool,
    pub second: V_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bool_V_String_ {
    pub first: bool,
    pub second: V_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bool_V_Undefined {
    pub first: bool,
    pub second: V_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bool_V_Number {
    pub first: bool,
    pub second: V_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i8_ptr_bool {
    pub first: *mut i8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4b5e {
    pub first: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    pub second: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Value_ptr_const_Value_ptr_44621 {
    pub first: *const Value,
    pub second: *const Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cefb {
    pub first: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    pub second: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fc5a {
    pub first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    pub second: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0a43 {
    pub first: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    pub second: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_75c5 {
    pub first: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    pub second: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f27b {
    pub first: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    pub second: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_aea0 {
    pub first: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    pub second: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4177 {
    pub first: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    pub second: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_FastTypeIdType_fn {
    pub first: FastTypeIdType,
    pub second: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Status_ptr_const_i8_ptr {
    pub first: *const Status,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_bool_ptr_const_bool_ptr {
    pub first: *const bool,
    pub second: *const bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Boolean {
    pub first: *const i8,
    pub second: Handle_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_HeapNumber {
    pub first: *const i8,
    pub second: Handle_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Null {
    pub first: *const i8,
    pub second: Handle_Null,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Object {
    pub first: *const i8,
    pub second: Handle_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Smi {
    pub first: *const i8,
    pub second: Handle_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_String_ {
    pub first: *const i8,
    pub second: Handle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_True {
    pub first: *const i8,
    pub second: Handle_True,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Undefined {
    pub first: *const i8,
    pub second: Handle_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_Handle_Number {
    pub first: *const i8,
    pub second: Handle_Number,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3431 {
    pub first: *const CustomSpaceIndex,
    pub second: *const CustomSpaceIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_559d {
    pub first: *const CopyableAny,
    pub second: *const CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9670 {
    pub first: *const DictionaryEntry_string,
    pub second: *const DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f4b8 {
    pub first: *const DictionaryEntry_vector_i32,
    pub second: *const DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a87c {
    pub first: *const DictionaryEntry_vector_u8,
    pub second: *const DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8785 {
    pub first: *const DictionaryEntry_vector_u16,
    pub second: *const DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_07fa {
    pub first: *const ElementOfImplCorpusType,
    pub second: *const ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Edge_ptr_const_Edge_ptr {
    pub first: *const RegexpDFA_Edge,
    pub second: *const RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_State_ptr_const_State_ptr {
    pub first: *const RegexpDFA_State,
    pub second: *const RegexpDFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3e7f {
    pub first: *const RegexpDFA_State_StateTransition,
    pub second: *const RegexpDFA_State_StateTransition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_02d1 {
    pub first: *const ASTNode,
    pub second: *const ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3273 {
    pub first: *const IRObject,
    pub second: *const IRObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_const_Instruction_ptr {
    pub first: i32,
    pub second: *const Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_string {
    pub first: i32,
    pub second: string,
}

impl pair_const_i32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_vector_ASTNode_ptr {
    pub first: i32,
    pub second: vector_ASTNode_ptr,
}

impl pair_const_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ASTNode_ptr::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_MoveOnlyType_i32 {
    pub first: i32,
    pub second: MoveOnlyType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_MutablePage_ptr {
    pub first: i32,
    pub second: *mut MutablePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_Block_ptr {
    pub first: i32,
    pub second: *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i16_ptr_const_i16_ptr {
    pub first: *const i16,
    pub second: *const i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_const_i8_ptr {
    pub first: *const i8,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0268 {
    pub first: *const array_f64_8,
    pub second: *const array_f64_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bc7d {
    pub first: *const array_f32_16,
    pub second: *const array_f32_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8fdb {
    pub first: *const array_f32_8,
    pub second: *const array_f32_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_03ab {
    pub first: *const array_i32_4,
    pub second: *const array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8887 {
    pub first: *const array_i16_16,
    pub second: *const array_i16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6a65 {
    pub first: *const array_i8_32,
    pub second: *const array_i8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6893 {
    pub first: *const array_u8_16,
    pub second: *const array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e707 {
    pub first: *const array_u8_32,
    pub second: *const array_u8_32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b459 {
    pub first: *const array_usize_12,
    pub second: *const array_usize_12,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7a4b {
    pub first: *const array_usize_4,
    pub second: *const array_usize_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0c0d {
    pub first: *const array_usize_8,
    pub second: *const array_usize_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_feda {
    pub first: *const array_u16_16,
    pub second: *const array_u16_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_99d3 {
    pub first: *const list_CopyableAny,
    pub second: *const list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9dd7 {
    pub first: *const list_ElementOfImplCorpusType,
    pub second: *const list_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c94a {
    pub first: *const list_i32,
    pub second: *const list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a50c {
    pub first: *const list_tuple_i8,
    pub second: *const list_tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5f12 {
    pub first: *const list_db77,
    pub second: *const list_db77,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7610 {
    pub first: *const list_tuple_ElementOfImplCorpusType_u8,
    pub second: *const list_tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fd2d {
    pub first: *const list_6dd3,
    pub second: *const list_6dd3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_99cc {
    pub first: *const list_tuple_string_CopyableAny,
    pub second: *const list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c2d3 {
    pub first: *const list_ff33,
    pub second: *const list_ff33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8961 {
    pub first: *const list_98dd,
    pub second: *const list_98dd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_40e6 {
    pub first: *const list_c7b7,
    pub second: *const list_c7b7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bac2 {
    pub first: *const list_c801,
    pub second: *const list_c801,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8b7c {
    pub first: *const list_tuple_u8_ElementOfImplCorpusType,
    pub second: *const list_tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7701 {
    pub first: *const list_24c3,
    pub second: *const list_24c3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5a80 {
    pub first: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
    pub second: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7e07 {
    pub first: *const pair_const_UseCounterFeature_i32,
    pub second: *const pair_const_UseCounterFeature_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6c9b {
    pub first: *const pair_f64_usize,
    pub second: *const pair_f64_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d9b1 {
    pub first: *const pair_string_usize,
    pub second: *const pair_string_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a4af {
    pub first: *const pair_string_ByteSize,
    pub second: *const pair_string_ByteSize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_11be {
    pub first: *const pair_vector_i32_vector_i32,
    pub second: *const pair_vector_i32_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9474 {
    pub first: *const pair_3bd7,
    pub second: *const pair_3bd7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Value {
    pub first: string,
    pub second: Value,
}

impl pair_const_string_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Json_dtor_2e845(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

impl rt::Destroy for pair_const_string_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_i32) { pair_const_string_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_pair_fn_fn {
    pub first: string,
    pub second: pair_fn_fn,
}

impl pair_const_string_pair_fn_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_f1fd {
    pub first: string,
    pub second: unique_ptr_MoveOnlyAny,
}

impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MoveOnlyAny::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_9b1d {
    pub first: string,
    pub second: unique_ptr_vector_i32,
}

impl pair_const_string_9b1d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_vector_i32::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_unique_ptr_Entry {
    pub first: string,
    pub second: unique_ptr_Entry,
}

impl pair_const_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_Entry::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_5cdf {
    pub first: string,
    pub second: unique_ptr_GcHistogram,
}

impl pair_const_string_5cdf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_GcHistogram::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_ExportSnapshot {
    pub first: string,
    pub second: ModuleGraphTest_ExportSnapshot,
}

impl pair_const_string_ExportSnapshot {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Global_Module {
    pub first: string,
    pub second: Global_Module,
}

impl pair_const_string_Global_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Module::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_CapturedOperation {
    pub first: string,
    pub second: TestInstance_CapturedOperation,
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestInstance_CapturedOperation::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_CachedKey {
    pub first: string,
    pub second: CachedKey,
}

impl pair_const_string_CachedKey {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_CanonicalTypeIndex {
    pub first: string,
    pub second: CanonicalTypeIndex,
}

impl pair_const_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f9ca {
    pub first: *const tuple_bool,
    pub second: *const tuple_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a1e7 {
    pub first: *const tuple_i8,
    pub second: *const tuple_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8310 {
    pub first: *const tuple_const_i8_ptr_i32,
    pub second: *const tuple_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9fd5 {
    pub first: *const tuple_f64,
    pub second: *const tuple_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f99f {
    pub first: *const tuple_CopyableAny_7dda,
    pub second: *const tuple_CopyableAny_7dda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e400 {
    pub first: *const tuple_CopyableAny_aefe,
    pub second: *const tuple_CopyableAny_aefe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cdce {
    pub first: *const tuple_CopyableAny_CopyableAny,
    pub second: *const tuple_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0f44 {
    pub first: *const tuple_CopyableAny,
    pub second: *const tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e0f7 {
    pub first: *const tuple_b38f,
    pub second: *const tuple_b38f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a8a0 {
    pub first: *const tuple_1705,
    pub second: *const tuple_1705,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_31c9 {
    pub first: *const tuple_c20e,
    pub second: *const tuple_c20e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_24db {
    pub first: *const tuple_5abf,
    pub second: *const tuple_5abf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c416 {
    pub first: *const tuple_8723,
    pub second: *const tuple_8723,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c866 {
    pub first: *const tuple_59c5,
    pub second: *const tuple_59c5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ba38 {
    pub first: *const tuple_cefd,
    pub second: *const tuple_cefd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_dc10 {
    pub first: *const tuple_225c,
    pub second: *const tuple_225c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_733c {
    pub first: *const tuple_292b,
    pub second: *const tuple_292b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d7c1 {
    pub first: *const tuple_ElementOfImplCorpusType_u8,
    pub second: *const tuple_ElementOfImplCorpusType_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_24b0 {
    pub first: *const tuple_ElementOfImplCorpusType,
    pub second: *const tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_394c {
    pub first: *const tuple_ASTNode_CopyableAny_CopyableAny,
    pub second: *const tuple_ASTNode_CopyableAny_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d62f {
    pub first: *const tuple_i32_i32_tuple_i32,
    pub second: *const tuple_i32_i32_tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5717 {
    pub first: *const tuple_i32_i32_vector_u8_bool,
    pub second: *const tuple_i32_i32_vector_u8_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b0d2 {
    pub first: *const tuple_i32_i32_vector_u8,
    pub second: *const tuple_i32_i32_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c841 {
    pub first: *const tuple_i32,
    pub second: *const tuple_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d0f1 {
    pub first: *const tuple_array_i32_4,
    pub second: *const tuple_array_i32_4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0efc {
    pub first: *const tuple_list_CopyableAny,
    pub second: *const tuple_list_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e729 {
    pub first: *const tuple_list_i32_list_i32,
    pub second: *const tuple_list_i32_list_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fe0d {
    pub first: *const tuple_fff1,
    pub second: *const tuple_fff1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7185 {
    pub first: *const tuple_list_tuple_string_CopyableAny,
    pub second: *const tuple_list_tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c9d5 {
    pub first: *const tuple_4b37,
    pub second: *const tuple_4b37,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b5fd {
    pub first: *const tuple_7018,
    pub second: *const tuple_7018,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f825 {
    pub first: *const tuple_a178,
    pub second: *const tuple_a178,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0ef1 {
    pub first: *const tuple_5bd2,
    pub second: *const tuple_5bd2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_eafd {
    pub first: *const tuple_44cc,
    pub second: *const tuple_44cc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d620 {
    pub first: *const tuple_string_CopyableAny,
    pub second: *const tuple_string_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_db5d {
    pub first: *const tuple_string_string,
    pub second: *const tuple_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5f55 {
    pub first: *const tuple_string,
    pub second: *const tuple_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8ab4 {
    pub first: *const tuple_8356,
    pub second: *const tuple_8356,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_09f0 {
    pub first: *const tuple_tuple_CopyableAny,
    pub second: *const tuple_tuple_CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_426e {
    pub first: *const tuple_tuple_ElementOfImplCorpusType,
    pub second: *const tuple_tuple_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5f73 {
    pub first: *const tuple_59d1,
    pub second: *const tuple_59d1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a128 {
    pub first: *const tuple_07ea,
    pub second: *const tuple_07ea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4215 {
    pub first: *const tuple_e895,
    pub second: *const tuple_e895,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c97d {
    pub first: *const tuple_7caf,
    pub second: *const tuple_7caf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e84f {
    pub first: *const tuple_8365,
    pub second: *const tuple_8365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5b60 {
    pub first: *const tuple_d73d,
    pub second: *const tuple_d73d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d553 {
    pub first: *const tuple_f893,
    pub second: *const tuple_f893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a1ac {
    pub first: *const tuple_variant_Flag_Flag,
    pub second: *const tuple_variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_22bc {
    pub first: *const tuple_vector_i32_i32,
    pub second: *const tuple_vector_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8436 {
    pub first: *const tuple_u8_ElementOfImplCorpusType,
    pub second: *const tuple_u8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0152 {
    pub first: *const tuple_u32,
    pub second: *const tuple_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2f0d {
    pub first: *const variant_i8_ElementOfImplCorpusType,
    pub second: *const variant_i8_ElementOfImplCorpusType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_559b {
    pub first: *const variant_CopyableAny_dc04,
    pub second: *const variant_CopyableAny_dc04,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_054d {
    pub first: *const variant_CopyableAny_f486,
    pub second: *const variant_CopyableAny_f486,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3e38 {
    pub first: *const variant_ede0,
    pub second: *const variant_ede0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f31a {
    pub first: *const variant_ElementOfImplCorpusType_i32,
    pub second: *const variant_ElementOfImplCorpusType_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2ae1 {
    pub first: *const variant_d3fa,
    pub second: *const variant_d3fa,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b58f {
    pub first: *const variant_e1d0,
    pub second: *const variant_e1d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6d69 {
    pub first: *const variant_ElementOfImplCorpusType_u32,
    pub second: *const variant_ElementOfImplCorpusType_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_29db {
    pub first: *const variant_09ab,
    pub second: *const variant_09ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3479 {
    pub first: *const variant_00fe,
    pub second: *const variant_00fe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_12d1 {
    pub first: *const variant_37e9,
    pub second: *const variant_37e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_031c {
    pub first: *const variant_1f78,
    pub second: *const variant_1f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_825f {
    pub first: *const variant_Flag_Flag,
    pub second: *const variant_Flag_Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_248d {
    pub first: *const vector_Edge,
    pub second: *const vector_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ca0c {
    pub first: *const vector_i32,
    pub second: *const vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d273 {
    pub first: *const vector_string,
    pub second: *const vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_862c {
    pub first: *const Matcher_Node_ptr,
    pub second: *const Matcher_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_bool {
    pub first: usize,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_string {
    pub first: usize,
    pub second: string,
}

impl rt::Destroy for pair_const_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_usize_string) { pair_const_usize_string::dtor(this) }
}

impl pair_const_usize_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_MoveOnlyType_usize {
    pub first: usize,
    pub second: MoveOnlyType_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f801 {
    pub first: *const DefaultExportKind,
    pub second: *const DefaultExportKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8272 {
    pub first: *const DriverActionKind,
    pub second: *const DriverActionKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_35ef {
    pub first: *const EdgeKind,
    pub second: *const EdgeKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_OpKind_ptr_ef14 {
    pub first: *const OpKind,
    pub second: *const OpKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5fbb {
    pub first: *const SyntheticModuleKind,
    pub second: *const SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0565 {
    pub first: *const ThenSettleKind,
    pub second: *const ThenSettleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_44bc {
    pub first: *const WrapperKind,
    pub second: *const WrapperKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_CrashKeyId_string {
    pub first: CrashKeyId,
    pub second: string,
}

impl rt::Destroy for pair_const_CrashKeyId_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_CrashKeyId_string) { pair_const_CrashKeyId_string::dtor(this) }
}

impl pair_const_CrashKeyId_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_UseCounterFeature_i32 {
    pub first: Isolate_UseCounterFeature,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a90b {
    pub first: *const Local_String_,
    pub second: *const Local_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Chunk_ptr_const_Chunk_ptr {
    pub first: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    pub second: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c79b {
    pub first: *const NonTrivial_i32,
    pub second: *const NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8e02 {
    pub first: *const SharedFlag,
    pub second: *const SharedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ca3b {
    pub first: *const ScopeIterator_ScopeType,
    pub second: *const ScopeIterator_ScopeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d409 {
    pub first: *const InnerPointerResolutionTest_ObjectRequest,
    pub second: *const InnerPointerResolutionTest_ObjectRequest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b5a5 {
    pub first: *const SnapshotScopeId,
    pub second: *const SnapshotScopeId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7fba {
    pub first: SnapshotScopeId,
    pub second: *mut SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_859a {
    pub first: *const FlagAndName,
    pub second: *const FlagAndName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d53f {
    pub first: *const Handle_JSArray,
    pub second: *const Handle_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_MachineRepresentation_i32 {
    pub first: MachineRepresentation,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_362a {
    pub first: MachineRepresentation,
    pub second: vector_AllocatedOperand,
}

impl pair_362a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_AllocatedOperand::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0841 {
    pub first: MachineRepresentation,
    pub second: vector_ConstantOperand,
}

impl pair_0841 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ConstantOperand::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ba0e {
    pub first: *const MicrotaskQueueTestConfig,
    pub second: *const MicrotaskQueueTestConfig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7d7a {
    pub first: *const NumberFormatSpan,
    pub second: *const NumberFormatSpan,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d8d1 {
    pub first: *const Runtime_FunctionId,
    pub second: *const Runtime_FunctionId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Type_i32 {
    pub first: Script_Type,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fe42 {
    pub first: *const Tagged_Object,
    pub second: *const Tagged_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_543b {
    pub first: *const ParameterType,
    pub second: *const ParameterType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_90ce {
    pub first: *const AllocatedOperand,
    pub second: *const AllocatedOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_27a2 {
    pub first: *const ConstantOperand,
    pub second: *const ConstantOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4998 {
    pub first: *const ElementAccess,
    pub second: *const ElementAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a0fd {
    pub first: *const InstructionOperand,
    pub second: *const InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ad1f {
    pub first: InstructionOperand,
    pub second: MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2fa9 {
    pub first: *const WriteBarrierKind,
    pub second: *const WriteBarrierKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1066 {
    pub first: *const SharedOperator,
    pub second: *const SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Key_Key {
    pub first: InterpreterState_Key,
    pub second: InterpreterState_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_649c {
    pub first: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    pub second: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fa0c {
    pub first: *const PureOperator,
    pub second: *const PureOperator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0559 {
    pub first: *const BinaryOperation,
    pub second: *const BinaryOperation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_635f {
    pub first: *const LoadWithToInt64Extension,
    pub second: *const LoadWithToInt64Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9900 {
    pub first: *const MachInst2,
    pub second: *const MachInst2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_893b {
    pub first: *const MemoryAccess,
    pub second: *const MemoryAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4133 {
    pub first: *const AddOrSub128,
    pub second: *const AddOrSub128,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bc1a {
    pub first: *const ArchShuffle,
    pub second: *const ArchShuffle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_53b7 {
    pub first: *const BoundedLoop,
    pub second: *const BoundedLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b536 {
    pub first: *const BoundedPartialLoop,
    pub second: *const BoundedPartialLoop,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b44c {
    pub first: *const Float32Type,
    pub second: *const Float32Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_581e {
    pub first: *const Float64Type,
    pub second: *const Float64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c2e2 {
    pub first: *const OverflowBinopOp,
    pub second: *const OverflowBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1781 {
    pub first: *const ShuffleWithZeroInput,
    pub second: *const ShuffleWithZeroInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_62fb {
    pub first: *const SwizzleConstants,
    pub second: *const SwizzleConstants,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9fb8 {
    pub first: *const Word32Type,
    pub second: *const Word32Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f11b {
    pub first: *const Word64Type,
    pub second: *const Word64Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2b0d {
    pub first: *const TestCaseData,
    pub second: *const TestCaseData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Flag_ptr_const_Flag_ptr {
    pub first: *const Flag,
    pub second: *const Flag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a559 {
    pub first: *const BreakHandler_BreakPoint,
    pub second: *const BreakHandler_BreakPoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_32a6 {
    pub first: *const CollectValuesBreakHandler_BreakpointValues,
    pub second: *const CollectValuesBreakHandler_BreakpointValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ec61 {
    pub first: *const DebugSideTableEntry,
    pub second: *const DebugSideTableEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e519 {
    pub first: *const AddressType,
    pub second: *const AddressType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1789 {
    pub first: *const CompileType,
    pub second: *const CompileType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Value_ptr_const_Value_ptr_13d62 {
    pub first: *const DebugSideTable_Entry_Value,
    pub second: *const DebugSideTable_Entry_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5c1f {
    pub first: *const FuzzExtMulPairwiseTree,
    pub second: *const FuzzExtMulPairwiseTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1c5f {
    pub first: *const GenericKind,
    pub second: *const GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2650 {
    pub first: *const Nullability,
    pub second: *const Nullability,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7793 {
    pub first: *const TrapHandlerStyle,
    pub second: *const TrapHandlerStyle,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d40d {
    pub first: *const WasmCodeRange,
    pub second: *const WasmCodeRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_996e {
    pub first: *const WasmOpcode,
    pub second: *const WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4bbf {
    pub first: *const WasmValue,
    pub second: *const WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6020 {
    pub first: *const FieldType,
    pub second: *const FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_047b {
    pub first: *const RecursionGroup,
    pub second: *const RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0d6c {
    pub first: *const SubType,
    pub second: *const SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c1e0 {
    pub first: *const ValType,
    pub second: *const ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_ShuffleKey_6bb4 {
    pub first: ShuffleKey,
    pub second: array_i8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_HeapObjectHeader_ptr_bool {
    pub first: *mut HeapObjectHeader,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f64_usize {
    pub first: f64,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_CopyableAny_ptr_CopyableAny_ptr {
    pub first: *mut CopyableAny,
    pub second: *mut CopyableAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_DictionaryEntry_string_ptr_bool {
    pub first: *mut DictionaryEntry_string,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5aed {
    pub first: *mut DictionaryEntry_string,
    pub second: *mut DictionaryEntry_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1e18 {
    pub first: *mut DictionaryEntry_vector_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6313 {
    pub first: *mut DictionaryEntry_vector_i32,
    pub second: *mut DictionaryEntry_vector_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1fdf {
    pub first: *mut DictionaryEntry_vector_u8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c465 {
    pub first: *mut DictionaryEntry_vector_u8,
    pub second: *mut DictionaryEntry_vector_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_601e {
    pub first: *mut DictionaryEntry_vector_u16,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7bf1 {
    pub first: *mut DictionaryEntry_vector_u16,
    pub second: *mut DictionaryEntry_vector_u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_FuzzTest_ptr_ptr_e633 {
    pub first: *mut *mut FuzzTest,
    pub second: *mut *mut FuzzTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Input_ptr_ptr_Input_ptr_ptr {
    pub first: *mut *mut FuzzTestFuzzerImpl_Input,
    pub second: *mut *mut FuzzTestFuzzerImpl_Input,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Edge_ptr_Edge_ptr {
    pub first: *mut RegexpDFA_Edge,
    pub second: *mut RegexpDFA_Edge,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_StateTransition_ptr_bool {
    pub first: *mut RegexpDFA_State_StateTransition,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ASTNode_ptr_ASTNode_ptr {
    pub first: *mut ASTNode,
    pub second: *mut ASTNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_d3a69 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_a5b87 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_4c677 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_54fa1 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_cabd9 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_cfd65 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_i32_Lambda_ptr_5a888 {
    pub first: i32,
    pub second: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_isize {
    pub first: i32,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_vector_ASTNode_ptr {
    pub first: i32,
    pub second: vector_ASTNode_ptr,
}

impl pair_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_ASTNode_ptr::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_Constant {
    pub first: i32,
    pub second: Constant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_MockNodeInfo {
    pub first: i32,
    pub second: MockNodeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_KnaMap_i32_i32_4 {
    pub first: i32,
    pub second: KnaMap_i32_i32_4,
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { KnaMap_i32_i32_4::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_raw_view_ptr_raw_view_ptr {
    pub first:
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    pub second:
        *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9609 {
    pub first: *mut *mut *mut DFA_State,
    pub second: *mut *mut *mut DFA_State,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_State_ptr_ptr_bool {
    pub first: *mut *mut DFA_State,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_State_ptr_i32 {
    pub first: *mut DFA_State,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_State_ptr_i32 {
    pub first: *mut DFA_State,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Thread_ptr_ptr_Thread_ptr_ptr {
    pub first: *mut *mut NFA_Thread,
    pub second: *mut *mut NFA_Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Prefilter_ptr_ptr_bool {
    pub first: *mut *mut Prefilter,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Regexp_ptr_i32 {
    pub first: *mut Regexp,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Regexp_ptr_i32 {
    pub first: *mut Regexp,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_IndexValue_ptr_bool {
    pub first: *mut SparseArray_i32_IndexValue,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169 {
    pub first: *mut SparseArray_i32_IndexValue,
    pub second: *mut SparseArray_i32_IndexValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6 {
    pub first: *mut SparseArray_Thread_ptr_IndexValue,
    pub second: *mut SparseArray_Thread_ptr_IndexValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_011c {
    pub first: *mut *mut WalkState_bool,
    pub second: *mut *mut WalkState_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e47c {
    pub first: *mut *mut WalkState_i32,
    pub second: *mut *mut WalkState_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_af27 {
    pub first: *mut *mut WalkState_Frag,
    pub second: *mut *mut WalkState_Frag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7e6b {
    pub first: *mut *mut WalkState_Info_ptr,
    pub second: *mut *mut WalkState_Info_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fed0 {
    pub first: *mut *mut WalkState_Regexp_ptr,
    pub second: *mut *mut WalkState_Regexp_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i16_ptr_i16_ptr {
    pub first: *mut i16,
    pub second: *mut i16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6e40 {
    pub first: __bit_iterator_vector_bool_1,
    pub second: __bit_iterator_vector_bool_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3bc3 {
    pub first: __hash_const_iterator_5ee0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3dad {
    pub first: __hash_const_iterator_6a76,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ae15 {
    pub first: __hash_const_iterator_a657,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1001 {
    pub first: __hash_const_iterator_348c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5242 {
    pub first: __hash_const_iterator_1e82,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8f58 {
    pub first: __hash_const_iterator_74fe,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4c66 {
    pub first: __hash_iterator_41bc,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_50ce {
    pub first: __hash_iterator_83a0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b786 {
    pub first: __hash_iterator_17f6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0754 {
    pub first: __hash_iterator_fa54,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_229f {
    pub first: __hash_iterator_677f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7ff3 {
    pub first: __hash_iterator_25b4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_56a3 {
    pub first: __hash_iterator_18ce,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6492 {
    pub first: __hash_iterator_4dd6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6851 {
    pub first: __hash_iterator_9625,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_dbf7 {
    pub first: __hash_iterator_2bb7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_88e2 {
    pub first: __hash_iterator_c526,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_efae {
    pub first: __hash_map_iterator_cdbb,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_310d {
    pub first: __hash_map_iterator_d263,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_aed1 {
    pub first: __hash_map_iterator_2f15,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a550 {
    pub first: __hash_map_iterator_bca2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e3db {
    pub first: __hash_map_iterator_8d45,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2ce3 {
    pub first: __hash_map_iterator_6473,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c1c7 {
    pub first: __map_const_iterator_e014,
    pub second: __map_const_iterator_e014,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b2ed {
    pub first: __map_iterator_af62,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4185 {
    pub first: __map_iterator_72d2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_21b3 {
    pub first: __map_iterator_fbad,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8ffd {
    pub first: __map_iterator_2351,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9053 {
    pub first: __map_iterator_66a8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1a71 {
    pub first: __map_iterator_c48a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6dad {
    pub first: __map_iterator_63d6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_abeb {
    pub first: __map_iterator_0d1f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_edce {
    pub first: __map_iterator_1f0f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_391d {
    pub first: __map_iterator_b80f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2a92 {
    pub first: __map_iterator_80fc,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5efc {
    pub first: __map_iterator_7356,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7553 {
    pub first: __map_iterator_64c2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_81b1 {
    pub first: __map_iterator_f3a7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0094 {
    pub first: __tree_const_iterator_9ef8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8ec0 {
    pub first: __tree_const_iterator_e4f5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_95af {
    pub first: __tree_const_iterator_62c7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ad82 {
    pub first: __tree_const_iterator_BasePage_ptr_d6b5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_369a {
    pub first: __tree_const_iterator_f64_282d,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6833 {
    pub first: __tree_const_iterator_f32_d918,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6573 {
    pub first: __tree_const_iterator_i64_5b45,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_81bd {
    pub first: __tree_const_iterator_isize_503c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cff8 {
    pub first: __tree_const_iterator_RuneRange_47c9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4e09 {
    pub first: __tree_const_iterator_i16_f842,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_26d0 {
    pub first: __tree_const_iterator_i8_db20,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2ca4 {
    pub first: __tree_const_iterator_ff28,
    pub second: __tree_const_iterator_ff28,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_176e {
    pub first: __tree_const_iterator_u8_7503,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b651 {
    pub first: __tree_const_iterator_u64_2eff,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_54c6 {
    pub first: __tree_const_iterator_u16_46ca,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_009e {
    pub first: __tree_const_iterator_NormalPage_ptr_5424,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ee2c {
    pub first: __tree_const_iterator_Tagged_Smi_9902,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3f41 {
    pub first: __tree_const_iterator_Node_ptr_e559,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_83a4 {
    pub first: __tree_iterator_c95c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_17d8 {
    pub first: __tree_iterator_669c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_58df {
    pub first: __tree_iterator_fc4b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5888 {
    pub first: __tree_iterator_BasePage_ptr_5387,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9dbd {
    pub first: __tree_iterator_f64_cf1f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fc8c {
    pub first: __tree_iterator_f32_0d29,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_35f9 {
    pub first: __tree_iterator_i64_2685,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7248 {
    pub first: __tree_iterator_isize_eb40,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8e9a {
    pub first: __tree_iterator_RuneRange_33a8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bae7 {
    pub first: __tree_iterator_i16_fd76,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4865 {
    pub first: __tree_iterator_i8_f7c6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4589 {
    pub first: __tree_iterator_f4c3,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e23f {
    pub first: __tree_iterator_5447,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_562a {
    pub first: __tree_iterator_94fa,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d4c4 {
    pub first: __tree_iterator_e4d2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d6c9 {
    pub first: __tree_iterator_00d9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4d57 {
    pub first: __tree_iterator_5292,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6bc6 {
    pub first: __tree_iterator_5040,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c9ff {
    pub first: __tree_iterator_a5d0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e928 {
    pub first: __tree_iterator_7924,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_693d {
    pub first: __tree_iterator_9bf2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_20da {
    pub first: __tree_iterator_03f3,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_715f {
    pub first: __tree_iterator_1ae8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_39a9 {
    pub first: __tree_iterator_5d76,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7709 {
    pub first: __tree_iterator_ae44,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d47a {
    pub first: __tree_iterator_dbbf,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8b38 {
    pub first: __tree_iterator_a877,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d25f {
    pub first: __tree_iterator_b035,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9a0b {
    pub first: __tree_iterator_35ef,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_91cd {
    pub first: __tree_iterator_b2cb,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1d2b {
    pub first: __tree_iterator_42c5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_adc8 {
    pub first: __tree_iterator_33c5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d9e5 {
    pub first: __tree_iterator_u8_07f8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1b60 {
    pub first: __tree_iterator_u64_778a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_64f5 {
    pub first: __tree_iterator_u16_63a2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1af8 {
    pub first: __tree_iterator_NormalPage_ptr_4177,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_120e {
    pub first: __tree_iterator_Tagged_Smi_4960,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_eff8 {
    pub first: __tree_iterator_Node_ptr_4aab,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_afad {
    pub first: __wrap_iter_i8_ptr,
    pub second: __wrap_iter_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_dae1 {
    pub first: __wrap_iter_const_i32_ptr,
    pub second: __wrap_iter_const_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8ac1 {
    pub first: __wrap_iter_const_u8_ptr,
    pub second: __wrap_iter_const_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e701 {
    pub first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    pub second: __Cr___wrap_iter_const_u16_ptr_b8fd7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_644b {
    pub first: __wrap_iter_pair_usize_i32_ptr,
    pub second: __wrap_iter_pair_usize_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e85d {
    pub first: __wrap_iter_u8_ptr,
    pub second: __wrap_iter_u8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_i32_MockNodeInfo_ptr_bool {
    pub first: *mut pair_i32_MockNodeInfo,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2f46 {
    pub first: *mut pair_i32_KnaMap_i32_i32_4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_string_Regexp_ptr_ptr_bool {
    pub first: *mut pair_string_Regexp_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_666a {
    pub first: *mut pair_u32_MockAvailableExpression,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_usize_i32_ptr_isize {
    pub first: *mut pair_usize_i32,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_830f {
    pub first: *mut pair_usize_i32,
    pub second: *mut pair_usize_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4e19 {
    pub first: reverse_iterator_pair_usize_i32_ptr,
    pub second: reverse_iterator_pair_usize_i32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_span_const_u8_9d38 {
    pub first: span_const_u8,
    pub second: unique_ptr_TestObject,
}

impl rt::Destroy for pair_span_const_u8_9d38 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_span_const_u8_9d38) { pair_span_const_u8_9d38::dtor(this) }
}

impl pair_span_const_u8_9d38 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_TestObject::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_Value {
    pub first: string,
    pub second: Value,
}

impl rt::Destroy for pair_string_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Value) { pair_string_Value::dtor(this) }
}

impl pair_string_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Json_dtor_2e845(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_Regexp_ptr {
    pub first: string,
    pub second: *mut Regexp,
}

impl rt::Destroy for pair_string_Regexp_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Regexp_ptr) { pair_string_Regexp_ptr::dtor(this) }
}

impl pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_pair_fn_fn {
    pub first: string,
    pub second: pair_fn_fn,
}

impl pair_string_pair_fn_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_unique_ptr_MoveOnlyAny {
    pub first: string,
    pub second: unique_ptr_MoveOnlyAny,
}

impl pair_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_MoveOnlyAny::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ByteSize {
    pub first: string,
    pub second: ByteSize,
}

impl rt::Destroy for pair_string_ByteSize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_ByteSize) { pair_string_ByteSize::dtor(this) }
}

impl pair_string_ByteSize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_Handle_Object {
    pub first: string,
    pub second: Handle_Object,
}

impl rt::Destroy for pair_string_Handle_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Handle_Object) { pair_string_Handle_Object::dtor(this) }
}

impl pair_string_Handle_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_Handle_Smi {
    pub first: string,
    pub second: Handle_Smi,
}

impl rt::Destroy for pair_string_Handle_Smi {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_Handle_Smi) { pair_string_Handle_Smi::dtor(this) }
}

impl pair_string_Handle_Smi {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_CanonicalTypeIndex {
    pub first: string,
    pub second: CanonicalTypeIndex,
}

impl rt::Destroy for pair_string_CanonicalTypeIndex {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_CanonicalTypeIndex) { pair_string_CanonicalTypeIndex::dtor(this) }
}

impl pair_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_ptr_string_view_ptr {
    pub first: *mut string_view,
    pub second: *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_unique_ptr_Task_TimeTicks {
    pub first: __Cr_unique_ptr_Task_abff1,
    pub second: TimeTicks,
}

impl pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_Task_abff1::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_70c2 {
    pub first: unique_ptr_MaglevCompilationInfo,
    pub second: *mut Graph,
}

impl rt::Destroy for pair_70c2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_70c2) { pair_70c2::dtor(this) }
}

impl pair_70c2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_MaglevCompilationInfo::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_vector_i32_vector_i32 {
    pub first: vector_i32,
    pub second: vector_i32,
}

impl rt::Destroy for pair_vector_i32_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_vector_i32_vector_i32) { pair_vector_i32_vector_i32::dtor(this) }
}

impl pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).second);
        vector_i32::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_vector_i8_vector_i32 {
    pub first: vector_i8,
    pub second: vector_i32,
}

impl rt::Destroy for pair_vector_i8_vector_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_vector_i8_vector_i32) { pair_vector_i8_vector_i32::dtor(this) }
}

impl pair_vector_i8_vector_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_i32::dtor(&raw mut (*this).second);
        vector_i8::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3bd7 {
    pub first: PolymorphicMatcher_HasSubstrMatcher_string,
    pub second: LineAndColumn,
}

impl rt::Destroy for pair_3bd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_3bd7) { pair_3bd7::dtor(this) }
}

impl pair_3bd7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PolymorphicMatcher_HasSubstrMatcher_string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_u32_string {
    pub first: u32,
    pub second: string,
}

impl pair_u32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_u32_MockAvailableExpression {
    pub first: u32,
    pub second: MockAvailableExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_u16_ptr_u16_ptr {
    pub first: *mut u16,
    pub second: *mut u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5e63 {
    pub first: *mut DriverActionSpec,
    pub second: *mut DriverActionSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_EdgeSpec_ptr_EdgeSpec_ptr {
    pub first: *mut EdgeSpec,
    pub second: *mut EdgeSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f2aa {
    pub first: *mut SourceModuleSpec,
    pub second: *mut SourceModuleSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_StmtSpec_ptr_StmtSpec_ptr {
    pub first: *mut StmtSpec,
    pub second: *mut StmtSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9340 {
    pub first: *mut SyntheticModuleKind,
    pub second: *mut SyntheticModuleKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Isolate_ptr_LocalContext_ptr {
    pub first: *mut Isolate,
    pub second: *mut LocalContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Local_Promise_45d0 {
    pub first: Local_Promise,
    pub second: shared_ptr_WasmStreaming,
}

impl rt::Destroy for pair_Local_Promise_45d0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_Local_Promise_45d0) { pair_Local_Promise_45d0::dtor(this) }
}

impl pair_Local_Promise_45d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_WasmStreaming::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Persistent_Value_ptr_i32 {
    pub first: *mut Persistent_Value,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f9f1 {
    pub first: *mut NonTrivial_i32,
    pub second: *mut NonTrivial_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_cfabd {
    pub first: SmallMap_3b85_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_e06eb {
    pub first: SmallMap_a279_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_SnapshotScopeId_ptr_bool {
    pub first: *mut SnapshotScopeId,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_SnapshotScopeId_18ff {
    pub first: SnapshotScopeId,
    pub second: *mut SnapshotSourceScopeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_158c {
    pub first: DirectHandle_String_,
    pub second: MaybeDirectHandle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8369 {
    pub first: *mut Handle_FixedArray,
    pub second: *mut Handle_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Handle_Object_ptr_i32 {
    pub first: *mut Handle_Object,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Handle_Object_LiteralFlag {
    pub first: Handle_Object,
    pub second: TestTypeOfFlags_LiteralFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Handle_String__f3fb {
    pub first: Handle_String_,
    pub second: MaybeHandle_String_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_db98 {
    pub first: *const *mut HeapEntry,
    pub second: *const *mut HeapEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_MachineRepresentation_i32 {
    pub first: MachineRepresentation,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Iterator__Iterator_ {
    pub first: SparseBitVector_Iterator_,
    pub second: SparseBitVector_Iterator_,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Tagged_Object_ptr_bool {
    pub first: *mut Tagged_Object,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_VirtualMemory_bce6 {
    pub first: VirtualMemory,
    pub second: unique_ptr_BoundedPageAllocator,
}

impl rt::Destroy for pair_VirtualMemory_bce6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_VirtualMemory_bce6) { pair_VirtualMemory_bce6::dtor(this) }
}

impl pair_VirtualMemory_bce6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_BoundedPageAllocator::dtor(&raw mut (*this).second);
        VirtualMemory::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e143 {
    pub first: *mut *mut *mut FrameStateDescriptor,
    pub second: *mut *mut *mut FrameStateDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fa0f {
    pub first: *mut *mut *mut Instruction,
    pub second: *mut *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_998d {
    pub first: InstructionOperand,
    pub second: MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_VReg_VReg {
    pub first: InstructionSequenceTest_VReg,
    pub second: InstructionSequenceTest_VReg,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_LocationOperand_LocationOperand {
    pub first: LocationOperand,
    pub second: LocationOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_CanonicalShuffle_d4f0 {
    pub first: SimdShuffle_CanonicalShuffle,
    pub second: array_u8_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_CanonicalShuffle_d4ca {
    pub first: SimdShuffle_CanonicalShuffle,
    pub second: array_u8_8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e403 {
    pub first: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub second: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_acfc {
    pub first: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    pub second: *mut *mut SnapshotTable_i32_Data_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e70d {
    pub first: *mut *mut SnapshotTable_i32_SnapshotData,
    pub second: *mut *mut SnapshotTable_i32_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bf23 {
    pub first: *mut *mut SnapshotTableEntry_bool_KeyData,
    pub second: *mut *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b690 {
    pub first: *mut *mut SnapshotTableEntry_i32_Data,
    pub second: *mut *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9ef5 {
    pub first: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    pub second: *mut *mut SnapshotTableEntry_i32_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_LiteralForTest_bool {
    pub first: LiteralForTest,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_78ce5 {
    pub first: KnaMap_i32_i32_4_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_c36cb {
    pub first: KnaMap_i32_i32_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_8690a {
    pub first: KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7535 {
    pub first: *const *mut Node,
    pub second: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    pub first: *mut FuzzBinopOp,
    pub second: *mut FuzzBinopOp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_GenericKind_ptr_GenericKind_ptr {
    pub first: *mut GenericKind,
    pub second: *mut GenericKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ValueType_bool {
    pub first: ValueType,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_WasmOpcode_ptr_WasmOpcode_ptr {
    pub first: *mut WasmOpcode,
    pub second: *mut WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_WasmValue_ptr_WasmValue_ptr {
    pub first: *mut WasmValue,
    pub second: *mut WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_FieldType_ptr_FieldType_ptr {
    pub first: *mut FieldType,
    pub second: *mut FieldType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Module_ptr_Module_ptr {
    pub first: *mut Module,
    pub second: *mut Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8532 {
    pub first: *mut RecursionGroup,
    pub second: *mut RecursionGroup,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_SubType_ptr_SubType_ptr {
    pub first: *mut SubType,
    pub second: *mut SubType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ValType_ptr_ValType_ptr {
    pub first: *mut ValType,
    pub second: *mut ValType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fn_fn {
    pub first: Option<unsafe fn()>,
    pub second: Option<unsafe fn()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fn_const_void_ptr {
    pub first: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    pub second: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_void_ptr_ptr_void_ptr_ptr {
    pub first: *mut *mut rt::c_void,
    pub second: *mut *mut rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_801c {
    pub first: *const *mut rt::c_void,
    pub second: *const *mut rt::c_void,
}

impl pair_const_usize_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_usize_string_ref_ef980(this: *mut Self, p1: *const Self) {
        (*this).first = (*p1).first;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn __Cr_new_pair_i32_KnaMap_i32_i32_4_ref_fcef8(p1: *const Self) -> Self {
        Self {
            first: (*p1).first,
            second: KnaMap_i32_i32_4::maglev_new_KnaMap_i32_i32_4_ref_c6b68(&raw const (*p1).second),
        }
    }
}

impl pair_string_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_ByteSize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).first, &raw const (*p1).first);
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_3bd7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        PolymorphicMatcher_HasSubstrMatcher_string::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(
            &raw mut (*this).first,
            &raw const (*p1).first,
        );
        (*this).second = (*p1).second;
    }
}

impl pair_const_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: vector_ASTNode_ptr::new_vector_ASTNode_ptr_ref(&raw mut (*p1).second) }
    }
}

impl pair_const_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        MoveOnlyType_i32::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_const_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = unique_ptr_MoveOnlyAny::new(&raw mut (*p1).second);
    }
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        TestInstance_CapturedOperation::ctor_CapturedOperation_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_usize_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_usize_string_ref_7b46f(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        MoveOnlyType_usize::ctor(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_CrashKeyId_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: vector_ASTNode_ptr::new_vector_ASTNode_ptr_ref(&raw mut (*p1).second) }
    }
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn __Cr_new_pair_i32_KnaMap_i32_i32_4_ref_d51ce(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: KnaMap_i32_i32_4::maglev_new_KnaMap_i32_i32_4_ref_b6bab(&raw mut (*p1).second),
        }
    }
}

impl pair_span_const_u8_9d38 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { first: (*p1).first, second: unique_ptr_TestObject::new(&raw mut (*p1).second) }
    }
}

impl pair_string_Value {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = unique_ptr_MoveOnlyAny::new(&raw mut (*p1).second);
    }
}

impl pair_const_Status_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn new_a955() -> Self { Self { first: std::ptr::null::<Status>(), second: std::ptr::null::<i8>() } }
}

impl __Cr_pair_iterator_bool_e06eb {
    #[inline]
    pub unsafe fn new_1608() -> Self { Self { first: SmallMap_a279_iterator::new(), second: false } }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn new_e8ba(__t1: i32, __t2: i32) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_const_i32_u32 {
    #[inline]
    pub unsafe fn new_967c(__t1: i32, __t2: u32) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_const_ShuffleKey_6bb4 {
    #[inline]
    pub unsafe fn new_4092(__t1: ShuffleKey, __t2: array_i8_16) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn new_6aa2(__t1: i32, __t2: i32) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_i32_isize {
    #[inline]
    pub unsafe fn new_754a(__t1: i32, __t2: isize) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_pair_usize_i32_ptr_isize {
    #[inline]
    pub unsafe fn new_4bf4(__t1: *mut pair_usize_i32, __t2: isize) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_vector_i32_vector_i32 {
    #[inline]
    pub unsafe fn ctor_cfd2(this: *mut Self, __t1: *const vector_i32, __t2: *const vector_i32) {
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).first, __t1);
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).second, __t2);
    }
}

impl pair_vector_i8_vector_i32 {
    #[inline]
    pub unsafe fn ctor_a8f1(this: *mut Self, __t1: *const vector_i8, __t2: *const vector_i32) {
        vector_i8::ctor(&raw mut (*this).first, __t1);
        vector_i32::ctor_vector_i32_ref(&raw mut (*this).second, __t2);
    }
}

impl pair_ValueType_bool {
    #[inline]
    pub unsafe fn new_9fcc(__t1: ValueType, __t2: bool) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_Value_ptr_Value_ptr {
    #[inline]
    pub unsafe fn new_Value_ptr_Value_ptr_0(__u1: *mut Value, __u2: *mut Value) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn new_FastTypeIdType_ref_fn_0(
        __u1: FastTypeIdType,
        __u2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_78a7 {
    #[inline]
    pub unsafe fn new_f57f(__u1: *mut map_slot_type_FastTypeIdType_fn, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_42cd(__u1: *mut map_slot_type_FastTypeIdType_fn, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_map_slot_type_i32_i32_ptr_bool {
    #[inline]
    pub unsafe fn new_f61a(__u1: *mut map_slot_type_i32_i32, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_map_slot_type_i32_i32_ptr_bool_0(__u1: *mut map_slot_type_i32_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fec9 {
    #[inline]
    pub unsafe fn new_6d4d(__u1: *mut map_slot_type_i32_vector_ASTNode_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_d976(__u1: *mut map_slot_type_i32_vector_ASTNode_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1434 {
    #[inline]
    pub unsafe fn new_0286(__u1: *mut map_slot_type_State_ptr_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_3204(__u1: *mut map_slot_type_State_ptr_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f535 {
    #[inline]
    pub unsafe fn new_70e9(__u1: *mut map_slot_type_Regexp_ptr_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_b0b8(__u1: *mut map_slot_type_Regexp_ptr_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7eef {
    #[inline]
    pub unsafe fn new_8fce(__u1: *mut map_slot_type_string_pair_fn_fn, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_fe52(__u1: *mut map_slot_type_string_pair_fn_fn, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6328 {
    #[inline]
    pub unsafe fn new_431a(__u1: *mut map_slot_type_string_unique_ptr_MoveOnlyAny, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_486d(__u1: *mut map_slot_type_string_unique_ptr_MoveOnlyAny, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_map_slot_type_usize_i32_ptr_bool {
    #[inline]
    pub unsafe fn new_fb10(__u1: *mut map_slot_type_usize_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_5fa7(__u1: *mut map_slot_type_usize_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f942 {
    #[inline]
    pub unsafe fn new_569c(__u1: *mut map_slot_type_SnapshotScopeId_9cc0, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_8642(__u1: *mut map_slot_type_SnapshotScopeId_9cc0, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_68a6c {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_2414_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_6d2a4 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashMapPolicy_i32_i32_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_13ac6 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_4579_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_e8c7d {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_FlatHashMapPolicy_State_ptr_i32_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_c46ac {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_FlatHashMapPolicy_Regexp_ptr_i32_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_073cb {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_e872_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_d3967 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_79d1_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_47649 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashMapPolicy_usize_i32_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_4a2cc {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_5a1e_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_ae5c7 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(__u1: raw_hash_set_2a54_iterator, __u2: raw_hash_set_2a54_iterator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_ea733 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_2a54_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_22bc0 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(__u1: raw_hash_set_9456_iterator, __u2: raw_hash_set_9456_iterator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_8a149 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_9456_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_4ef03 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(__u1: raw_hash_set_939e_iterator, __u2: raw_hash_set_939e_iterator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_37e7a {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_939e_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_820f3 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(__u1: raw_hash_set_ea0c_iterator, __u2: raw_hash_set_ea0c_iterator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_2fbb2 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_ea0c_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_3db24 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_3b56_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_1aaec {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_dc7d_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_9a77d {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashSetPolicy_string_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_42e88 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(
        __u1: raw_hash_set_FlatHashSetPolicy_u8_iterator,
        __u2: raw_hash_set_FlatHashSetPolicy_u8_iterator,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_6c0d3 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashSetPolicy_u8_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_a4628 {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(
        __u1: raw_hash_set_FlatHashSetPolicy_u32_iterator,
        __u2: raw_hash_set_FlatHashSetPolicy_u32_iterator,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_065a6 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashSetPolicy_u32_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_iterator_f18ce {
    #[inline]
    pub unsafe fn new_iterator_iterator_0(
        __u1: raw_hash_set_FlatHashSetPolicy_u16_iterator,
        __u2: raw_hash_set_FlatHashSetPolicy_u16_iterator,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_573c0 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_FlatHashSetPolicy_u16_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bool_V_BigInt {
    #[inline]
    pub unsafe fn new_bool_V_BigInt_0(__u1: bool, __u2: V_BigInt) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_bool_V_Smi {
    #[inline]
    pub unsafe fn new_bool_V_Smi_0(__u1: bool, __u2: V_Smi) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_bool_V_String_ {
    #[inline]
    pub unsafe fn new_bool_V_String__0(__u1: bool, __u2: V_String_) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_bool_V_Undefined {
    #[inline]
    pub unsafe fn new_bool_V_Undefined_0(__u1: bool, __u2: V_Undefined) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_bool_V_Number {
    #[inline]
    pub unsafe fn new_bool_V_Number_0(__u1: bool, __u2: V_Number) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_i8_ptr_bool {
    #[inline]
    pub unsafe fn new_i8_ptr_bool_0(__u1: *mut i8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4b5e {
    #[inline]
    pub unsafe fn new_5e41(
        __u1: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __u2: *const Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Value_ptr_const_Value_ptr_44621 {
    #[inline]
    pub unsafe fn new_const_Value_ptr_24fd(__u1: *const Value, __u2: *const Value) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_cefb {
    #[inline]
    pub unsafe fn new_ed65(
        __u1: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __u2: *const RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fc5a {
    #[inline]
    pub unsafe fn new_c3f7(
        __u1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __u2: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0a43 {
    #[inline]
    pub unsafe fn new_5750(
        __u1: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __u2: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_75c5 {
    #[inline]
    pub unsafe fn new_0d0c(
        __u1: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __u2: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f27b {
    #[inline]
    pub unsafe fn new_84ae(
        __u1: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __u2: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_aea0 {
    #[inline]
    pub unsafe fn new_01d4(
        __u1: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __u2: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4177 {
    #[inline]
    pub unsafe fn new_8f91(
        __u1: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __u2: *const HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_FastTypeIdType_fn {
    #[inline]
    pub unsafe fn new_FastTypeIdType_ref_fn_0(
        __u1: FastTypeIdType,
        __u2: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_bool_ptr_const_bool_ptr {
    #[inline]
    pub unsafe fn new_const_bool_ptr_const_bool_ptr_0(__u1: *const bool, __u2: *const bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_0e59e(
        __u1: *const [i8; 101],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_25117(
        __u1: *const [i8; 102],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5cae1(
        __u1: *const [i8; 103],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_203d3(
        __u1: *const [i8; 107],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_feae5(
        __u1: *const [i8; 111],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_f99d8(
        __u1: *const [i8; 119],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_fe858(
        __u1: *const [i8; 120],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_22e97(
        __u1: *const [i8; 123],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_a6ebc(
        __u1: *const [i8; 127],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_2eb95(
        __u1: *const [i8; 136],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_3dd6c(
        __u1: *const [i8; 138],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_1e289(
        __u1: *const [i8; 140],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_b224c(
        __u1: *const [i8; 141],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_57cb1(
        __u1: *const [i8; 149],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5c8da(
        __u1: *const [i8; 162],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_0f388(
        __u1: *const [i8; 218],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5d9f6(__u1: *const [i8; 38], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_1bd85(__u1: *const [i8; 39], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_6bb21(__u1: *const [i8; 45], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_75036(__u1: *const [i8; 48], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_9eac7(__u1: *const [i8; 50], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_30b5c(__u1: *const [i8; 52], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_71fa2(__u1: *const [i8; 53], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_ee70a(__u1: *const [i8; 54], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5c783(__u1: *const [i8; 56], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_681cc(__u1: *const [i8; 59], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_d3545(__u1: *const [i8; 61], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_03577(__u1: *const [i8; 66], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_26c58(__u1: *const [i8; 67], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_05042(__u1: *const [i8; 68], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_e639b(__u1: *const [i8; 69], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_b91a0(__u1: *const [i8; 70], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_8443b(__u1: *const [i8; 71], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_6e2e5(__u1: *const [i8; 75], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_aa4d3(__u1: *const [i8; 76], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_ae6e6(__u1: *const [i8; 77], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_cd3ec(__u1: *const [i8; 91], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_4168d(__u1: *const [i8; 94], __u2: i32) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_22d82(
        __u1: *const [i8; 962],
        __u2: i32,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_Boolean {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_62bab(
        __u1: *const [i8; 147],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_961b1(
        __u1: *const [i8; 20],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_b1eaa(
        __u1: *const [i8; 22],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_79fc6(
        __u1: *const [i8; 64],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_80ac9(
        __u1: *const [i8; 65],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_ed706(
        __u1: *const [i8; 69],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_d3a17(
        __u1: *const [i8; 78],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_e6e04(
        __u1: *const [i8; 89],
        __u2: Handle_Boolean,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_HeapNumber {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_eaaad(
        __u1: *const [i8; 100],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_4d423(
        __u1: *const [i8; 108],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_77bf0(
        __u1: *const [i8; 25],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_db248(
        __u1: *const [i8; 30],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_f3b71(
        __u1: *const [i8; 61],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_4515f(
        __u1: *const [i8; 65],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_81710(
        __u1: *const [i8; 75],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_f0a3e(
        __u1: *const [i8; 79],
        __u2: Handle_HeapNumber,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_Null {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Null_0_i8_array_ref_Handle_Null_ref_155_3a7d2(
        __u1: *const [i8; 32],
        __u2: Handle_Null,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Null_0_i8_array_ref_Handle_Null_ref_155_19279(
        __u1: *const [i8; 51],
        __u2: Handle_Null,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_Object {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_86ff8(
        __u1: *const [i8; 101],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_f4d3e(
        __u1: *const [i8; 102],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_a2349(
        __u1: *const [i8; 104],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_e0603(
        __u1: *const [i8; 106],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_de19c(
        __u1: *const [i8; 108],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_d62d1(
        __u1: *const [i8; 109],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6cd5e(
        __u1: *const [i8; 10],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_09f37(
        __u1: *const [i8; 112],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_4fbdb(
        __u1: *const [i8; 112],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_0b6c5(
        __u1: *const [i8; 115],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_b7798(
        __u1: *const [i8; 116],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3e600(
        __u1: *const [i8; 118],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_e33a6(
        __u1: *const [i8; 131],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_97724(
        __u1: *const [i8; 133],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_0a0b6(
        __u1: *const [i8; 136],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_b066d(
        __u1: *const [i8; 138],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_75865(
        __u1: *const [i8; 141],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6918e(
        __u1: *const [i8; 148],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6cb0a(
        __u1: *const [i8; 162],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_0ab08(
        __u1: *const [i8; 164],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_14395(
        __u1: *const [i8; 168],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn new_i8_array_ref_Handle_False_0(__u1: *const [i8; 17], __u2: Handle_False) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_False(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_d7c91(
        __u1: *const [i8; 17],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_67d00(
        __u1: *const [i8; 17],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_92e01(
        __u1: *const [i8; 17],
        __u2: Handle_True,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_True(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_ed51e(
        __u1: *const [i8; 17],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Undefined(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c4eec(
        __u1: *const [i8; 18],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_0cc9b(
        __u1: *const [i8; 197],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_00b87(
        __u1: *const [i8; 19],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_96894(
        __u1: *const [i8; 21],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_29f40(
        __u1: *const [i8; 222],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_14ed4(
        __u1: *const [i8; 23],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_36860(
        __u1: *const [i8; 23],
        __u2: Handle_True,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_True(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_179cc(
        __u1: *const [i8; 25],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_61df5(
        __u1: *const [i8; 26],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_adb81(
        __u1: *const [i8; 29],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_e1cbf(
        __u1: *const [i8; 30],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_51d27(
        __u1: *const [i8; 30],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_80de9(
        __u1: *const [i8; 32],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1d54b(
        __u1: *const [i8; 346],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_4a9ad(
        __u1: *const [i8; 34],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_9b3da(
        __u1: *const [i8; 36],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_4bd51(
        __u1: *const [i8; 37],
        __u2: Handle_True,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_True(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_ad671(
        __u1: *const [i8; 38],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_b2b2c(
        __u1: *const [i8; 38],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3098c(
        __u1: *const [i8; 39],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_8ce3a(
        __u1: *const [i8; 40],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_546bc(
        __u1: *const [i8; 43],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_ca308(
        __u1: *const [i8; 43],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Undefined(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_199b7(
        __u1: *const [i8; 44],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Undefined(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_304f6(
        __u1: *const [i8; 45],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_f5571(
        __u1: *const [i8; 46],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_adc8a(
        __u1: *const [i8; 46],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_45a15(
        __u1: *const [i8; 48],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_2f005(
        __u1: *const [i8; 48],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_4fff6(
        __u1: *const [i8; 50],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_38b52(
        __u1: *const [i8; 50],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_0b262(
        __u1: *const [i8; 50],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_cae25(
        __u1: *const [i8; 52],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_fe9f5(
        __u1: *const [i8; 52],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_680de(
        __u1: *const [i8; 53],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_f9a3f(
        __u1: *const [i8; 53],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_84030(
        __u1: *const [i8; 55],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_79086(
        __u1: *const [i8; 55],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_d0a67(
        __u1: *const [i8; 56],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_838c7(
        __u1: *const [i8; 58],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c07ee(
        __u1: *const [i8; 59],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_e6092(
        __u1: *const [i8; 61],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_4d740(
        __u1: *const [i8; 62],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_d9fa6(
        __u1: *const [i8; 63],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_237de(
        __u1: *const [i8; 64],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_e33bb(
        __u1: *const [i8; 64],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_fbb2b(
        __u1: *const [i8; 65],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_d4a93(
        __u1: *const [i8; 70],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_dfb9d(
        __u1: *const [i8; 70],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_4bc21(
        __u1: *const [i8; 71],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_cd0ae(
        __u1: *const [i8; 74],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_68935(
        __u1: *const [i8; 75],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_df95b(
        __u1: *const [i8; 77],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_5a340(
        __u1: *const [i8; 78],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_1c5a7(
        __u1: *const [i8; 78],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_54773(
        __u1: *const [i8; 79],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_a8623(
        __u1: *const [i8; 81],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3e08d(
        __u1: *const [i8; 81],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c22c1(
        __u1: *const [i8; 82],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_1978d(
        __u1: *const [i8; 82],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Undefined(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_21f80(
        __u1: *const [i8; 83],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_e3d32(
        __u1: *const [i8; 84],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_ed4f7(
        __u1: *const [i8; 85],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_762b2(
        __u1: *const [i8; 87],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_10cc3(
        __u1: *const [i8; 88],
        __u2: Handle_Object,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6be72(
        __u1: *const [i8; 92],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Smi(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_2b8fc(
        __u1: *const [i8; 94],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_String_(__u2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_9a66b(
        __u1: *const [i8; 95],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: Handle_Object::new_Number(__u2) }
    }
}

impl pair_const_i8_ptr_Handle_Smi {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_31e18(
        __u1: *const [i8; 103],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_38a3a(
        __u1: *const [i8; 106],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c0fee(
        __u1: *const [i8; 108],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_91a14(
        __u1: *const [i8; 109],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6b218(
        __u1: *const [i8; 10],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_443a4(
        __u1: *const [i8; 123],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_b508a(
        __u1: *const [i8; 164],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_accdb(
        __u1: *const [i8; 20],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_946d8(
        __u1: *const [i8; 21],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_e0fcb(
        __u1: *const [i8; 22],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_0fd14(
        __u1: *const [i8; 23],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_78f33(
        __u1: *const [i8; 26],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3ba81(
        __u1: *const [i8; 27],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_49fab(
        __u1: *const [i8; 28],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_07f42(
        __u1: *const [i8; 31],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_45ed1(
        __u1: *const [i8; 33],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_7154c(
        __u1: *const [i8; 36],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_86809(
        __u1: *const [i8; 37],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_56c6c(
        __u1: *const [i8; 38],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c6723(
        __u1: *const [i8; 39],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_9ad7f(
        __u1: *const [i8; 40],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_dcff7(
        __u1: *const [i8; 43],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_5892d(
        __u1: *const [i8; 44],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3e032(
        __u1: *const [i8; 45],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_88f50(
        __u1: *const [i8; 46],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_414a0(
        __u1: *const [i8; 49],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_9194c(
        __u1: *const [i8; 50],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_8f1c1(
        __u1: *const [i8; 51],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_01c67(
        __u1: *const [i8; 53],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3a5c6(
        __u1: *const [i8; 55],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_03b03(
        __u1: *const [i8; 57],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_429cc(
        __u1: *const [i8; 64],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_26bd0(
        __u1: *const [i8; 65],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_355c7(
        __u1: *const [i8; 68],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_481e2(
        __u1: *const [i8; 70],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_27fb2(
        __u1: *const [i8; 81],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_53381(
        __u1: *const [i8; 89],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_a5029(
        __u1: *const [i8; 90],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_a38f2(
        __u1: *const [i8; 93],
        __u2: Handle_Smi,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_String_ {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ba027(
        __u1: *const [i8; 101],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_28e91(
        __u1: *const [i8; 103],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_cf83b(
        __u1: *const [i8; 104],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_8053a(
        __u1: *const [i8; 106],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1f89b(
        __u1: *const [i8; 115],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_80930(
        __u1: *const [i8; 152],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_03ee0(
        __u1: *const [i8; 16],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_2f662(
        __u1: *const [i8; 18],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_67381(
        __u1: *const [i8; 20],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_6bfce(
        __u1: *const [i8; 23],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_88593(
        __u1: *const [i8; 28],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_278de(
        __u1: *const [i8; 30],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_62836(
        __u1: *const [i8; 32],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1195a(
        __u1: *const [i8; 33],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_fb5fb(
        __u1: *const [i8; 34],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ff9b7(
        __u1: *const [i8; 36],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_9c62b(
        __u1: *const [i8; 37],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_3c654(
        __u1: *const [i8; 38],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_97898(
        __u1: *const [i8; 41],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_b3a2e(
        __u1: *const [i8; 42],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_10244(
        __u1: *const [i8; 44],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_41056(
        __u1: *const [i8; 52],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ee2de(
        __u1: *const [i8; 54],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_4e037(
        __u1: *const [i8; 56],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_047bf(
        __u1: *const [i8; 59],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_8a1b1(
        __u1: *const [i8; 64],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_987bb(
        __u1: *const [i8; 65],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_75769(
        __u1: *const [i8; 66],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1b9ed(
        __u1: *const [i8; 70],
        __u2: Handle_String_,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_True {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_9a031(
        __u1: *const [i8; 44],
        __u2: Handle_True,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_0d29f(
        __u1: *const [i8; 53],
        __u2: Handle_True,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_Undefined {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_a2ab2(
        __u1: *const [i8; 15],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_8a575(
        __u1: *const [i8; 17],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_55615(
        __u1: *const [i8; 18],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_084b5(
        __u1: *const [i8; 21],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_5008b(
        __u1: *const [i8; 26],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_63c36(
        __u1: *const [i8; 31],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_0df88(
        __u1: *const [i8; 42],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_98f45(
        __u1: *const [i8; 45],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_1747a(
        __u1: *const [i8; 59],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_6c853(
        __u1: *const [i8; 68],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_0b5d1(
        __u1: *const [i8; 70],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_22ecc(
        __u1: *const [i8; 74],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_062f3(
        __u1: *const [i8; 86],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_264e2(
        __u1: *const [i8; 87],
        __u2: Handle_Undefined,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_const_i8_ptr_Handle_Number {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_44f1b(
        __u1: *const [i8; 18],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_54889(
        __u1: *const [i8; 23],
        __u2: Handle_Number,
    ) -> Self {
        Self { first: __u1 as *const i8, second: __u2 }
    }
}

impl pair_3431 {
    #[inline]
    pub unsafe fn new_6d87(__u1: *const CustomSpaceIndex, __u2: *const CustomSpaceIndex) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_559d {
    #[inline]
    pub unsafe fn new_79bb(__u1: *const CopyableAny, __u2: *const CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9670 {
    #[inline]
    pub unsafe fn new_9708(__u1: *const DictionaryEntry_string, __u2: *const DictionaryEntry_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f4b8 {
    #[inline]
    pub unsafe fn new_e9b8(__u1: *const DictionaryEntry_vector_i32, __u2: *const DictionaryEntry_vector_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a87c {
    #[inline]
    pub unsafe fn new_dd7c(__u1: *const DictionaryEntry_vector_u8, __u2: *const DictionaryEntry_vector_u8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8785 {
    #[inline]
    pub unsafe fn new_ca94(__u1: *const DictionaryEntry_vector_u16, __u2: *const DictionaryEntry_vector_u16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_07fa {
    #[inline]
    pub unsafe fn new_6147(__u1: *const ElementOfImplCorpusType, __u2: *const ElementOfImplCorpusType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Edge_ptr_const_Edge_ptr {
    #[inline]
    pub unsafe fn new_const_Edge_ptr_const_Edge_ptr_0(
        __u1: *const RegexpDFA_Edge,
        __u2: *const RegexpDFA_Edge,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_State_ptr_const_State_ptr {
    #[inline]
    pub unsafe fn new_const_State_ptr_492b(__u1: *const RegexpDFA_State, __u2: *const RegexpDFA_State) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3e7f {
    #[inline]
    pub unsafe fn new_b55a(
        __u1: *const RegexpDFA_State_StateTransition,
        __u2: *const RegexpDFA_State_StateTransition,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_02d1 {
    #[inline]
    pub unsafe fn new_0916(__u1: *const ASTNode, __u2: *const ASTNode) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_3273 {
    #[inline]
    pub unsafe fn new_d3d4(__u1: *const IRObject, __u2: *const IRObject) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_2ad31(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i32_u32 {
    #[inline]
    pub unsafe fn new_i32_ref_u32_ref_0(__u1: i32, __u2: u32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn ctor_i32_ref_MoveOnlyType_i32_0(this: *mut Self, __u1: i32, __u2: *mut MoveOnlyType_i32) {
        (*this).first = __u1;
        MoveOnlyType_i32::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_const_i32_Block_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_Block_ptr_0(__u1: i32, __u2: *mut Block) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_i16_ptr_const_i16_ptr {
    #[inline]
    pub unsafe fn new_const_i16_ptr_const_i16_ptr_0(__u1: *const i16, __u2: *const i16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn new_const_i8_ptr_const_i8_ptr_0(__u1: *const i8, __u2: *const i8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0268 {
    #[inline]
    pub unsafe fn new_6035(__u1: *const array_f64_8, __u2: *const array_f64_8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bc7d {
    #[inline]
    pub unsafe fn new_2228(__u1: *const array_f32_16, __u2: *const array_f32_16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8fdb {
    #[inline]
    pub unsafe fn new_c08d(__u1: *const array_f32_8, __u2: *const array_f32_8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_03ab {
    #[inline]
    pub unsafe fn new_ded3(__u1: *const array_i32_4, __u2: *const array_i32_4) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8887 {
    #[inline]
    pub unsafe fn new_97a2(__u1: *const array_i16_16, __u2: *const array_i16_16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6a65 {
    #[inline]
    pub unsafe fn new_403d(__u1: *const array_i8_32, __u2: *const array_i8_32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6893 {
    #[inline]
    pub unsafe fn new_47f8(__u1: *const array_u8_16, __u2: *const array_u8_16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e707 {
    #[inline]
    pub unsafe fn new_af7a(__u1: *const array_u8_32, __u2: *const array_u8_32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b459 {
    #[inline]
    pub unsafe fn new_b0d3(__u1: *const array_usize_12, __u2: *const array_usize_12) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7a4b {
    #[inline]
    pub unsafe fn new_1df8(__u1: *const array_usize_4, __u2: *const array_usize_4) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0c0d {
    #[inline]
    pub unsafe fn new_186a(__u1: *const array_usize_8, __u2: *const array_usize_8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_feda {
    #[inline]
    pub unsafe fn new_1e7d(__u1: *const array_u16_16, __u2: *const array_u16_16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_99d3 {
    #[inline]
    pub unsafe fn new_c183(__u1: *const list_CopyableAny, __u2: *const list_CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9dd7 {
    #[inline]
    pub unsafe fn new_8de6(
        __u1: *const list_ElementOfImplCorpusType,
        __u2: *const list_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c94a {
    #[inline]
    pub unsafe fn new_9978(__u1: *const list_i32, __u2: *const list_i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_a50c {
    #[inline]
    pub unsafe fn new_422d(__u1: *const list_tuple_i8, __u2: *const list_tuple_i8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5f12 {
    #[inline]
    pub unsafe fn new_9ea4(__u1: *const list_db77, __u2: *const list_db77) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7610 {
    #[inline]
    pub unsafe fn new_d240(
        __u1: *const list_tuple_ElementOfImplCorpusType_u8,
        __u2: *const list_tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fd2d {
    #[inline]
    pub unsafe fn new_74d1(__u1: *const list_6dd3, __u2: *const list_6dd3) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_99cc {
    #[inline]
    pub unsafe fn new_76c3(
        __u1: *const list_tuple_string_CopyableAny,
        __u2: *const list_tuple_string_CopyableAny,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c2d3 {
    #[inline]
    pub unsafe fn new_14fd(__u1: *const list_ff33, __u2: *const list_ff33) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8961 {
    #[inline]
    pub unsafe fn new_eef7(__u1: *const list_98dd, __u2: *const list_98dd) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_40e6 {
    #[inline]
    pub unsafe fn new_7484(__u1: *const list_c7b7, __u2: *const list_c7b7) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bac2 {
    #[inline]
    pub unsafe fn new_ec10(__u1: *const list_c801, __u2: *const list_c801) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8b7c {
    #[inline]
    pub unsafe fn new_b97f(
        __u1: *const list_tuple_u8_ElementOfImplCorpusType,
        __u2: *const list_tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7701 {
    #[inline]
    pub unsafe fn new_7db4(__u1: *const list_24c3, __u2: *const list_24c3) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5a80 {
    #[inline]
    pub unsafe fn new_0632(
        __u1: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
        __u2: *const crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7e07 {
    #[inline]
    pub unsafe fn new_8098(
        __u1: *const pair_const_UseCounterFeature_i32,
        __u2: *const pair_const_UseCounterFeature_i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6c9b {
    #[inline]
    pub unsafe fn new_f974(__u1: *const pair_f64_usize, __u2: *const pair_f64_usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d9b1 {
    #[inline]
    pub unsafe fn new_1335(__u1: *const pair_string_usize, __u2: *const pair_string_usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a4af {
    #[inline]
    pub unsafe fn new_4d59(__u1: *const pair_string_ByteSize, __u2: *const pair_string_ByteSize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_11be {
    #[inline]
    pub unsafe fn new_835c(__u1: *const pair_vector_i32_vector_i32, __u2: *const pair_vector_i32_vector_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9474 {
    #[inline]
    pub unsafe fn new_e21b(__u1: *const pair_3bd7, __u2: *const pair_3bd7) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor_string_ref_i32_0(this: *mut Self, __u1: *const string, __u2: *mut i32) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn ctor_i8_ptr_ref_mutrtcvoid_0(this: *mut Self, __u1: *const i8, __u2: *mut *mut rt::c_void) {
        string::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator_i8));
        (*this).second = unique_ptr_Entry::new_default_delete_Entry_0_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
    }
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn ctor_string_usize_0_string_ref(this: *mut Self, __u1: *mut string, __u2: *mut usize) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_ExportSnapshot {
    #[inline]
    pub unsafe fn ctor_string_ref_ExportSnapshot_0(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut ModuleGraphTest_ExportSnapshot,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_Global_Module {
    #[inline]
    pub unsafe fn ctor_string_ref_Global_Module_0(this: *mut Self, __u1: *mut string, __u2: *mut Global_Module) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        Global_Module::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn ctor_string_ref_CapturedOperation_0(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut TestInstance_CapturedOperation,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        TestInstance_CapturedOperation::ctor_CapturedOperation_ref(&raw mut (*this).second, __u2);
    }
}

impl pair_f9ca {
    #[inline]
    pub unsafe fn new_7c76(__u1: *const tuple_bool, __u2: *const tuple_bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a1e7 {
    #[inline]
    pub unsafe fn new_863e(__u1: *const tuple_i8, __u2: *const tuple_i8) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_8310 {
    #[inline]
    pub unsafe fn new_21a9(__u1: *const tuple_const_i8_ptr_i32, __u2: *const tuple_const_i8_ptr_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9fd5 {
    #[inline]
    pub unsafe fn new_fa76(__u1: *const tuple_f64, __u2: *const tuple_f64) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f99f {
    #[inline]
    pub unsafe fn new_40cb(__u1: *const tuple_CopyableAny_7dda, __u2: *const tuple_CopyableAny_7dda) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e400 {
    #[inline]
    pub unsafe fn new_599b(__u1: *const tuple_CopyableAny_aefe, __u2: *const tuple_CopyableAny_aefe) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_cdce {
    #[inline]
    pub unsafe fn new_cf6b(
        __u1: *const tuple_CopyableAny_CopyableAny,
        __u2: *const tuple_CopyableAny_CopyableAny,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0f44 {
    #[inline]
    pub unsafe fn new_f8b6(__u1: *const tuple_CopyableAny, __u2: *const tuple_CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e0f7 {
    #[inline]
    pub unsafe fn new_abd5(__u1: *const tuple_b38f, __u2: *const tuple_b38f) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a8a0 {
    #[inline]
    pub unsafe fn new_0e97(__u1: *const tuple_1705, __u2: *const tuple_1705) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_31c9 {
    #[inline]
    pub unsafe fn new_1a8f(__u1: *const tuple_c20e, __u2: *const tuple_c20e) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_24db {
    #[inline]
    pub unsafe fn new_68b7(__u1: *const tuple_5abf, __u2: *const tuple_5abf) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c416 {
    #[inline]
    pub unsafe fn new_a1af(__u1: *const tuple_8723, __u2: *const tuple_8723) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c866 {
    #[inline]
    pub unsafe fn new_c813(__u1: *const tuple_59c5, __u2: *const tuple_59c5) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ba38 {
    #[inline]
    pub unsafe fn new_2d45(__u1: *const tuple_cefd, __u2: *const tuple_cefd) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_dc10 {
    #[inline]
    pub unsafe fn new_9d21(__u1: *const tuple_225c, __u2: *const tuple_225c) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_733c {
    #[inline]
    pub unsafe fn new_b147(__u1: *const tuple_292b, __u2: *const tuple_292b) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d7c1 {
    #[inline]
    pub unsafe fn new_59b1(
        __u1: *const tuple_ElementOfImplCorpusType_u8,
        __u2: *const tuple_ElementOfImplCorpusType_u8,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_24b0 {
    #[inline]
    pub unsafe fn new_0ddb(
        __u1: *const tuple_ElementOfImplCorpusType,
        __u2: *const tuple_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_394c {
    #[inline]
    pub unsafe fn new_fb89(
        __u1: *const tuple_ASTNode_CopyableAny_CopyableAny,
        __u2: *const tuple_ASTNode_CopyableAny_CopyableAny,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d62f {
    #[inline]
    pub unsafe fn new_ccde(__u1: *const tuple_i32_i32_tuple_i32, __u2: *const tuple_i32_i32_tuple_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5717 {
    #[inline]
    pub unsafe fn new_ab73(
        __u1: *const tuple_i32_i32_vector_u8_bool,
        __u2: *const tuple_i32_i32_vector_u8_bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b0d2 {
    #[inline]
    pub unsafe fn new_7932(__u1: *const tuple_i32_i32_vector_u8, __u2: *const tuple_i32_i32_vector_u8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c841 {
    #[inline]
    pub unsafe fn new_1600(__u1: *const tuple_i32, __u2: *const tuple_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d0f1 {
    #[inline]
    pub unsafe fn new_ab8c(__u1: *const tuple_array_i32_4, __u2: *const tuple_array_i32_4) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0efc {
    #[inline]
    pub unsafe fn new_238a(__u1: *const tuple_list_CopyableAny, __u2: *const tuple_list_CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e729 {
    #[inline]
    pub unsafe fn new_1610(__u1: *const tuple_list_i32_list_i32, __u2: *const tuple_list_i32_list_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fe0d {
    #[inline]
    pub unsafe fn new_52f2(__u1: *const tuple_fff1, __u2: *const tuple_fff1) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7185 {
    #[inline]
    pub unsafe fn new_e365(
        __u1: *const tuple_list_tuple_string_CopyableAny,
        __u2: *const tuple_list_tuple_string_CopyableAny,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c9d5 {
    #[inline]
    pub unsafe fn new_f6a6(__u1: *const tuple_4b37, __u2: *const tuple_4b37) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b5fd {
    #[inline]
    pub unsafe fn new_dc0e(__u1: *const tuple_7018, __u2: *const tuple_7018) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f825 {
    #[inline]
    pub unsafe fn new_f112(__u1: *const tuple_a178, __u2: *const tuple_a178) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0ef1 {
    #[inline]
    pub unsafe fn new_fa2c(__u1: *const tuple_5bd2, __u2: *const tuple_5bd2) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_eafd {
    #[inline]
    pub unsafe fn new_df35(__u1: *const tuple_44cc, __u2: *const tuple_44cc) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d620 {
    #[inline]
    pub unsafe fn new_9207(__u1: *const tuple_string_CopyableAny, __u2: *const tuple_string_CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_db5d {
    #[inline]
    pub unsafe fn new_1aa8(__u1: *const tuple_string_string, __u2: *const tuple_string_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5f55 {
    #[inline]
    pub unsafe fn new_1d68(__u1: *const tuple_string, __u2: *const tuple_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8ab4 {
    #[inline]
    pub unsafe fn new_b5cb(__u1: *const tuple_8356, __u2: *const tuple_8356) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_09f0 {
    #[inline]
    pub unsafe fn new_a437(__u1: *const tuple_tuple_CopyableAny, __u2: *const tuple_tuple_CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_426e {
    #[inline]
    pub unsafe fn new_b66f(
        __u1: *const tuple_tuple_ElementOfImplCorpusType,
        __u2: *const tuple_tuple_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5f73 {
    #[inline]
    pub unsafe fn new_10d2(__u1: *const tuple_59d1, __u2: *const tuple_59d1) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a128 {
    #[inline]
    pub unsafe fn new_a4e2(__u1: *const tuple_07ea, __u2: *const tuple_07ea) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4215 {
    #[inline]
    pub unsafe fn new_77d2(__u1: *const tuple_e895, __u2: *const tuple_e895) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c97d {
    #[inline]
    pub unsafe fn new_9ac6(__u1: *const tuple_7caf, __u2: *const tuple_7caf) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e84f {
    #[inline]
    pub unsafe fn new_54a3(__u1: *const tuple_8365, __u2: *const tuple_8365) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5b60 {
    #[inline]
    pub unsafe fn new_fcd6(__u1: *const tuple_d73d, __u2: *const tuple_d73d) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d553 {
    #[inline]
    pub unsafe fn new_81b2(__u1: *const tuple_f893, __u2: *const tuple_f893) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a1ac {
    #[inline]
    pub unsafe fn new_7a8e(__u1: *const tuple_variant_Flag_Flag, __u2: *const tuple_variant_Flag_Flag) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_22bc {
    #[inline]
    pub unsafe fn new_b466(__u1: *const tuple_vector_i32_i32, __u2: *const tuple_vector_i32_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8436 {
    #[inline]
    pub unsafe fn new_106c(
        __u1: *const tuple_u8_ElementOfImplCorpusType,
        __u2: *const tuple_u8_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0152 {
    #[inline]
    pub unsafe fn new_cf85(__u1: *const tuple_u32, __u2: *const tuple_u32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2f0d {
    #[inline]
    pub unsafe fn new_0ecc(
        __u1: *const variant_i8_ElementOfImplCorpusType,
        __u2: *const variant_i8_ElementOfImplCorpusType,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_559b {
    #[inline]
    pub unsafe fn new_9fa5(__u1: *const variant_CopyableAny_dc04, __u2: *const variant_CopyableAny_dc04) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_054d {
    #[inline]
    pub unsafe fn new_a6c1(__u1: *const variant_CopyableAny_f486, __u2: *const variant_CopyableAny_f486) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3e38 {
    #[inline]
    pub unsafe fn new_96c5(__u1: *const variant_ede0, __u2: *const variant_ede0) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f31a {
    #[inline]
    pub unsafe fn new_7e0b(
        __u1: *const variant_ElementOfImplCorpusType_i32,
        __u2: *const variant_ElementOfImplCorpusType_i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2ae1 {
    #[inline]
    pub unsafe fn new_c967(__u1: *const variant_d3fa, __u2: *const variant_d3fa) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b58f {
    #[inline]
    pub unsafe fn new_3f12(__u1: *const variant_e1d0, __u2: *const variant_e1d0) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6d69 {
    #[inline]
    pub unsafe fn new_6022(
        __u1: *const variant_ElementOfImplCorpusType_u32,
        __u2: *const variant_ElementOfImplCorpusType_u32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_29db {
    #[inline]
    pub unsafe fn new_3d15(__u1: *const variant_09ab, __u2: *const variant_09ab) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3479 {
    #[inline]
    pub unsafe fn new_7c48(__u1: *const variant_00fe, __u2: *const variant_00fe) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_12d1 {
    #[inline]
    pub unsafe fn new_648e(__u1: *const variant_37e9, __u2: *const variant_37e9) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_031c {
    #[inline]
    pub unsafe fn new_744d(__u1: *const variant_1f78, __u2: *const variant_1f78) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_825f {
    #[inline]
    pub unsafe fn new_45b9(__u1: *const variant_Flag_Flag, __u2: *const variant_Flag_Flag) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_248d {
    #[inline]
    pub unsafe fn new_cede(__u1: *const vector_Edge, __u2: *const vector_Edge) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ca0c {
    #[inline]
    pub unsafe fn new_1c22(__u1: *const vector_i32, __u2: *const vector_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d273 {
    #[inline]
    pub unsafe fn new_bd8c(__u1: *const vector_string, __u2: *const vector_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_862c {
    #[inline]
    pub unsafe fn new_5c60(__u1: *const Matcher_Node_ptr, __u2: *const Matcher_Node_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_usize_i32 {
    #[inline]
    pub unsafe fn new_usize_ref_i32_0(__u1: usize, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_usize_string {
    #[inline]
    pub unsafe fn ctor_usize_ref_string_ref_0(this: *mut Self, __u1: usize, __u2: *mut string) {
        (*this).first = __u1;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_const_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn ctor_usize_ref_MoveOnlyType_usize_0(this: *mut Self, __u1: usize, __u2: *mut MoveOnlyType_usize) {
        (*this).first = __u1;
        MoveOnlyType_usize::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_f801 {
    #[inline]
    pub unsafe fn new_4f30(__u1: *const DefaultExportKind, __u2: *const DefaultExportKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8272 {
    #[inline]
    pub unsafe fn new_0df4(__u1: *const DriverActionKind, __u2: *const DriverActionKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_35ef {
    #[inline]
    pub unsafe fn new_4f15(__u1: *const EdgeKind, __u2: *const EdgeKind) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_OpKind_ptr_ef14 {
    #[inline]
    pub unsafe fn new_const_OpKind_ptr_aaab(__u1: *const OpKind, __u2: *const OpKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5fbb {
    #[inline]
    pub unsafe fn new_c74a(__u1: *const SyntheticModuleKind, __u2: *const SyntheticModuleKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0565 {
    #[inline]
    pub unsafe fn new_3c19(__u1: *const ThenSettleKind, __u2: *const ThenSettleKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_44bc {
    #[inline]
    pub unsafe fn new_6ac1(__u1: *const WrapperKind, __u2: *const WrapperKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_CrashKeyId_string {
    #[inline]
    pub unsafe fn ctor_CrashKeyId_ref_string_ref_0(this: *mut Self, __u1: CrashKeyId, __u2: *const string) {
        (*this).first = __u1;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn new_UseCounterFeature_i32_0(__u1: Isolate_UseCounterFeature, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a90b {
    #[inline]
    pub unsafe fn new_92d3(__u1: *const Local_String_, __u2: *const Local_String_) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Chunk_ptr_const_Chunk_ptr {
    #[inline]
    pub unsafe fn new_const_Chunk_ptr_5dda(
        __u1: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
        __u2: *const ScriptCompiler_FlexibleExternalSourceStream_Chunk,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c79b {
    #[inline]
    pub unsafe fn new_b292(__u1: *const NonTrivial_i32, __u2: *const NonTrivial_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8e02 {
    #[inline]
    pub unsafe fn new_d800(__u1: *const SharedFlag, __u2: *const SharedFlag) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ca3b {
    #[inline]
    pub unsafe fn new_be46(__u1: *const ScopeIterator_ScopeType, __u2: *const ScopeIterator_ScopeType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d409 {
    #[inline]
    pub unsafe fn new_d991(
        __u1: *const InnerPointerResolutionTest_ObjectRequest,
        __u2: *const InnerPointerResolutionTest_ObjectRequest,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b5a5 {
    #[inline]
    pub unsafe fn new_6149(__u1: *const SnapshotScopeId, __u2: *const SnapshotScopeId) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7fba {
    #[inline]
    pub unsafe fn new_9605(__u1: SnapshotScopeId, __u2: *mut SnapshotSourceScopeData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_859a {
    #[inline]
    pub unsafe fn new_2870(__u1: *const FlagAndName, __u2: *const FlagAndName) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d53f {
    #[inline]
    pub unsafe fn new_0fcb(__u1: *const Handle_JSArray, __u2: *const Handle_JSArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn new_MachineRepresentation_i32_ref_0(__u1: MachineRepresentation, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_362a {
    #[inline]
    pub unsafe fn new_26e5(__u1: MachineRepresentation, __u2: *mut vector_AllocatedOperand) -> Self {
        Self { first: __u1, second: vector_AllocatedOperand::new_vector_AllocatedOperand_ref(__u2) }
    }
}

impl pair_0841 {
    #[inline]
    pub unsafe fn new_6253(__u1: MachineRepresentation, __u2: *mut vector_ConstantOperand) -> Self {
        Self { first: __u1, second: vector_ConstantOperand::new_vector_ConstantOperand_ref(__u2) }
    }
}

impl pair_ba0e {
    #[inline]
    pub unsafe fn new_72e1(__u1: *const MicrotaskQueueTestConfig, __u2: *const MicrotaskQueueTestConfig) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7d7a {
    #[inline]
    pub unsafe fn new_4816(__u1: *const NumberFormatSpan, __u2: *const NumberFormatSpan) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d8d1 {
    #[inline]
    pub unsafe fn new_6ee2(__u1: *const Runtime_FunctionId, __u2: *const Runtime_FunctionId) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fe42 {
    #[inline]
    pub unsafe fn new_9378(__u1: *const Tagged_Object, __u2: *const Tagged_Object) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_543b {
    #[inline]
    pub unsafe fn new_1567(__u1: *const ParameterType, __u2: *const ParameterType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_90ce {
    #[inline]
    pub unsafe fn new_803b(__u1: *const AllocatedOperand, __u2: *const AllocatedOperand) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_27a2 {
    #[inline]
    pub unsafe fn new_6f68(__u1: *const ConstantOperand, __u2: *const ConstantOperand) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4998 {
    #[inline]
    pub unsafe fn new_5155(__u1: *const ElementAccess, __u2: *const ElementAccess) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a0fd {
    #[inline]
    pub unsafe fn new_876a(__u1: *const InstructionOperand, __u2: *const InstructionOperand) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2fa9 {
    #[inline]
    pub unsafe fn new_d36d(__u1: *const WriteBarrierKind, __u2: *const WriteBarrierKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1066 {
    #[inline]
    pub unsafe fn new_98b0(__u1: *const SharedOperator, __u2: *const SharedOperator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_649c {
    #[inline]
    pub unsafe fn new_13ff(
        __u1: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __u2: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fa0c {
    #[inline]
    pub unsafe fn new_eac0(__u1: *const PureOperator, __u2: *const PureOperator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0559 {
    #[inline]
    pub unsafe fn new_892e(__u1: *const BinaryOperation, __u2: *const BinaryOperation) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_635f {
    #[inline]
    pub unsafe fn new_82d4(__u1: *const LoadWithToInt64Extension, __u2: *const LoadWithToInt64Extension) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9900 {
    #[inline]
    pub unsafe fn new_f486(__u1: *const MachInst2, __u2: *const MachInst2) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_893b {
    #[inline]
    pub unsafe fn new_fcd8(__u1: *const MemoryAccess, __u2: *const MemoryAccess) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4133 {
    #[inline]
    pub unsafe fn new_48cd(__u1: *const AddOrSub128, __u2: *const AddOrSub128) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bc1a {
    #[inline]
    pub unsafe fn new_e329(__u1: *const ArchShuffle, __u2: *const ArchShuffle) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_53b7 {
    #[inline]
    pub unsafe fn new_5376(__u1: *const BoundedLoop, __u2: *const BoundedLoop) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b536 {
    #[inline]
    pub unsafe fn new_0a8d(__u1: *const BoundedPartialLoop, __u2: *const BoundedPartialLoop) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b44c {
    #[inline]
    pub unsafe fn new_f24e(__u1: *const Float32Type, __u2: *const Float32Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_581e {
    #[inline]
    pub unsafe fn new_c0f9(__u1: *const Float64Type, __u2: *const Float64Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c2e2 {
    #[inline]
    pub unsafe fn new_94c7(__u1: *const OverflowBinopOp, __u2: *const OverflowBinopOp) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1781 {
    #[inline]
    pub unsafe fn new_7210(__u1: *const ShuffleWithZeroInput, __u2: *const ShuffleWithZeroInput) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_62fb {
    #[inline]
    pub unsafe fn new_2233(__u1: *const SwizzleConstants, __u2: *const SwizzleConstants) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9fb8 {
    #[inline]
    pub unsafe fn new_9650(__u1: *const Word32Type, __u2: *const Word32Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f11b {
    #[inline]
    pub unsafe fn new_a5fe(__u1: *const Word64Type, __u2: *const Word64Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2b0d {
    #[inline]
    pub unsafe fn new_4b21(__u1: *const TestCaseData, __u2: *const TestCaseData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Flag_ptr_const_Flag_ptr {
    #[inline]
    pub unsafe fn new_const_Flag_ptr_const_Flag_ptr_0(__u1: *const Flag, __u2: *const Flag) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a559 {
    #[inline]
    pub unsafe fn new_a43b(__u1: *const BreakHandler_BreakPoint, __u2: *const BreakHandler_BreakPoint) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_32a6 {
    #[inline]
    pub unsafe fn new_bea7(
        __u1: *const CollectValuesBreakHandler_BreakpointValues,
        __u2: *const CollectValuesBreakHandler_BreakpointValues,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ec61 {
    #[inline]
    pub unsafe fn new_19e8(__u1: *const DebugSideTableEntry, __u2: *const DebugSideTableEntry) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e519 {
    #[inline]
    pub unsafe fn new_e302(__u1: *const AddressType, __u2: *const AddressType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1789 {
    #[inline]
    pub unsafe fn new_c026(__u1: *const CompileType, __u2: *const CompileType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Value_ptr_const_Value_ptr_13d62 {
    #[inline]
    pub unsafe fn new_const_Value_ptr_e7a9(
        __u1: *const DebugSideTable_Entry_Value,
        __u2: *const DebugSideTable_Entry_Value,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5c1f {
    #[inline]
    pub unsafe fn new_1ade(__u1: *const FuzzExtMulPairwiseTree, __u2: *const FuzzExtMulPairwiseTree) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1c5f {
    #[inline]
    pub unsafe fn new_3eaf(__u1: *const GenericKind, __u2: *const GenericKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2650 {
    #[inline]
    pub unsafe fn new_52fc(__u1: *const Nullability, __u2: *const Nullability) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7793 {
    #[inline]
    pub unsafe fn new_e18c(__u1: *const TrapHandlerStyle, __u2: *const TrapHandlerStyle) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d40d {
    #[inline]
    pub unsafe fn new_5353(__u1: *const WasmCodeRange, __u2: *const WasmCodeRange) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_996e {
    #[inline]
    pub unsafe fn new_14c7(__u1: *const WasmOpcode, __u2: *const WasmOpcode) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4bbf {
    #[inline]
    pub unsafe fn new_4ad6(__u1: *const WasmValue, __u2: *const WasmValue) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6020 {
    #[inline]
    pub unsafe fn new_e90b(__u1: *const FieldType, __u2: *const FieldType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_047b {
    #[inline]
    pub unsafe fn new_33fc(__u1: *const RecursionGroup, __u2: *const RecursionGroup) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0d6c {
    #[inline]
    pub unsafe fn new_8fd2(__u1: *const SubType, __u2: *const SubType) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c1e0 {
    #[inline]
    pub unsafe fn new_b07e(__u1: *const ValType, __u2: *const ValType) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_HeapObjectHeader_ptr_bool {
    #[inline]
    pub unsafe fn new_HeapObjectHeader_ptr_ref_bool_0(__u1: *mut HeapObjectHeader, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f64_usize {
    #[inline]
    pub unsafe fn new_f64_i32_0(__u1: f64, __u2: i32) -> Self { Self { first: __u1, second: __u2 as usize } }
}

impl pair_CopyableAny_ptr_CopyableAny_ptr {
    #[inline]
    pub unsafe fn new_CopyableAny_ptr_94af(__u1: *mut CopyableAny, __u2: *mut CopyableAny) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_DictionaryEntry_string_ptr_bool {
    #[inline]
    pub unsafe fn new_c1be(__u1: *mut DictionaryEntry_string, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_70d3(__u1: *mut DictionaryEntry_string, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_5aed {
    #[inline]
    pub unsafe fn new_7d1f(__u1: *mut DictionaryEntry_string, __u2: *mut DictionaryEntry_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1e18 {
    #[inline]
    pub unsafe fn new_ccb2(__u1: *mut DictionaryEntry_vector_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_d3c7(__u1: *mut DictionaryEntry_vector_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6313 {
    #[inline]
    pub unsafe fn new_13c2(__u1: *mut DictionaryEntry_vector_i32, __u2: *mut DictionaryEntry_vector_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1fdf {
    #[inline]
    pub unsafe fn new_ea9d(__u1: *mut DictionaryEntry_vector_u8, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_c4d1(__u1: *mut DictionaryEntry_vector_u8, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c465 {
    #[inline]
    pub unsafe fn new_4483(__u1: *mut DictionaryEntry_vector_u8, __u2: *mut DictionaryEntry_vector_u8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_601e {
    #[inline]
    pub unsafe fn new_46cc(__u1: *mut DictionaryEntry_vector_u16, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_2a8a(__u1: *mut DictionaryEntry_vector_u16, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7bf1 {
    #[inline]
    pub unsafe fn new_e020(__u1: *mut DictionaryEntry_vector_u16, __u2: *mut DictionaryEntry_vector_u16) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_FuzzTest_ptr_ptr_e633 {
    #[inline]
    pub unsafe fn new_FuzzTest_ptr_ptr_3c54(__u1: *mut *mut FuzzTest, __u2: *mut *mut FuzzTest) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Input_ptr_ptr_Input_ptr_ptr {
    #[inline]
    pub unsafe fn new_Input_ptr_ptr_Input_ptr_ptr_0(
        __u1: *mut *mut FuzzTestFuzzerImpl_Input,
        __u2: *mut *mut FuzzTestFuzzerImpl_Input,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Edge_ptr_Edge_ptr {
    #[inline]
    pub unsafe fn new_Edge_ptr_Edge_ptr_0(__u1: *mut RegexpDFA_Edge, __u2: *mut RegexpDFA_Edge) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_StateTransition_ptr_bool {
    #[inline]
    pub unsafe fn new_3363(__u1: *mut RegexpDFA_State_StateTransition, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ASTNode_ptr_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_ASTNode_ptr_ASTNode_ptr_0(__u1: *mut ASTNode, __u2: *mut ASTNode) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_d3a69 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_a5b87 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_4c677 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_54fa1 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_cabd9 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_cfd65 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_i32_Lambda_ptr_5a888 {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(
        __u1: i32,
        __u2: *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_90839(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_1c48c(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i32_isize {
    #[inline]
    pub unsafe fn new_i32_ref_isize_ref_0(__u1: i32, __u2: isize) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_i32_ref_isize_0(__u1: i32, __u2: isize) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_i32_isize_0(__u1: i32, __u2: isize) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_i32_Constant {
    #[inline]
    pub unsafe fn new_i32_ref_Constant_0(__u1: i32, __u2: Constant) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_raw_view_ptr_raw_view_ptr {
    #[inline]
    pub unsafe fn new_raw_view_ptr_raw_view_ptr_0(
        __u1: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        __u2: *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9609 {
    #[inline]
    pub unsafe fn new_2335(__u1: *mut *mut *mut DFA_State, __u2: *mut *mut *mut DFA_State) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_State_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_State_ptr_ptr_ref_bool_0(__u1: *mut *mut DFA_State, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_State_ptr_ptr_bool_0(__u1: *mut *mut DFA_State, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_State_ptr_i32 {
    #[inline]
    pub unsafe fn __Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_f0720(
        __u1: *mut DFA_State,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_63770(
        __u1: *mut DFA_State,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_State_ptr_i32 {
    #[inline]
    pub unsafe fn __Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_96d8d(
        __u1: *mut DFA_State,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_c12bd(
        __u1: *mut DFA_State,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Thread_ptr_ptr_Thread_ptr_ptr {
    #[inline]
    pub unsafe fn new_Thread_ptr_ptr_Thread_ptr_ptr_0(__u1: *mut *mut NFA_Thread, __u2: *mut *mut NFA_Thread) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Prefilter_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_Prefilter_ptr_ptr_ref_bool_0(__u1: *mut *mut Prefilter, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Prefilter_ptr_ptr_bool_0(__u1: *mut *mut Prefilter, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new_Regexp_ptr_i32_0(__u1: *mut Regexp, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_Regexp_ptr_i32 {
    #[inline]
    pub unsafe fn new_Regexp_ptr_i32_0(__u1: *mut Regexp, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_IndexValue_ptr_bool {
    #[inline]
    pub unsafe fn new_IndexValue_ptr_ref_bool_ref_0(__u1: *mut SparseArray_i32_IndexValue, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_IndexValue_ptr_IndexValue_ptr_96169 {
    #[inline]
    pub unsafe fn new_IndexValue_ptr_IndexValue_ptr_0(
        __u1: *mut SparseArray_i32_IndexValue,
        __u2: *mut SparseArray_i32_IndexValue,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_IndexValue_ptr_IndexValue_ptr_32cb6 {
    #[inline]
    pub unsafe fn new_IndexValue_ptr_IndexValue_ptr_0(
        __u1: *mut SparseArray_Thread_ptr_IndexValue,
        __u2: *mut SparseArray_Thread_ptr_IndexValue,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_011c {
    #[inline]
    pub unsafe fn new_1e7e(__u1: *mut *mut WalkState_bool, __u2: *mut *mut WalkState_bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e47c {
    #[inline]
    pub unsafe fn new_f20b(__u1: *mut *mut WalkState_i32, __u2: *mut *mut WalkState_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_af27 {
    #[inline]
    pub unsafe fn new_d518(__u1: *mut *mut WalkState_Frag, __u2: *mut *mut WalkState_Frag) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7e6b {
    #[inline]
    pub unsafe fn new_503c(__u1: *mut *mut WalkState_Info_ptr, __u2: *mut *mut WalkState_Info_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fed0 {
    #[inline]
    pub unsafe fn new_6ee0(__u1: *mut *mut WalkState_Regexp_ptr, __u2: *mut *mut WalkState_Regexp_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn new_i16_ptr_i16_ptr_0(__u1: *mut i16, __u2: *mut i16) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6e40 {
    #[inline]
    pub unsafe fn new_0a5a(__u1: __bit_iterator_vector_bool_1, __u2: __bit_iterator_vector_bool_1) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4c66 {
    #[inline]
    pub unsafe fn new_5239(__u1: __hash_iterator_41bc, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_50ce {
    #[inline]
    pub unsafe fn new_f241(__u1: __hash_iterator_83a0, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_35fc {
    #[inline]
    pub unsafe fn new_040d(__u1: __hash_iterator_8302, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_b786 {
    #[inline]
    pub unsafe fn new_e1bf(__u1: __hash_iterator_17f6, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d049 {
    #[inline]
    pub unsafe fn new_e245(__u1: __hash_iterator_0631, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_0754 {
    #[inline]
    pub unsafe fn new_1551(__u1: __hash_iterator_fa54, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_229f {
    #[inline]
    pub unsafe fn new_2c82(__u1: __hash_iterator_677f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_7ff3 {
    #[inline]
    pub unsafe fn new_d2a3(__u1: __hash_iterator_25b4, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_56a3 {
    #[inline]
    pub unsafe fn new_d6c8(__u1: __hash_iterator_18ce, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6492 {
    #[inline]
    pub unsafe fn new_796e(__u1: __hash_iterator_4dd6, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6851 {
    #[inline]
    pub unsafe fn new_7f55(__u1: __hash_iterator_9625, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_dbf7 {
    #[inline]
    pub unsafe fn new_2a48(__u1: __hash_iterator_2bb7, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_88e2 {
    #[inline]
    pub unsafe fn new_4a8f(__u1: __hash_iterator_c526, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2ca4 {
    #[inline]
    pub unsafe fn new_d459(__u1: __tree_const_iterator_ff28, __u2: __tree_const_iterator_ff28) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_83a4 {
    #[inline]
    pub unsafe fn new_5b07(__u1: __tree_iterator_c95c, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_17d8 {
    #[inline]
    pub unsafe fn new_4c7d(__u1: __tree_iterator_669c, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_58df {
    #[inline]
    pub unsafe fn new_d3ec(__u1: __tree_iterator_fc4b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_5888 {
    #[inline]
    pub unsafe fn new_0e8b(__u1: __tree_iterator_BasePage_ptr_5387, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9dbd {
    #[inline]
    pub unsafe fn new_c277(__u1: __tree_iterator_f64_cf1f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_fc8c {
    #[inline]
    pub unsafe fn new_a73f(__u1: __tree_iterator_f32_0d29, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_35f9 {
    #[inline]
    pub unsafe fn new_1689(__u1: __tree_iterator_i64_2685, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_7248 {
    #[inline]
    pub unsafe fn new_83a7(__u1: __tree_iterator_isize_eb40, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_8e9a {
    #[inline]
    pub unsafe fn new_22a9(__u1: __tree_iterator_RuneRange_33a8, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bae7 {
    #[inline]
    pub unsafe fn new_9502(__u1: __tree_iterator_i16_fd76, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4865 {
    #[inline]
    pub unsafe fn new_1b6c(__u1: __tree_iterator_i8_f7c6, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4589 {
    #[inline]
    pub unsafe fn new_19d2(__u1: __tree_iterator_f4c3, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e23f {
    #[inline]
    pub unsafe fn new_2265(__u1: __tree_iterator_5447, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_562a {
    #[inline]
    pub unsafe fn new_c979(__u1: __tree_iterator_94fa, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d4c4 {
    #[inline]
    pub unsafe fn new_a0ff(__u1: __tree_iterator_e4d2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d6c9 {
    #[inline]
    pub unsafe fn new_357c(__u1: __tree_iterator_00d9, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4d57 {
    #[inline]
    pub unsafe fn new_7d22(__u1: __tree_iterator_5292, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6bc6 {
    #[inline]
    pub unsafe fn new_9500(__u1: __tree_iterator_5040, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c9ff {
    #[inline]
    pub unsafe fn new_86b1(__u1: __tree_iterator_a5d0, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e928 {
    #[inline]
    pub unsafe fn new_a65a(__u1: __tree_iterator_7924, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_693d {
    #[inline]
    pub unsafe fn new_5c13(__u1: __tree_iterator_9bf2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_20da {
    #[inline]
    pub unsafe fn new_a4ad(__u1: __tree_iterator_03f3, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2a40 {
    #[inline]
    pub unsafe fn new_c161(__u1: __tree_iterator_1821, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_715f {
    #[inline]
    pub unsafe fn new_40d1(__u1: __tree_iterator_1ae8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_39a9 {
    #[inline]
    pub unsafe fn new_f120(__u1: __tree_iterator_5d76, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_7709 {
    #[inline]
    pub unsafe fn new_004e(__u1: __tree_iterator_ae44, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d47a {
    #[inline]
    pub unsafe fn new_5f51(__u1: __tree_iterator_dbbf, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_8b38 {
    #[inline]
    pub unsafe fn new_d0cb(__u1: __tree_iterator_a877, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d25f {
    #[inline]
    pub unsafe fn new_1d3c(__u1: __tree_iterator_b035, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_9a0b {
    #[inline]
    pub unsafe fn new_d55e(__u1: __tree_iterator_35ef, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_91cd {
    #[inline]
    pub unsafe fn new_6083(__u1: __tree_iterator_b2cb, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1d2b {
    #[inline]
    pub unsafe fn new_e975(__u1: __tree_iterator_42c5, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_adc8 {
    #[inline]
    pub unsafe fn new_eb39(__u1: __tree_iterator_33c5, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d9e5 {
    #[inline]
    pub unsafe fn new_19c1(__u1: __tree_iterator_u8_07f8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1b60 {
    #[inline]
    pub unsafe fn new_aa2a(__u1: __tree_iterator_u64_778a, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_64f5 {
    #[inline]
    pub unsafe fn new_a0b5(__u1: __tree_iterator_u16_63a2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1af8 {
    #[inline]
    pub unsafe fn new_54df(__u1: __tree_iterator_NormalPage_ptr_4177, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_120e {
    #[inline]
    pub unsafe fn new_de11(__u1: __tree_iterator_Tagged_Smi_4960, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_eff8 {
    #[inline]
    pub unsafe fn new_4fc9(__u1: __tree_iterator_Node_ptr_4aab, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_afad {
    #[inline]
    pub unsafe fn new_427d(__u1: __wrap_iter_i8_ptr, __u2: __wrap_iter_i8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_9f19(__u1: __wrap_iter_i8_ptr, __u2: __wrap_iter_i8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_dae1 {
    #[inline]
    pub unsafe fn new_3faf(__u1: __wrap_iter_const_i32_ptr, __u2: __wrap_iter_const_i32_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_7c25(__u1: __wrap_iter_const_i32_ptr, __u2: __wrap_iter_const_i32_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8ac1 {
    #[inline]
    pub unsafe fn new_169a(__u1: __wrap_iter_const_u8_ptr, __u2: __wrap_iter_const_u8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_150e(__u1: __wrap_iter_const_u8_ptr, __u2: __wrap_iter_const_u8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e701 {
    #[inline]
    pub unsafe fn new_a0e5(
        __u1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
        __u2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_df43(
        __u1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
        __u2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_644b {
    #[inline]
    pub unsafe fn new_600d(__u1: __wrap_iter_pair_usize_i32_ptr, __u2: __wrap_iter_pair_usize_i32_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_1702(__u1: __wrap_iter_pair_usize_i32_ptr, __u2: __wrap_iter_pair_usize_i32_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a803 {
    #[inline]
    pub unsafe fn new_6d36(__u1: __wrap_iter_string_ptr, __u2: __wrap_iter_string_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e85d {
    #[inline]
    pub unsafe fn new_1fa1(__u1: __wrap_iter_u8_ptr, __u2: __wrap_iter_u8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_2a88(__u1: __wrap_iter_u8_ptr, __u2: __wrap_iter_u8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_pair_i32_i32_ptr_bool {
    #[inline]
    pub unsafe fn new_pair_i32_i32_ptr_ref_bool_0(__u1: *mut pair_i32_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_pair_i32_i32_ptr_bool_0(__u1: *mut pair_i32_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_pair_i32_MockNodeInfo_ptr_bool {
    #[inline]
    pub unsafe fn new_9190(__u1: *mut pair_i32_MockNodeInfo, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_pair_i32_MockNodeInfo_ptr_bool_0(__u1: *mut pair_i32_MockNodeInfo, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2f46 {
    #[inline]
    pub unsafe fn new_ff3e(__u1: *mut pair_i32_KnaMap_i32_i32_4, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_1925(__u1: *mut pair_i32_KnaMap_i32_i32_4, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_pair_string_Regexp_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_8d51(__u1: *mut pair_string_Regexp_ptr, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_666a {
    #[inline]
    pub unsafe fn new_8311(__u1: *mut pair_u32_MockAvailableExpression, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_370b(__u1: *mut pair_u32_MockAvailableExpression, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_830f {
    #[inline]
    pub unsafe fn new_3914(__u1: *mut pair_usize_i32, __u2: *mut pair_usize_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4e19 {
    #[inline]
    pub unsafe fn new_8e6a(
        __u1: reverse_iterator_pair_usize_i32_ptr,
        __u2: reverse_iterator_pair_usize_i32_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_span_const_u8_9d38 {
    #[inline]
    pub unsafe fn new_span_const_u8_87da(__u1: span_const_u8, __u2: *mut unique_ptr_TestObject) -> Self {
        Self { first: __u1, second: unique_ptr_TestObject::new(__u2) }
    }
}

impl pair_string_ptr_bool {
    #[inline]
    pub unsafe fn new_string_ptr_ref_bool_0(__u1: *mut string, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_string_ptr_bool_0(__u1: *mut string, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_string_Value {
    #[inline]
    pub unsafe fn ctor_string_Value_0(this: *mut Self, __u1: *mut string, __u2: *mut Value) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, __u2);
    }
}

impl pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn ctor_string_Regexp_ptr_ref_0(this: *mut Self, __u1: *mut string, __u2: *mut *mut Regexp) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_5c58d(
        this: *mut Self,
        __u1: *const [i8; 12],
        __u2: *const [i8; 13],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_4965e(
        this: *mut Self,
        __u1: *const [i8; 14],
        __u2: *const [i8; 14],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_150c2(
        this: *mut Self,
        __u1: *const [i8; 23],
        __u2: *const [i8; 5],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_67ed7(
        this: *mut Self,
        __u1: *const [i8; 23],
        __u2: *const [i8; 7],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_12acd(
        this: *mut Self,
        __u1: *const [i8; 25],
        __u2: *const [i8; 32],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_c9b50(
        this: *mut Self,
        __u1: *const [i8; 26],
        __u2: *const [i8; 7],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_const_i8_ptr_0_i8_array_ref_i8_ptr_ref_155_9daad(
        this: *mut Self,
        __u1: *const [i8; 35],
        __u2: *mut *const i8,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, *__u2, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_const_i8_ptr_0_i8_array_ref_i8_ptr_ref_155_96942(
        this: *mut Self,
        __u1: *const [i8; 38],
        __u2: *mut *const i8,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, *__u2, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_73662(
        this: *mut Self,
        __u1: *const [i8; 45],
        __u2: *const [i8; 48],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_65eaf(
        this: *mut Self,
        __u1: *const [i8; 5],
        __u2: *const [i8; 5],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }
}

impl pair_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_52d42(
        this: *mut Self,
        __u1: *const [i8; 21],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_4b049(
        this: *mut Self,
        __u1: *const [i8; 27],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_793ec(
        this: *mut Self,
        __u1: *const [i8; 28],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_08d40(
        this: *mut Self,
        __u1: *const [i8; 32],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_2a4b7(
        this: *mut Self,
        __u1: *const [i8; 35],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_usize_ref_0_i8_array_ref_usize_ref_155_41e91(
        this: *mut Self,
        __u1: *const [i8; 38],
        __u2: *mut usize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }
}

impl pair_string_ByteSize {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_16844(
        this: *mut Self,
        __u1: *const [i8; 21],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_26675(
        this: *mut Self,
        __u1: *const [i8; 22],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_219ee(
        this: *mut Self,
        __u1: *const [i8; 23],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_1bb2c(
        this: *mut Self,
        __u1: *const [i8; 25],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_30cb5(
        this: *mut Self,
        __u1: *const [i8; 26],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_dd5cb(
        this: *mut Self,
        __u1: *const [i8; 27],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_4305f(
        this: *mut Self,
        __u1: *const [i8; 28],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_dec6a(
        this: *mut Self,
        __u1: *const [i8; 29],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_e9a56(
        this: *mut Self,
        __u1: *const [i8; 30],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_9a534(
        this: *mut Self,
        __u1: *const [i8; 33],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_c1c7c(
        this: *mut Self,
        __u1: *const [i8; 37],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_ByteSize_ref_0_i8_array_ref_ByteSize_ref_155_6e44a(
        this: *mut Self,
        __u1: *const [i8; 40],
        __u2: *mut ByteSize,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }
}

impl pair_string_Handle_Object {
    #[inline]
    pub unsafe fn ctor_string_Handle_Smi_0_string_ref(this: *mut Self, __u1: *mut string, __u2: *mut Handle_Smi) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = Handle_Object::new_Smi(*__u2);
    }

    #[inline]
    pub unsafe fn ctor_string_Handle_String__0(this: *mut Self, __u1: *mut string, __u2: *mut Handle_String_) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = Handle_Object::new_String_(*__u2);
    }
}

impl pair_string_Handle_Smi {
    #[inline]
    pub unsafe fn ctor_string_Handle_Smi_0(this: *mut Self, __u1: *mut string, __u2: *mut Handle_Smi) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn ctor_string_ref_89cc(this: *mut Self, __u1: *mut string, __u2: *mut CanonicalTypeIndex) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_view_ptr_string_view_ptr {
    #[inline]
    pub unsafe fn new_string_view_ptr_819d(__u1: *mut string_view, __u2: *mut string_view) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_string_view {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_6e300(
        __u1: *const [i8; 2],
        __u2: *const [i8; 5],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn new_string_view_ref_string_ref_0(__u1: string_view, __u2: *const string) -> Self {
        Self { first: __u1, second: string::to_string_view(__u2) }
    }

    #[inline]
    pub unsafe fn new_string_view_ref_string_0(__u1: string_view, __u2: *mut string) -> Self {
        Self { first: __u1, second: string::to_string_view(__u2) }
    }

    #[inline]
    pub unsafe fn new_string_view_ref_f775(__u1: string_view, __u2: string_view) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_unique_ptr_Task_TimeTicks {
    #[inline]
    pub unsafe fn new_unique_ptr_Task_TimeTicks_0(__u1: *mut __Cr_unique_ptr_Task_abff1, __u2: *mut TimeTicks) -> Self {
        Self { first: __Cr_unique_ptr_Task_abff1::new(__u1), second: *__u2 }
    }
}

impl pair_70c2 {
    #[inline]
    pub unsafe fn new_1b34(__u1: *mut unique_ptr_MaglevCompilationInfo, __u2: *mut *mut Graph) -> Self {
        Self { first: unique_ptr_MaglevCompilationInfo::new(__u1), second: *__u2 }
    }
}

impl pair_3bd7 {
    #[inline]
    pub unsafe fn ctor_5e62(
        this: *mut Self,
        __u1: *mut PolymorphicMatcher_HasSubstrMatcher_string,
        __u2: *mut LineAndColumn,
    ) {
        PolymorphicMatcher_HasSubstrMatcher_string::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_68ef(
        this: *mut Self,
        __u1: *mut PolymorphicMatcher_HasSubstrMatcher_string,
        __u2: *mut LineAndColumn,
    ) {
        PolymorphicMatcher_HasSubstrMatcher_string::testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_9d523(
            &raw mut (*this).first,
            __u1,
        );
        (*this).second = *__u2;
    }
}

impl pair_u8_ptr_bool {
    #[inline]
    pub unsafe fn new_u8_ptr_ref_bool_0(__u1: *mut u8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_u8_ptr_bool_0(__u1: *mut u8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_u32_string {
    #[inline]
    pub unsafe fn ctor_u32_ref_string_ref_0(this: *mut Self, __u1: u32, __u2: *mut string) {
        (*this).first = __u1;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_u32_u8 {
    #[inline]
    pub unsafe fn new_u32_u8_0(__u1: u32, __u2: u8) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_usize_i32 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_i32_0_usize_ref_i32_ref_155_20c6d(__u1: usize, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_usize_i32_ref_0(__u1: usize, __u2: i32) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_u16_ptr_bool {
    #[inline]
    pub unsafe fn new_u16_ptr_ref_bool_0(__u1: *mut u16, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_u16_ptr_bool_0(__u1: *mut u16, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_u16_ptr_u16_ptr {
    #[inline]
    pub unsafe fn new_u16_ptr_u16_ptr_0(__u1: *mut u16, __u2: *mut u16) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_5e63 {
    #[inline]
    pub unsafe fn new_776e(__u1: *mut DriverActionSpec, __u2: *mut DriverActionSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_EdgeSpec_ptr_EdgeSpec_ptr {
    #[inline]
    pub unsafe fn new_EdgeSpec_ptr_EdgeSpec_ptr_0(__u1: *mut EdgeSpec, __u2: *mut EdgeSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f2aa {
    #[inline]
    pub unsafe fn new_2614(__u1: *mut SourceModuleSpec, __u2: *mut SourceModuleSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_StmtSpec_ptr_StmtSpec_ptr {
    #[inline]
    pub unsafe fn new_StmtSpec_ptr_StmtSpec_ptr_0(__u1: *mut StmtSpec, __u2: *mut StmtSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9340 {
    #[inline]
    pub unsafe fn new_cb37(__u1: *mut SyntheticModuleKind, __u2: *mut SyntheticModuleKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Isolate_ptr_LocalContext_ptr {
    #[inline]
    pub unsafe fn new_Isolate_ptr_ref_4334(__u1: *mut Isolate, __u2: *mut LocalContext) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Local_Promise_45d0 {
    #[inline]
    pub unsafe fn new_c00a(__u1: Local_Promise, __u2: *mut shared_ptr_WasmStreaming) -> Self {
        Self { first: __u1, second: shared_ptr_WasmStreaming::__Cr_new_shared_ptr_WasmStreaming_ref_981ef(__u2) }
    }
}

impl pair_f9f1 {
    #[inline]
    pub unsafe fn new_597b(__u1: *mut NonTrivial_i32, __u2: *mut NonTrivial_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_cfabd {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: SmallMap_3b85_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_iterator_bool_0(__u1: SmallMap_3b85_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_e06eb {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: SmallMap_a279_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_iterator_bool_0(__u1: SmallMap_a279_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_SnapshotScopeId_ptr_bool {
    #[inline]
    pub unsafe fn new_beef(__u1: *mut SnapshotScopeId, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_SnapshotScopeId_18ff {
    #[inline]
    pub unsafe fn new_58b6(__u1: SnapshotScopeId, __u2: *mut SnapshotSourceScopeData) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8369 {
    #[inline]
    pub unsafe fn new_6642(__u1: *mut Handle_FixedArray, __u2: *mut Handle_FixedArray) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Handle_Object_ptr_i32 {
    #[inline]
    pub unsafe fn new_Handle_Object_ptr_i32_0(__u1: *mut Handle_Object, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Handle_Object_LiteralFlag {
    #[inline]
    pub unsafe fn new_Handle_False_LiteralFlag_0(__u1: Handle_False, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_False(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_4c58(__u1: Handle_InternalizedString, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_InternalizedString(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_Null_LiteralFlag_0(__u1: Handle_Null, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_Null(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_Smi_LiteralFlag_0(__u1: Handle_Smi, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_Smi(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_String__LiteralFlag_0(__u1: Handle_String_, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_String_(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_Symbol_LiteralFlag_0(__u1: Handle_Symbol, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_Symbol(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_True_LiteralFlag_0(__u1: Handle_True, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_True(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_Undefined_LiteralFlag_0(
        __u1: Handle_Undefined,
        __u2: TestTypeOfFlags_LiteralFlag,
    ) -> Self {
        Self { first: Handle_Object::new_Undefined(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_JSAny_LiteralFlag_0(__u1: Handle_JSAny, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_JSAny(__u1), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Handle_Number_LiteralFlag_0(__u1: Handle_Number, __u2: TestTypeOfFlags_LiteralFlag) -> Self {
        Self { first: Handle_Object::new_Number(__u1), second: __u2 }
    }
}

impl pair_Handle_String__f3fb {
    #[inline]
    pub unsafe fn new_084c(__u1: Handle_String_, __u2: MaybeHandle_String_) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_db98 {
    #[inline]
    pub unsafe fn new_2c26(__u1: *const *mut HeapEntry, __u2: *const *mut HeapEntry) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn new_MachineType_ref_Node_ptr_0(
        __u1: MachineType,
        __u2: *mut crate::src::compiler::node::Node,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_Node_ptr_ref_0(
        __u1: MachineType,
        __u2: *mut crate::src::compiler::node::Node,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_MachineType_Node_ptr_0(__u1: MachineType, __u2: *mut crate::src::compiler::node::Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Iterator__Iterator_ {
    #[inline]
    pub unsafe fn new_Iterator__Iterator__0(__u1: SparseBitVector_Iterator_, __u2: SparseBitVector_Iterator_) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Tagged_Object_ptr_bool {
    #[inline]
    pub unsafe fn new_Tagged_Object_ptr_ref_bool_ref_0(__u1: *mut Tagged_Object, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_VariableAllocationInfo_i32 {
    #[inline]
    pub unsafe fn new_VariableAllocationInfo_ref_i32_0(__u1: VariableAllocationInfo, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_VirtualMemory_bce6 {
    #[inline]
    pub unsafe fn ctor_VirtualMemory_5f6f(
        this: *mut Self,
        __u1: *mut VirtualMemory,
        __u2: *mut unique_ptr_BoundedPageAllocator,
    ) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).first, __u1);
        (*this).second = unique_ptr_BoundedPageAllocator::new(__u2);
    }
}

impl pair_e143 {
    #[inline]
    pub unsafe fn new_fd7e(
        __u1: *mut *mut *mut FrameStateDescriptor,
        __u2: *mut *mut *mut FrameStateDescriptor,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fa0f {
    #[inline]
    pub unsafe fn new_244a(__u1: *mut *mut *mut Instruction, __u2: *mut *mut *mut Instruction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_998d {
    #[inline]
    pub unsafe fn new_face(__u1: InstructionOperand, __u2: MachineRepresentation) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_VReg_VReg {
    #[inline]
    pub unsafe fn new_VReg_VReg_0(__u1: InstructionSequenceTest_VReg, __u2: InstructionSequenceTest_VReg) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_LocationOperand_LocationOperand {
    #[inline]
    pub unsafe fn new_00a6(__u1: LocationOperand, __u2: LocationOperand) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e403 {
    #[inline]
    pub unsafe fn new_b30b(
        __u1: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __u2: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_acfc {
    #[inline]
    pub unsafe fn new_8c21(
        __u1: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __u2: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e70d {
    #[inline]
    pub unsafe fn new_d5d1(
        __u1: *mut *mut SnapshotTable_i32_SnapshotData,
        __u2: *mut *mut SnapshotTable_i32_SnapshotData,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bf23 {
    #[inline]
    pub unsafe fn new_bfe7(
        __u1: *mut *mut SnapshotTableEntry_bool_KeyData,
        __u2: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b690 {
    #[inline]
    pub unsafe fn new_b155(
        __u1: *mut *mut SnapshotTableEntry_i32_Data,
        __u2: *mut *mut SnapshotTableEntry_i32_Data,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9ef5 {
    #[inline]
    pub unsafe fn new_9594(
        __u1: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __u2: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_LiteralForTest_bool {
    #[inline]
    pub unsafe fn new_LiteralForTest_bool_0(__u1: LiteralForTest, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_78ce5 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: KnaMap_i32_i32_4_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_c36cb {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: KnaMap_i32_i32_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_8690a {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: KnaMap_i32_KnaMap_i32_i32_4_4_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7535 {
    #[inline]
    pub unsafe fn new_65c3(__u1: *const *mut Node, __u2: *const *mut Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8f2c {
    #[inline]
    pub unsafe fn new_6732(__u1: *const *mut Symbol, __u2: *const *mut Symbol) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_FuzzBinopOp_ptr_FuzzBinopOp_ptr {
    #[inline]
    pub unsafe fn new_FuzzBinopOp_ptr_1f97(__u1: *mut FuzzBinopOp, __u2: *mut FuzzBinopOp) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_GenericKind_ptr_GenericKind_ptr {
    #[inline]
    pub unsafe fn new_GenericKind_ptr_c2e4(__u1: *mut GenericKind, __u2: *mut GenericKind) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ValueType_bool {
    #[inline]
    pub unsafe fn new_IndependentValueType_ref_bool_0(__u1: IndependentValueType, __u2: bool) -> Self {
        Self { first: __u1.to_ValueType(), second: __u2 }
    }

    #[inline]
    pub unsafe fn new_ValueType_ref_bool_0(__u1: ValueType, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_ValueType_bool_0(__u1: ValueType, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_WasmOpcode_ptr_WasmOpcode_ptr {
    #[inline]
    pub unsafe fn new_WasmOpcode_ptr_WasmOpcode_ptr_0(__u1: *mut WasmOpcode, __u2: *mut WasmOpcode) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_WasmValue_ptr_WasmValue_ptr {
    #[inline]
    pub unsafe fn new_WasmValue_ptr_WasmValue_ptr_0(__u1: *mut WasmValue, __u2: *mut WasmValue) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_FieldType_ptr_FieldType_ptr {
    #[inline]
    pub unsafe fn new_FieldType_ptr_FieldType_ptr_0(__u1: *mut FieldType, __u2: *mut FieldType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Module_ptr_Module_ptr {
    #[inline]
    pub unsafe fn new_Module_ptr_Module_ptr_0(__u1: *mut Module, __u2: *mut Module) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8532 {
    #[inline]
    pub unsafe fn new_712a(__u1: *mut RecursionGroup, __u2: *mut RecursionGroup) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_SubType_ptr_SubType_ptr {
    #[inline]
    pub unsafe fn new_SubType_ptr_SubType_ptr_0(__u1: *mut SubType, __u2: *mut SubType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ValType_ptr_ValType_ptr {
    #[inline]
    pub unsafe fn new_ValType_ptr_ValType_ptr_0(__u1: *mut ValType, __u2: *mut ValType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fn_fn {
    #[inline]
    pub unsafe fn new_mutrtcvoid_mutrtcvoid_0(__u1: *mut *mut rt::c_void, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: None, second: None }
    }

    #[inline]
    pub unsafe fn new_fn_ref_fn_ref_0(__u1: Option<unsafe fn()>, __u2: Option<unsafe fn()>) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn new_fn_ref_void_ptr_ref_0(
        __u1: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        __u2: *const rt::c_void,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_void_ptr_ptr_void_ptr_ptr {
    #[inline]
    pub unsafe fn new_void_ptr_ptr_void_ptr_ptr_0(__u1: *mut *mut rt::c_void, __u2: *mut *mut rt::c_void) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_801c {
    #[inline]
    pub unsafe fn new_f884(__u1: *const *mut rt::c_void, __u2: *const *mut rt::c_void) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn new_i32_i32_0(__p: pair_i32_i32) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn new_const_i32_i32_0(__p: pair_const_i32_i32) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_i32_u32 {
    #[inline]
    pub unsafe fn new_const_i32_u32_0(__p: pair_const_i32_u32) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_string_Value {
    #[inline]
    pub unsafe fn ctor_const_string_Value_0(this: *mut Self, __p: *const pair_const_string_Value) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*__p).first);
        Json_ctor_Value_ref_e9d08(&raw mut (*this).second, &raw const (*__p).second);
    }
}

impl pair_MachineRepresentation_i32 {
    #[inline]
    pub unsafe fn new_b846(__p: pair_const_MachineRepresentation_i32) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair_const_i8_ptr_Handle_Object {
    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_Boolean_0(__p: pair_const_i8_ptr_Handle_Boolean) -> Self {
        Self { first: __p.first, second: Handle_Object::new_Boolean(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_HeapNumber_0(__p: pair_const_i8_ptr_Handle_HeapNumber) -> Self {
        Self { first: __p.first, second: Handle_Object::new_HeapNumber(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_Null_0(__p: pair_const_i8_ptr_Handle_Null) -> Self {
        Self { first: __p.first, second: Handle_Object::new_Null(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_Smi_0(__p: pair_const_i8_ptr_Handle_Smi) -> Self {
        Self { first: __p.first, second: Handle_Object::new_Smi(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_String__0(__p: pair_const_i8_ptr_Handle_String_) -> Self {
        Self { first: __p.first, second: Handle_Object::new_String_(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_True_0(__p: pair_const_i8_ptr_Handle_True) -> Self {
        Self { first: __p.first, second: Handle_Object::new_True(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_Undefined_0(__p: pair_const_i8_ptr_Handle_Undefined) -> Self {
        Self { first: __p.first, second: Handle_Object::new_Undefined(__p.second) }
    }

    #[inline]
    pub unsafe fn new_const_i8_ptr_Handle_Number_0(__p: pair_const_i8_ptr_Handle_Number) -> Self {
        Self { first: __p.first, second: Handle_Object::new_Number(__p.second) }
    }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn new_i32_i32_0_185(__p: pair_i32_i32) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_const_i32_Constant {
    #[inline]
    pub unsafe fn new_i32_Constant_0(__p: *mut pair_i32_Constant) -> Self {
        Self { first: (*__p).first, second: (*__p).second }
    }
}

impl pair_const_string_Value {
    #[inline]
    pub unsafe fn ctor_string_Value_0(this: *mut Self, __p: *mut pair_string_Value) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        Json_ctor_Value_ref_6eaf1(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn ctor_i8_ptr_bool_0(this: *mut Self, __p: *mut pair_i8_ptr_bool) {
        string::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator_i8));
        (*this).second = (*__p).second;
    }
}

impl pair_const_string_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn ctor_string_CanonicalTypeIndex_0(this: *mut Self, __p: *mut pair_string_CanonicalTypeIndex) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
    }
}

impl pair_ad1f {
    #[inline]
    pub unsafe fn new_1083(__p: pair_998d) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_3bc3 {
    #[inline]
    pub unsafe fn new_e9b1(__p: pair_4c66) -> Self {
        Self { first: __hash_const_iterator_5ee0::new(__p.first), second: __p.second }
    }
}

impl pair_3dad {
    #[inline]
    pub unsafe fn new_7233(__p: pair_50ce) -> Self {
        Self { first: __hash_const_iterator_6a76::new(__p.first), second: __p.second }
    }
}

impl pair_ae15 {
    #[inline]
    pub unsafe fn new_1591(__p: pair_56a3) -> Self {
        Self { first: __hash_const_iterator_a657::new(__p.first), second: __p.second }
    }
}

impl pair_5242 {
    #[inline]
    pub unsafe fn new_4e32(__p: pair_dbf7) -> Self {
        Self { first: __hash_const_iterator_1e82::new(__p.first), second: __p.second }
    }
}

impl pair_1001 {
    #[inline]
    pub unsafe fn new_2c85(__p: pair_6851) -> Self {
        Self { first: __hash_const_iterator_348c::new(__p.first), second: __p.second }
    }
}

impl pair_8f58 {
    #[inline]
    pub unsafe fn new_d1bb(__p: pair_88e2) -> Self {
        Self { first: __hash_const_iterator_74fe::new(__p.first), second: __p.second }
    }
}

impl pair_efae {
    #[inline]
    pub unsafe fn new_7557(__p: pair_2ed6) -> Self {
        Self { first: __hash_map_iterator_cdbb::new___hash_iterator_a5d7(__p.first), second: __p.second }
    }
}

impl pair_310d {
    #[inline]
    pub unsafe fn new_d615(__p: pair_35fc) -> Self {
        Self { first: __hash_map_iterator_d263::__Cr_new___hash_iterator_8302_87fca(__p.first), second: __p.second }
    }
}

impl pair_aed1 {
    #[inline]
    pub unsafe fn new_a4c8(__p: pair_ea30) -> Self {
        Self { first: __hash_map_iterator_2f15::new___hash_iterator_d41a(__p.first), second: __p.second }
    }
}

impl pair_a550 {
    #[inline]
    pub unsafe fn new_a93c(__p: pair_b786) -> Self {
        Self { first: __hash_map_iterator_bca2::new(__p.first), second: __p.second }
    }
}

impl pair_e3db {
    #[inline]
    pub unsafe fn new_a970(__p: pair_d049) -> Self {
        Self { first: __hash_map_iterator_8d45::__Cr_new___hash_iterator_0631_18643(__p.first), second: __p.second }
    }
}

impl pair_2ce3 {
    #[inline]
    pub unsafe fn new_0f19(__p: pair_229f) -> Self {
        Self { first: __hash_map_iterator_6473::new(__p.first), second: __p.second }
    }
}

impl pair_c1c7 {
    #[inline]
    pub unsafe fn new_13c1(__p: pair_2ca4) -> Self {
        Self { first: __map_const_iterator_e014::new(__p.first), second: __map_const_iterator_e014::new(__p.second) }
    }
}

impl pair_b2ed {
    #[inline]
    pub unsafe fn new_5603(__p: pair_00ad) -> Self {
        Self { first: __map_iterator_af62::new(__p.first), second: __p.second }
    }
}

impl pair_4185 {
    #[inline]
    pub unsafe fn new_f865(__p: pair_e23f) -> Self {
        Self { first: __map_iterator_72d2::new___tree_iterator_5447(__p.first), second: __p.second }
    }
}

impl pair_21b3 {
    #[inline]
    pub unsafe fn new_de83(__p: pair_d4c4) -> Self {
        Self { first: __map_iterator_fbad::new(__p.first), second: __p.second }
    }
}

impl pair_8ffd {
    #[inline]
    pub unsafe fn new_b970(__p: pair_d6c9) -> Self {
        Self { first: __map_iterator_2351::new___tree_iterator_00d9(__p.first), second: __p.second }
    }
}

impl pair_9053 {
    #[inline]
    pub unsafe fn new_e579(__p: pair_4d57) -> Self {
        Self { first: __map_iterator_66a8::new(__p.first), second: __p.second }
    }
}

impl pair_1a71 {
    #[inline]
    pub unsafe fn new_c6a8(__p: pair_e928) -> Self {
        Self { first: __map_iterator_c48a::new(__p.first), second: __p.second }
    }
}

impl pair_6dad {
    #[inline]
    pub unsafe fn new_0e9b(__p: pair_693d) -> Self {
        Self { first: __map_iterator_63d6::new(__p.first), second: __p.second }
    }
}

impl pair_abeb {
    #[inline]
    pub unsafe fn new_1c14(__p: pair_20da) -> Self {
        Self { first: __map_iterator_0d1f::new___tree_iterator_03f3(__p.first), second: __p.second }
    }
}

impl pair_edce {
    #[inline]
    pub unsafe fn new_5495(__p: pair_715f) -> Self {
        Self { first: __map_iterator_1f0f::new(__p.first), second: __p.second }
    }
}

impl pair_391d {
    #[inline]
    pub unsafe fn new_a6cf(__p: pair_7709) -> Self {
        Self { first: __map_iterator_b80f::new___tree_iterator_ae44(__p.first), second: __p.second }
    }
}

impl pair_2a92 {
    #[inline]
    pub unsafe fn new_5f71(__p: pair_8b38) -> Self {
        Self { first: __map_iterator_80fc::new(__p.first), second: __p.second }
    }
}

impl pair_5efc {
    #[inline]
    pub unsafe fn new_eb43(__p: pair_d25f) -> Self {
        Self { first: __map_iterator_7356::new(__p.first), second: __p.second }
    }
}

impl pair_7553 {
    #[inline]
    pub unsafe fn new_c1ba(__p: pair_9a0b) -> Self {
        Self { first: __map_iterator_64c2::new(__p.first), second: __p.second }
    }
}

impl pair_81b1 {
    #[inline]
    pub unsafe fn new_ab2c(__p: pair_91cd) -> Self {
        Self { first: __map_iterator_f3a7::new(__p.first), second: __p.second }
    }
}

impl pair_0094 {
    #[inline]
    pub unsafe fn new_b69b(__p: pair_83a4) -> Self {
        Self { first: __tree_const_iterator_9ef8::new(__p.first), second: __p.second }
    }
}

impl pair_8ec0 {
    #[inline]
    pub unsafe fn new_affd(__p: pair_17d8) -> Self {
        Self { first: __tree_const_iterator_e4f5::new(__p.first), second: __p.second }
    }
}

impl pair_95af {
    #[inline]
    pub unsafe fn new_900f(__p: pair_58df) -> Self {
        Self { first: __tree_const_iterator_62c7::new(__p.first), second: __p.second }
    }
}

impl pair_ad82 {
    #[inline]
    pub unsafe fn new_a954(__p: pair_5888) -> Self {
        Self { first: __tree_const_iterator_BasePage_ptr_d6b5::new(__p.first), second: __p.second }
    }
}

impl pair_369a {
    #[inline]
    pub unsafe fn new_7552(__p: pair_9dbd) -> Self {
        Self { first: __tree_const_iterator_f64_282d::new(__p.first), second: __p.second }
    }
}

impl pair_6833 {
    #[inline]
    pub unsafe fn new_3e22(__p: pair_fc8c) -> Self {
        Self { first: __tree_const_iterator_f32_d918::new(__p.first), second: __p.second }
    }
}

impl pair_6573 {
    #[inline]
    pub unsafe fn new_70f2(__p: pair_35f9) -> Self {
        Self { first: __tree_const_iterator_i64_5b45::new(__p.first), second: __p.second }
    }
}

impl pair_81bd {
    #[inline]
    pub unsafe fn new_df24(__p: pair_7248) -> Self {
        Self { first: __tree_const_iterator_isize_503c::new(__p.first), second: __p.second }
    }
}

impl pair_cff8 {
    #[inline]
    pub unsafe fn new_e31f(__p: pair_8e9a) -> Self {
        Self { first: __tree_const_iterator_RuneRange_47c9::new(__p.first), second: __p.second }
    }
}

impl pair_4e09 {
    #[inline]
    pub unsafe fn new_fcec(__p: pair_bae7) -> Self {
        Self { first: __tree_const_iterator_i16_f842::new(__p.first), second: __p.second }
    }
}

impl pair_26d0 {
    #[inline]
    pub unsafe fn new_885a(__p: pair_4865) -> Self {
        Self { first: __tree_const_iterator_i8_db20::new(__p.first), second: __p.second }
    }
}

impl pair_176e {
    #[inline]
    pub unsafe fn new_4256(__p: pair_d9e5) -> Self {
        Self { first: __tree_const_iterator_u8_7503::new(__p.first), second: __p.second }
    }
}

impl pair_b651 {
    #[inline]
    pub unsafe fn new_a3d5(__p: pair_1b60) -> Self {
        Self { first: __tree_const_iterator_u64_2eff::new(__p.first), second: __p.second }
    }
}

impl pair_54c6 {
    #[inline]
    pub unsafe fn new_e058(__p: pair_64f5) -> Self {
        Self { first: __tree_const_iterator_u16_46ca::new(__p.first), second: __p.second }
    }
}

impl pair_009e {
    #[inline]
    pub unsafe fn new_c862(__p: pair_1af8) -> Self {
        Self { first: __tree_const_iterator_NormalPage_ptr_5424::new(__p.first), second: __p.second }
    }
}

impl pair_ee2c {
    #[inline]
    pub unsafe fn new_214d(__p: pair_120e) -> Self {
        Self { first: __tree_const_iterator_Tagged_Smi_9902::new(__p.first), second: __p.second }
    }
}

impl pair_3f41 {
    #[inline]
    pub unsafe fn new_f3f1(__p: pair_eff8) -> Self {
        Self { first: __tree_const_iterator_Node_ptr_e559::new(__p.first), second: __p.second }
    }
}

impl pair_string_Handle_Object {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_Handle_Smi_0(this: *mut Self, __p: *mut pair_const_i8_ptr_Handle_Smi) {
        string::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator_i8));
        (*this).second = Handle_Object::new_Smi((*__p).second);
    }

    #[inline]
    pub unsafe fn ctor_string_Handle_Smi_0(this: *mut Self, __p: *mut pair_string_Handle_Smi) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = Handle_Object::new_Smi((*__p).second);
    }
}

impl pair_158c {
    #[inline]
    pub unsafe fn new_Handle_String__e387(__p: pair_Handle_String__f3fb) -> Self {
        Self {
            first: DirectHandle_String_::new_String_(__p.first),
            second: MaybeDirectHandle_String_::new_String__MaybeHandle_String_(__p.second),
        }
    }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_03ee2(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        mut __second_args: __Cr_tuple_i32_ref_2c637,
    ) -> Self {
        Self::__Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_9a965(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_1a495(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_7cb02,
        mut __second_args: __Cr_tuple_i32_ref_42602,
    ) -> Self {
        Self::__Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_ace01(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }
}

impl pair_const_i32_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_77d69(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_17dcd(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_05256(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_49ce8(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_Block_ptr {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_String16 {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_0e203(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_24f97(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor_string_ref_fn_ref_fn_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        mut __second_args: tuple_fn_ref_fn_ref,
    ) {
        Self::ctor_string_ref_fn_ref_fn_ref_0_0_1(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
    }
}

impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn ctor_string_view_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_string_view_ref,
        __second_args: tuple,
    ) {
        Self::ctor_string_view_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_9b1d {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_5cdf {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_CachedKey {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7e249(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_2753a(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_u32_BranchHintMap {
    #[inline]
    pub unsafe fn new_u32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_e6c8d,
        __second_args: tuple,
    ) -> Self {
        Self::new_u32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_u32_CompilationPriority {
    #[inline]
    pub unsafe fn new_u32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_e6c8d,
        __second_args: tuple,
    ) -> Self {
        Self::new_u32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_usize_bool {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_b57f1(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_usize_ref,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_74076(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_961d8(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_5f43a(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn new_UseCounterFeature_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_UseCounterFeature_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_UseCounterFeature_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_362a {
    #[inline]
    pub unsafe fn new_MachineRepresentation_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_MachineRepresentation_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_MachineRepresentation_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_0841 {
    #[inline]
    pub unsafe fn new_MachineRepresentation_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_MachineRepresentation_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_MachineRepresentation_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_Type_i32 {
    #[inline]
    pub unsafe fn new_Type_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_Type_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_Type_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_Key_Key {
    #[inline]
    pub unsafe fn new_Key_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_Key_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_Key_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_ShuffleKey_6bb4 {
    #[inline]
    pub unsafe fn new_ShuffleKey_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_ShuffleKey_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_ShuffleKey_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_1182d(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        mut __second_args: __Cr_tuple_i32_ref_42602,
    ) -> Self {
        Self::__Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_ac2b8(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_31011(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        mut __second_args: __Cr_tuple_i32_ref_7cb02,
    ) -> Self {
        Self::__Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_77b21(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_9e741(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        mut __second_args: __Cr_tuple_i32_ref_2c637,
    ) -> Self {
        Self::__Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_817cf(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }

    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_i32_MockNodeInfo {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn new_i32_ref_Pool_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        mut __second_args: tuple_Pool_ptr_ref,
    ) -> Self {
        Self::new_i32_ref_Pool_ptr_ref_0_0(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }
}

impl pair_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor_string_ref_fn_ref_fn_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        mut __second_args: tuple_fn_ref_fn_ref,
    ) {
        Self::ctor_string_ref_fn_ref_fn_ref_0_0_1(
            this,
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
    }
}

impl pair_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn ctor_string_view_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_string_view_ref,
        __second_args: tuple,
    ) {
        Self::ctor_string_view_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_u32_MockAvailableExpression {
    #[inline]
    pub unsafe fn new_u32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
    ) -> Self {
        Self::new_u32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_i32_MockNodeInfo {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        KnaMap_i32_i32_4::maglev_op_assign_KnaMap_i32_i32_4_ref_76c24(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = (*__p).second;
        this
    }
}

impl pair_u32_MockAvailableExpression {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_usize_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl __Cr_pair_iterator_bool_cfabd {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl __Cr_pair_iterator_bool_e06eb {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_i8_char_traits_i8_allocator_i8(&raw mut (*this).first, &raw mut (*__p).first);
        swap_Regexp_ptr(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_usize_i32 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_usize(&raw mut (*this).first, &raw mut (*__p).first);
        __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_9a965(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: *mut __Cr_tuple_i32_ref_2c637,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: *get_0_i32_ref(__second_args),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_ace01(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_7cb02,
        __second_args: *mut __Cr_tuple_i32_ref_42602,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__first_args),
            second: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__second_args),
        }
    }
}

impl pair_const_i32_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_17dcd(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args);
        string::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_49ce8(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__first_args);
        string::ctor(&raw mut (*this).second);
    }
}

impl pair_const_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: vector_ASTNode_ptr::new(),
        }
    }
}

impl pair_const_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args), second: MoveOnlyType_i32::new() }
    }
}

impl pair_const_i32_MutablePage_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: std::ptr::null_mut::<MutablePage>(),
        }
    }
}

impl pair_const_i32_Block_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: std::ptr::null_mut::<Block>(),
        }
    }
}

impl pair_const_i32_String16 {
    #[inline]
    pub unsafe fn __Cr_ctor_i32_ref_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_r_24f97(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__first_args);
        String16::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor_string_ref_fn_ref_fn_ref_0_0_1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: *mut tuple_fn_ref_fn_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0_1,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second =
            pair_fn_fn::new_fn_ref_fn_ref_0(*get_0_fn_ref_fn_ref(__second_args), *get_1_fn_ref_fn_ref(__second_args));
    }
}

impl pair_const_string_f1fd {
    #[inline]
    pub unsafe fn ctor_string_view_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_string_view_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::ctor_string_view_0(
            &raw mut (*this).first,
            *get_0_string_view_ref(__first_args),
            rt::zeroed!(allocator_i8),
        );
        (*this).second = unique_ptr_MoveOnlyAny::new_default_delete_MoveOnlyAny_0();
    }
}

impl pair_const_string_9b1d {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = unique_ptr_vector_i32::new_default_delete_vector_i32_0();
    }
}

impl pair_const_string_5cdf {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = unique_ptr_GcHistogram::new_default_delete_GcHistogram_0();
    }
}

impl pair_const_string_CapturedOperation {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = rt::zeroed!(TestInstance_CapturedOperation);
        TestInstance_CapturedOperation::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_CachedKey {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = CachedKey::new();
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_2753a(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }
}

impl pair_const_u32_BranchHintMap {
    #[inline]
    pub unsafe fn new_u32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_e6c8d,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033(__first_args), second: BranchHintMap::new() }
    }
}

impl pair_const_u32_CompilationPriority {
    #[inline]
    pub unsafe fn new_u32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_e6c8d,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_0c033(__first_args),
            second: rt::zeroed!(CompilationPriority),
        }
    }
}

impl pair_const_usize_bool {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_74076(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_usize_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__first_args), second: false }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_5f43a(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__first_args), second: false }
    }
}

impl pair_const_UseCounterFeature_i32 {
    #[inline]
    pub unsafe fn new_UseCounterFeature_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_UseCounterFeature_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_UseCounterFeature_ref(__first_args), second: 0 }
    }
}

impl pair_362a {
    #[inline]
    pub unsafe fn new_MachineRepresentation_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_MachineRepresentation_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_MachineRepresentation_ref(__first_args), second: vector_AllocatedOperand::new() }
    }
}

impl pair_0841 {
    #[inline]
    pub unsafe fn new_MachineRepresentation_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_MachineRepresentation_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_MachineRepresentation_ref(__first_args), second: vector_ConstantOperand::new() }
    }
}

impl pair_const_Type_i32 {
    #[inline]
    pub unsafe fn new_Type_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_Type_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_Type_ref(__first_args), second: 0 }
    }
}

impl pair_const_Key_Key {
    #[inline]
    pub unsafe fn new_Key_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_Key_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_Key_ref(__first_args), second: rt::zeroed!(InterpreterState_Key) }
    }
}

impl pair_const_ShuffleKey_6bb4 {
    #[inline]
    pub unsafe fn new_ShuffleKey_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_ShuffleKey_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_ShuffleKey_ref(__first_args), second: rt::zeroed!(array_i8_16) }
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_ac2b8(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: *mut __Cr_tuple_i32_ref_42602,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__second_args),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_77b21(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: *mut __Cr_tuple_i32_ref_7cb02,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__second_args),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_0_piecewise_construct_t_tuple_i32_ref_ref_tuple_i_817cf(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: *mut __Cr_tuple_i32_ref_2c637,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: *get_0_i32_ref(__second_args),
        }
    }
}

impl pair_i32_vector_ASTNode_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: vector_ASTNode_ptr::new(),
        }
    }
}

impl pair_i32_MockNodeInfo {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args), second: MockNodeInfo::new() }
    }
}

impl pair_i32_KnaMap_i32_i32_4 {
    #[inline]
    pub unsafe fn new_i32_ref_Pool_ptr_ref_0_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: *mut tuple_Pool_ptr_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: KnaMap_i32_i32_4::new(*get_0_Pool_ptr_ref(__second_args)),
        }
    }
}

impl pair_string_pair_fn_fn {
    #[inline]
    pub unsafe fn ctor_string_ref_fn_ref_fn_ref_0_0_1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: *mut tuple_fn_ref_fn_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0_1,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second =
            pair_fn_fn::new_fn_ref_fn_ref_0(*get_0_fn_ref_fn_ref(__second_args), *get_1_fn_ref_fn_ref(__second_args));
    }
}

impl pair_string_unique_ptr_MoveOnlyAny {
    #[inline]
    pub unsafe fn ctor_string_view_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_string_view_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::ctor_string_view_0(
            &raw mut (*this).first,
            *get_0_string_view_ref(__first_args),
            rt::zeroed!(allocator_i8),
        );
        (*this).second = unique_ptr_MoveOnlyAny::new_default_delete_MoveOnlyAny_0();
    }
}

impl pair_u32_MockAvailableExpression {
    #[inline]
    pub unsafe fn new_u32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__first_args),
            second: MockAvailableExpression::new(),
        }
    }
}

#[inline]
pub unsafe fn op_eq_const_i32_i32_const_i32_i32(__x: pair_const_i32_i32, __y: pair_const_i32_i32) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_71ed(__x: pair_const_UseCounterFeature_i32, __y: pair_const_UseCounterFeature_i32) -> bool {
    __x.first as i32 == __y.first as i32 && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_const_Key_Key_const_Key_Key(
    __x: *const pair_const_Key_Key,
    __y: *const pair_const_Key_Key,
) -> bool {
    (*__x).first.op_eq((*__y).first) && (*__x).second.op_eq((*__y).second)
}

#[inline]
pub unsafe fn op_eq_u32_u8_u32_u8(__x: pair_u32_u8, __y: pair_u32_u8) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_eq_5258(__x: pair_VariableAllocationInfo_i32, __y: pair_VariableAllocationInfo_i32) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_cmp_usize_i32_usize_i32(__x: pair_usize_i32, __y: pair_usize_i32) -> strong_ordering {
    let c = Lambda::call_usize_usize(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c;
    }
    Lambda::call_i32_i32(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn swap_string_Regexp_ptr_0(__x: *mut pair_string_Regexp_ptr, __y: *mut pair_string_Regexp_ptr) {
    pair_string_Regexp_ptr::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_usize_i32_0(__x: *mut pair_usize_i32, __y: *mut pair_usize_i32) { pair_usize_i32::swap(__x, __y); }

#[inline]
pub unsafe fn make_pair_i8_ptr_bool(__t1: *mut i8, __t2: bool) -> pair_i8_ptr_bool {
    pair_i8_ptr_bool::new_i8_ptr_bool_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i8_ptr_i8_ptr(__t1: *mut i8, __t2: *mut i8) -> pair_i8_ptr_i8_ptr {
    pair_i8_ptr_i8_ptr::new_i8_ptr_i8_ptr_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_c5a7d(
    __t1: *const [i8; 100],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_eaaad(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_3523b(
    __t1: *const [i8; 101],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_86ff8(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_86a2a(
    __t1: *const [i8; 101],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ba027(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_9c90a(
    __t1: *const [i8; 102],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_f4d3e(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_4fefc(
    __t1: *const [i8; 103],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_31e18(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_b12f2(
    __t1: *const [i8; 103],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_28e91(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_37206(
    __t1: *const [i8; 104],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_cf83b(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_09178(
    __t1: *const [i8; 106],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_38a3a(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_3655e(
    __t1: *const [i8; 106],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_8053a(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_00451(
    __t1: *const [i8; 108],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_4d423(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_0215a(
    __t1: *const [i8; 108],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c0fee(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_348d4(
    __t1: *const [i8; 109],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_91a14(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_254c0(
    __t1: *const [i8; 10],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_6b218(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_1eb2a(
    __t1: *const [i8; 115],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1f89b(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_4ab28(
    __t1: *const [i8; 123],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_443a4(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_5b8f2(
    __t1: *const [i8; 141],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_75865(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_3da21(
    __t1: *const [i8; 147],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_62bab(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_7313b(
    __t1: *const [i8; 152],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_80930(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_3d5e8(
    __t1: *const [i8; 15],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_a2ab2(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_ee1ec(
    __t1: *const [i8; 164],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_b508a(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_f3a78(
    __t1: *const [i8; 16],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_03ee0(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_fd844(
    __t1: *const [i8; 17],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_8a575(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_645be(
    __t1: *const [i8; 18],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_2f662(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_5e612(
    __t1: *const [i8; 18],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_55615(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Number_i8_array_ref_Handle_Number_ref_525_163b8(
    __t1: *const [i8; 18],
    __t2: Handle_Number,
) -> pair_const_i8_ptr_Handle_Number {
    pair_const_i8_ptr_Handle_Number::__Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_44f1b(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_04b93(
    __t1: *const [i8; 19],
    __t2: *const [i8; 7],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_e39c4(
    __t1: *const [i8; 20],
    __t2: *const [i8; 7],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_5c6c8(
    __t1: *const [i8; 20],
    __t2: *const [i8; 8],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_29ffb(
    __t1: *const [i8; 20],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_961b1(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_2a8f1(
    __t1: *const [i8; 20],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_accdb(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_61d21(
    __t1: *const [i8; 20],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_67381(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_e825a(
    __t1: *const [i8; 21],
    __t2: *const [i8; 8],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_9e0b6(
    __t1: *const [i8; 21],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_946d8(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_24cb5(
    __t1: *const [i8; 21],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_084b5(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_7f9be(
    __t1: *const [i8; 22],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_b1eaa(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_19c86(
    __t1: *const [i8; 22],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_e0fcb(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_85340(
    __t1: *const [i8; 23],
    __t2: *const [i8; 7],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_adc93(
    __t1: *const [i8; 23],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_0fd14(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_d4384(
    __t1: *const [i8; 23],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_6bfce(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Number_i8_array_ref_Handle_Number_ref_525_50a3d(
    __t1: *const [i8; 23],
    __t2: Handle_Number,
) -> pair_const_i8_ptr_Handle_Number {
    pair_const_i8_ptr_Handle_Number::__Cr_new_i8_array_ref_Handle_Number_0_i8_array_ref_Handle_Number_ref_155_54889(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_04c3f(
    __t1: *const [i8; 25],
    __t2: *const [i8; 10],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_af294(
    __t1: *const [i8; 25],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_77bf0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_6132e(
    __t1: *const [i8; 26],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_78f33(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_14c31(
    __t1: *const [i8; 26],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_5008b(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_92146(
    __t1: *const [i8; 27],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3ba81(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_0f980(
    __t1: *const [i8; 28],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_49fab(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_b897c(
    __t1: *const [i8; 28],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_88593(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_32d05(
    __t1: *const [i8; 29],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_adb81(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_ba23d(
    __t1: *const [i8; 30],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_db248(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_5157f(
    __t1: *const [i8; 30],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_e1cbf(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_df0fc(
    __t1: *const [i8; 30],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_278de(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_4ffb3(
    __t1: *const [i8; 31],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_07f42(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_79aa4(
    __t1: *const [i8; 31],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_63c36(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Null_i8_array_ref_Handle_Null_ref_525_3b163(
    __t1: *const [i8; 32],
    __t2: Handle_Null,
) -> pair_const_i8_ptr_Handle_Null {
    pair_const_i8_ptr_Handle_Null::__Cr_new_i8_array_ref_Handle_Null_0_i8_array_ref_Handle_Null_ref_155_3a7d2(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_a75b4(
    __t1: *const [i8; 32],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_62836(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_a31ce(
    __t1: *const [i8; 33],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_45ed1(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_4b391(
    __t1: *const [i8; 33],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1195a(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i8_array_ref_i8_array_ref_i8_array_ref_525_68aa0(
    __t1: *const [i8; 34],
    __t2: *const [i8; 10],
) -> crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr {
    crate::lib::__utility::pair::pair_const_i8_ptr_const_i8_ptr::new_7af2(__t1 as *const i8, __t2 as *const i8)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_6669d(
    __t1: *const [i8; 34],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_fb5fb(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_d470c(
    __t1: *const [i8; 36],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_7154c(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_17c0d(
    __t1: *const [i8; 36],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ff9b7(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_54c02(
    __t1: *const [i8; 37],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_86809(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_e357a(
    __t1: *const [i8; 37],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_9c62b(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_34918(
    __t1: *const [i8; 38],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5d9f6(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_642ea(
    __t1: *const [i8; 38],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_56c6c(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_03f53(
    __t1: *const [i8; 38],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_3c654(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_67e30(
    __t1: *const [i8; 39],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_1bd85(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_44bf5(
    __t1: *const [i8; 39],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_c6723(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_e30f9(
    __t1: *const [i8; 40],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_9ad7f(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_6f392(
    __t1: *const [i8; 41],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_97898(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_89cf9(
    __t1: *const [i8; 42],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_b3a2e(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_e5a8e(
    __t1: *const [i8; 42],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_0df88(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_d84ca(
    __t1: *const [i8; 43],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_dcff7(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_09716(
    __t1: *const [i8; 44],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_5892d(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_1e247(
    __t1: *const [i8; 44],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_10244(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_True_i8_array_ref_Handle_True_ref_525_1804d(
    __t1: *const [i8; 44],
    __t2: Handle_True,
) -> pair_const_i8_ptr_Handle_True {
    pair_const_i8_ptr_Handle_True::__Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_9a031(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_2e893(
    __t1: *const [i8; 45],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_6bb21(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_50c69(
    __t1: *const [i8; 45],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3e032(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_4226a(
    __t1: *const [i8; 45],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_98f45(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_68882(
    __t1: *const [i8; 46],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_f5571(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_a2d04(
    __t1: *const [i8; 46],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_88f50(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_20f15(
    __t1: *const [i8; 48],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_75036(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_c0d15(
    __t1: *const [i8; 49],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_414a0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_8068a(
    __t1: *const [i8; 50],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_9eac7(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_e278b(
    __t1: *const [i8; 50],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_9194c(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Null_i8_array_ref_Handle_Null_ref_525_bfaee(
    __t1: *const [i8; 51],
    __t2: Handle_Null,
) -> pair_const_i8_ptr_Handle_Null {
    pair_const_i8_ptr_Handle_Null::__Cr_new_i8_array_ref_Handle_Null_0_i8_array_ref_Handle_Null_ref_155_19279(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_497b9(
    __t1: *const [i8; 51],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_8f1c1(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_dcb3a(
    __t1: *const [i8; 52],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_30b5c(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_5fdca(
    __t1: *const [i8; 52],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_41056(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_caeaf(
    __t1: *const [i8; 53],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_71fa2(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_dd797(
    __t1: *const [i8; 53],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_01c67(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_True_i8_array_ref_Handle_True_ref_525_01cf7(
    __t1: *const [i8; 53],
    __t2: Handle_True,
) -> pair_const_i8_ptr_Handle_True {
    pair_const_i8_ptr_Handle_True::__Cr_new_i8_array_ref_Handle_True_0_i8_array_ref_Handle_True_ref_155_0d29f(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_76258(
    __t1: *const [i8; 54],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_ee2de(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_c41e5(
    __t1: *const [i8; 55],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_3a5c6(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_94cb3(
    __t1: *const [i8; 56],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_5c783(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_f9aa6(
    __t1: *const [i8; 56],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_4e037(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_b7ce9(
    __t1: *const [i8; 57],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_03b03(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_0d88f(
    __t1: *const [i8; 58],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_838c7(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_d620c(
    __t1: *const [i8; 59],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_047bf(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_86247(
    __t1: *const [i8; 59],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_1747a(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_85f7e(
    __t1: *const [i8; 61],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_d3545(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_f6e35(
    __t1: *const [i8; 61],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_f3b71(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_5d4ce(
    __t1: *const [i8; 63],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_d9fa6(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_f74d6(
    __t1: *const [i8; 64],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_79fc6(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_4371b(
    __t1: *const [i8; 64],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_429cc(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_bdc5d(
    __t1: *const [i8; 64],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_8a1b1(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_8eece(
    __t1: *const [i8; 65],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_80ac9(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_a3c1c(
    __t1: *const [i8; 65],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_4515f(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_01e9d(
    __t1: *const [i8; 65],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_26bd0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_e6361(
    __t1: *const [i8; 65],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_987bb(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_10fff(
    __t1: *const [i8; 66],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_75769(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_4954e(
    __t1: *const [i8; 68],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_355c7(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_f8e70(
    __t1: *const [i8; 68],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_6c853(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_cc666(
    __t1: *const [i8; 69],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_ed706(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_i32_i8_array_ref_i32_ref_525_21cf6(
    __t1: *const [i8; 70],
    __t2: i32,
) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::__Cr_new_i8_array_ref_i32_0_i8_array_ref_i32_ref_155_b91a0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_c81ae(
    __t1: *const [i8; 70],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_481e2(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_String__i8_array_ref_Handle_String__ref_525_b9427(
    __t1: *const [i8; 70],
    __t2: Handle_String_,
) -> pair_const_i8_ptr_Handle_String_ {
    pair_const_i8_ptr_Handle_String_::__Cr_new_i8_array_ref_Handle_String__0_i8_array_ref_Handle_String__ref_155_1b9ed(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_82f74(
    __t1: *const [i8; 70],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_0b5d1(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_2860f(
    __t1: *const [i8; 74],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_cd0ae(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_913dd(
    __t1: *const [i8; 74],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_22ecc(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_34215(
    __t1: *const [i8; 75],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_81710(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_bfde3(
    __t1: *const [i8; 78],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_d3a17(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_1d100(
    __t1: *const [i8; 78],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_5a340(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_HeapNumber_i8_array_ref_Handle_HeapNumber_ref_525_78fc1(
    __t1: *const [i8; 79],
    __t2: Handle_HeapNumber,
) -> pair_const_i8_ptr_Handle_HeapNumber {
    pair_const_i8_ptr_Handle_HeapNumber::__Cr_new_i8_array_ref_Handle_HeapNumber_0_i8_array_ref_Handle_HeapNumber_ref_155_f0a3e(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_1dc5c(
    __t1: *const [i8; 81],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_a8623(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_31de0(
    __t1: *const [i8; 81],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_27fb2(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_42085(
    __t1: *const [i8; 86],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_062f3(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Undefined_i8_array_ref_Handle_Undefined_ref_525_53038(
    __t1: *const [i8; 87],
    __t2: Handle_Undefined,
) -> pair_const_i8_ptr_Handle_Undefined {
    pair_const_i8_ptr_Handle_Undefined::__Cr_new_i8_array_ref_Handle_Undefined_0_i8_array_ref_Handle_Undefined_ref_155_264e2(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Object_i8_array_ref_Handle_Object_ref_525_e9af4(
    __t1: *const [i8; 88],
    __t2: Handle_Object,
) -> pair_const_i8_ptr_Handle_Object {
    pair_const_i8_ptr_Handle_Object::__Cr_new_i8_array_ref_Handle_Object_0_i8_array_ref_Handle_Object_ref_155_10cc3(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Boolean_i8_array_ref_Handle_Boolean_ref_525_c97eb(
    __t1: *const [i8; 89],
    __t2: Handle_Boolean,
) -> pair_const_i8_ptr_Handle_Boolean {
    pair_const_i8_ptr_Handle_Boolean::__Cr_new_i8_array_ref_Handle_Boolean_0_i8_array_ref_Handle_Boolean_ref_155_e6e04(
        __t1, __t2,
    )
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_fc2e8(
    __t1: *const [i8; 89],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_53381(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_9e924(
    __t1: *const [i8; 90],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_a5029(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_i8_array_ref_Handle_Smi_i8_array_ref_Handle_Smi_ref_525_1d341(
    __t1: *const [i8; 93],
    __t2: Handle_Smi,
) -> pair_const_i8_ptr_Handle_Smi {
    pair_const_i8_ptr_Handle_Smi::__Cr_new_i8_array_ref_Handle_Smi_0_i8_array_ref_Handle_Smi_ref_155_a38f2(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_i32_ref(__t1: i32, __t2: i32) -> pair_i32_i32 { pair_i32_i32::new_6aa2(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_StateTransition_ptr_ref_bool_ref(
    __t1: *mut RegexpDFA_State_StateTransition,
    __t2: bool,
) -> pair_StateTransition_ptr_bool {
    pair_StateTransition_ptr_bool::new_3363(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_i32(__t1: i32, __t2: i32) -> pair_i32_i32 {
    pair_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_1c48c(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_Constant(__t1: i32, __t2: Constant) -> pair_i32_Constant {
    pair_i32_Constant::new_i32_ref_Constant_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_IndexValue_ptr_ref_bool_ref(
    __t1: *mut SparseArray_i32_IndexValue,
    __t2: bool,
) -> pair_IndexValue_ptr_bool {
    pair_IndexValue_ptr_bool::new_IndexValue_ptr_ref_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_9ce4(__t1: __wrap_iter_const_i32_ptr, __t2: __wrap_iter_const_i32_ptr) -> pair_dae1 {
    pair_dae1::new_3faf(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_8cef(__t1: __wrap_iter_const_i32_ptr, __t2: __wrap_iter_const_i32_ptr) -> pair_dae1 {
    pair_dae1::new_7c25(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_6101(__t1: __wrap_iter_const_u8_ptr, __t2: __wrap_iter_const_u8_ptr) -> pair_8ac1 {
    pair_8ac1::new_169a(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_ea85(__t1: __wrap_iter_const_u8_ptr, __t2: __wrap_iter_const_u8_ptr) -> pair_8ac1 {
    pair_8ac1::new_150e(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_e36d(
    __t1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __t2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> pair_e701 {
    pair_e701::new_a0e5(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_a822(
    __t1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __t2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> pair_e701 {
    pair_e701::new_df43(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_6961(__t1: __wrap_iter_u8_ptr, __t2: __wrap_iter_u8_ptr) -> pair_e85d {
    pair_e85d::new_1fa1(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_361b(__t1: __wrap_iter_u8_ptr, __t2: __wrap_iter_u8_ptr) -> pair_e85d {
    pair_e85d::new_2a88(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_1c77(__t1: *mut pair_string_Regexp_ptr, __t2: bool) -> pair_pair_string_Regexp_ptr_ptr_bool {
    pair_pair_string_Regexp_ptr_ptr_bool::new_8d51(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_span_const_u8_ba38(
    __t1: span_const_u8,
    __t2: *mut unique_ptr_TestObject,
) -> pair_span_const_u8_9d38 {
    pair_span_const_u8_9d38::new_span_const_u8_87da(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_string_ref_c1ad(
    ret: *mut pair_string_CanonicalTypeIndex,
    __t1: *mut string,
    __t2: *mut CanonicalTypeIndex,
) {
    pair_string_CanonicalTypeIndex::ctor_string_ref_89cc(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_Handle_Smi(ret: *mut pair_string_Handle_Smi, __t1: *mut string, __t2: *mut Handle_Smi) {
    pair_string_Handle_Smi::ctor_string_Handle_Smi_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_9688(__t1: *mut unique_ptr_MaglevCompilationInfo, __t2: *mut *mut Graph) -> pair_70c2 {
    pair_70c2::new_1b34(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_u32_u8(__t1: u32, __t2: u8) -> pair_u32_u8 { pair_u32_u8::new_u32_u8_0(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_Isolate_ptr_ref_LocalContext_ptr(
    __t1: *mut Isolate,
    __t2: *mut LocalContext,
) -> pair_Isolate_ptr_LocalContext_ptr {
    pair_Isolate_ptr_LocalContext_ptr::new_Isolate_ptr_ref_4334(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_e8ecc(
    __t1: SmallMap_3b85_iterator,
    __t2: bool,
) -> __Cr_pair_iterator_bool_cfabd {
    __Cr_pair_iterator_bool_cfabd::new_iterator_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_2460d(
    __t1: SmallMap_3b85_iterator,
    __t2: bool,
) -> __Cr_pair_iterator_bool_cfabd {
    __Cr_pair_iterator_bool_cfabd::new_iterator_bool_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_0b6ef(
    __t1: SmallMap_a279_iterator,
    __t2: bool,
) -> __Cr_pair_iterator_bool_e06eb {
    __Cr_pair_iterator_bool_e06eb::new_iterator_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_efaf1(
    __t1: SmallMap_a279_iterator,
    __t2: bool,
) -> __Cr_pair_iterator_bool_e06eb {
    __Cr_pair_iterator_bool_e06eb::new_iterator_bool_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_SnapshotScopeId_ptr_ref_bool_ref(
    __t1: *mut SnapshotScopeId,
    __t2: bool,
) -> pair_SnapshotScopeId_ptr_bool {
    pair_SnapshotScopeId_ptr_bool::new_beef(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_7d7f(__t1: Handle_String_, __t2: MaybeHandle_String_) -> pair_Handle_String__f3fb {
    pair_Handle_String__f3fb::new_084c(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_Node_ptr_ref(
    __t1: MachineType,
    __t2: *mut crate::src::compiler::node::Node,
) -> pair_MachineType_Node_ptr {
    pair_MachineType_Node_ptr::new_MachineType_Node_ptr_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_MachineType_Node_ptr(
    __t1: MachineType,
    __t2: *mut crate::src::compiler::node::Node,
) -> pair_MachineType_Node_ptr {
    pair_MachineType_Node_ptr::new_MachineType_Node_ptr_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_Tagged_Object_ptr_ref_bool_ref(
    __t1: *mut Tagged_Object,
    __t2: bool,
) -> pair_Tagged_Object_ptr_bool {
    pair_Tagged_Object_ptr_bool::new_Tagged_Object_ptr_ref_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_VirtualMemory_2739(
    ret: *mut pair_VirtualMemory_bce6,
    __t1: *mut VirtualMemory,
    __t2: *mut unique_ptr_BoundedPageAllocator,
) {
    pair_VirtualMemory_bce6::ctor_VirtualMemory_5f6f(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_d2ae(__t1: InstructionOperand, __t2: MachineRepresentation) -> pair_998d {
    pair_998d::new_face(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_VReg_VReg(
    __t1: InstructionSequenceTest_VReg,
    __t2: InstructionSequenceTest_VReg,
) -> pair_VReg_VReg {
    pair_VReg_VReg::new_VReg_VReg_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_LiteralForTest_bool(__t1: LiteralForTest, __t2: bool) -> pair_LiteralForTest_bool {
    pair_LiteralForTest_bool::new_LiteralForTest_bool_0(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_const_i32_i32(__p: *mut pair_const_i32_i32) -> *const i32 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_const_string_CapturedOperation(__p: *mut pair_const_string_CapturedOperation) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_i32_i32_558(__p: *const pair_const_i32_i32) -> *const i32 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_const_string_Value(__p: *const pair_const_string_Value) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_string_unique_ptr_Entry(__p: *const pair_const_string_unique_ptr_Entry) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_string_CanonicalTypeIndex(
        __p: *const pair_const_string_CanonicalTypeIndex,
    ) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_i32_i32(__p: *const pair_i32_i32) -> *const i32 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_string_Value(__p: *const pair_string_Value) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_string_usize(__p: *const pair_string_usize) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_string_ByteSize(__p: *const pair_string_ByteSize) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_CanonicalShuffle_d63e(
        __p: *const pair_CanonicalShuffle_d4f0,
    ) -> *const SimdShuffle_CanonicalShuffle {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_bool_V_BigInt(__p: *mut pair_bool_V_BigInt) -> *mut bool { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_bool_V_Smi(__p: *mut pair_bool_V_Smi) -> *mut bool { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_bool_V_String_(__p: *mut pair_bool_V_String_) -> *mut bool { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_bool_V_Undefined(__p: *mut pair_bool_V_Undefined) -> *mut bool { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_bool_V_Number(__p: *mut pair_bool_V_Number) -> *mut bool { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_const_i32_MutablePage_ptr(__p: *mut pair_const_i32_MutablePage_ptr) -> *const i32 {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_u8_ptr_const_u8_ptr(__p: *mut pair_const_u8_ptr_const_u8_ptr) -> *mut *const u8 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_54641(
        __p: *mut __Cr_pair_i32_Lambda_ptr_a5b87,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_6f5db(
        __p: *mut __Cr_pair_i32_Lambda_ptr_cfd65,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_2f2c2(
        __p: *mut __Cr_pair_i32_Lambda_ptr_54fa1,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_bd15a(
        __p: *mut __Cr_pair_i32_Lambda_ptr_4c677,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_aa08c(
        __p: *mut __Cr_pair_i32_Lambda_ptr_d3a69,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_ea4de(
        __p: *mut __Cr_pair_i32_Lambda_ptr_5a888,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_bee63(
        __p: *mut __Cr_pair_i32_Lambda_ptr_cabd9,
    ) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_0022(__p: *mut pair_a550) -> *mut __hash_map_iterator_bca2 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_5744(__p: *mut pair_b5d2) -> *mut __map_iterator_8192 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_ae64(__p: *mut pair_1a71) -> *mut __map_iterator_c48a { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_8c60(__p: *mut pair_edce) -> *mut __map_iterator_1f0f { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_pair_i32_i32_ptr_bool(__p: *mut pair_pair_i32_i32_ptr_bool) -> *mut *mut pair_i32_i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_0ede(__p: *mut pair_2f46) -> *mut *mut pair_i32_KnaMap_i32_i32_4 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_8e34(__p: *mut pair_70c2) -> *mut unique_ptr_MaglevCompilationInfo { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_Local_Promise_8fdd(__p: *mut pair_Local_Promise_45d0) -> *mut Local_Promise {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_0296(__p: *mut pair_158c) -> *mut DirectHandle_String_ { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_VirtualMemory_0db9(__p: *mut pair_VirtualMemory_bce6) -> *mut VirtualMemory {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_iterator_bool_pair_iterator_bool_ref_563_739f1(
        __p: *mut __Cr_pair_iterator_bool_78ce5,
    ) -> *mut KnaMap_i32_i32_4_iterator {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_iterator_bool_pair_iterator_bool_ref_563_72f4b(
        __p: *mut __Cr_pair_iterator_bool_c36cb,
    ) -> *mut KnaMap_i32_i32_iterator {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_295c(__p: *mut pair_968c) -> *mut WasmModuleSignatureStorage { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_i32_isize(__p: *const pair_i32_isize) -> *const i32 { &raw const (*__p).first }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_i32_i32(__p: *mut pair_const_i32_i32) -> *mut i32 { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_const_string_CapturedOperation(
        __p: *mut pair_const_string_CapturedOperation,
    ) -> *mut TestInstance_CapturedOperation {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_i32_i32_581(__p: *const pair_const_i32_i32) -> *const i32 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_const_string_Value(__p: *const pair_const_string_Value) -> *const Value {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_unique_ptr_Entry(
        __p: *const pair_const_string_unique_ptr_Entry,
    ) -> *const unique_ptr_Entry {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_CanonicalTypeIndex(
        __p: *const pair_const_string_CanonicalTypeIndex,
    ) -> *const CanonicalTypeIndex {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_i32_i32(__p: *const pair_i32_i32) -> *const i32 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_string_Value(__p: *const pair_string_Value) -> *const Value { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_string_usize(__p: *const pair_string_usize) -> *const usize { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_string_ByteSize(__p: *const pair_string_ByteSize) -> *const ByteSize { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_CanonicalShuffle_f720(__p: *const pair_CanonicalShuffle_d4f0) -> *const array_u8_16 {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_bool_V_BigInt(__p: *mut pair_bool_V_BigInt) -> *mut V_BigInt { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_bool_V_Smi(__p: *mut pair_bool_V_Smi) -> *mut V_Smi { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_bool_V_String_(__p: *mut pair_bool_V_String_) -> *mut V_String_ { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_bool_V_Undefined(__p: *mut pair_bool_V_Undefined) -> *mut V_Undefined { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_bool_V_Number(__p: *mut pair_bool_V_Number) -> *mut V_Number { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_const_i32_MutablePage_ptr(__p: *mut pair_const_i32_MutablePage_ptr) -> *mut *mut MutablePage {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_u8_ptr_const_u8_ptr(__p: *mut pair_const_u8_ptr_const_u8_ptr) -> *mut *const u8 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_10db6(
        __p: *mut __Cr_pair_i32_Lambda_ptr_a5b87,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_1bdf8(
        __p: *mut __Cr_pair_i32_Lambda_ptr_cfd65,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_e0609(
        __p: *mut __Cr_pair_i32_Lambda_ptr_54fa1,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_6efde(
        __p: *mut __Cr_pair_i32_Lambda_ptr_4c677,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_ed7bc(
        __p: *mut __Cr_pair_i32_Lambda_ptr_d3a69,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_bb47b(
        __p: *mut __Cr_pair_i32_Lambda_ptr_5a888,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_f6b11(
        __p: *mut __Cr_pair_i32_Lambda_ptr_cabd9,
    ) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_635e(__p: *mut pair_a550) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_d952(__p: *mut pair_b5d2) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_09b5(__p: *mut pair_1a71) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_f582(__p: *mut pair_edce) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_pair_i32_i32_ptr_bool(__p: *mut pair_pair_i32_i32_ptr_bool) -> *mut bool {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_ad12(__p: *mut pair_2f46) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_698d(__p: *mut pair_70c2) -> *mut *mut Graph { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_Local_Promise_61fd(__p: *mut pair_Local_Promise_45d0) -> *mut shared_ptr_WasmStreaming {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_6d31(__p: *mut pair_158c) -> *mut MaybeDirectHandle_String_ { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_VirtualMemory_0b40(__p: *mut pair_VirtualMemory_bce6) -> *mut unique_ptr_BoundedPageAllocator {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_iterator_bool_pair_iterator_bool_ref_586_598d7(
        __p: *mut __Cr_pair_iterator_bool_78ce5,
    ) -> *mut bool {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_iterator_bool_pair_iterator_bool_ref_586_87269(
        __p: *mut __Cr_pair_iterator_bool_c36cb,
    ) -> *mut bool {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_43f4(__p: *mut pair_968c) -> *mut *const FunctionSig { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_i32_isize(__p: *const pair_i32_isize) -> *const isize { &raw const (*__p).second }
}

#[inline]
pub unsafe fn get_0_const_i32_i32(__p: *mut pair_const_i32_i32) -> *const i32 { __get_pair_0::get_const_i32_i32(__p) }

#[inline]
pub unsafe fn get_0_const_string_CapturedOperation(__p: *mut pair_const_string_CapturedOperation) -> *const string {
    __get_pair_0::get_const_string_CapturedOperation(__p)
}

#[inline]
pub unsafe fn get_1_const_i32_i32(__p: *mut pair_const_i32_i32) -> *mut i32 { __get_pair_1::get_const_i32_i32(__p) }

#[inline]
pub unsafe fn get_1_const_string_CapturedOperation(
    __p: *mut pair_const_string_CapturedOperation,
) -> *mut TestInstance_CapturedOperation {
    __get_pair_1::get_const_string_CapturedOperation(__p)
}

#[inline]
pub unsafe fn get_0_const_i32_i32_604(__p: *const pair_const_i32_i32) -> *const i32 {
    __get_pair_0::get_const_i32_i32_558(__p)
}

#[inline]
pub unsafe fn get_0_const_string_Value(__p: *const pair_const_string_Value) -> *const string {
    __get_pair_0::get_const_string_Value(__p)
}

#[inline]
pub unsafe fn get_0_const_string_unique_ptr_Entry(__p: *const pair_const_string_unique_ptr_Entry) -> *const string {
    __get_pair_0::get_const_string_unique_ptr_Entry(__p)
}

#[inline]
pub unsafe fn get_0_const_string_5adc(__p: *const pair_const_string_CanonicalTypeIndex) -> *const string {
    __get_pair_0::get_const_string_CanonicalTypeIndex(__p)
}

#[inline]
pub unsafe fn get_0_i32_i32(__p: *const pair_i32_i32) -> *const i32 { __get_pair_0::get_i32_i32(__p) }

#[inline]
pub unsafe fn get_0_string_Value(__p: *const pair_string_Value) -> *const string { __get_pair_0::get_string_Value(__p) }

#[inline]
pub unsafe fn get_0_string_usize(__p: *const pair_string_usize) -> *const string { __get_pair_0::get_string_usize(__p) }

#[inline]
pub unsafe fn get_0_string_ByteSize(__p: *const pair_string_ByteSize) -> *const string {
    __get_pair_0::get_string_ByteSize(__p)
}

#[inline]
pub unsafe fn get_0_f233(__p: *const pair_CanonicalShuffle_d4f0) -> *const SimdShuffle_CanonicalShuffle {
    __get_pair_0::get_CanonicalShuffle_d63e(__p)
}

#[inline]
pub unsafe fn get_1_const_i32_i32_604(__p: *const pair_const_i32_i32) -> *const i32 {
    __get_pair_1::get_const_i32_i32_581(__p)
}

#[inline]
pub unsafe fn get_1_const_string_Value(__p: *const pair_const_string_Value) -> *const Value {
    __get_pair_1::get_const_string_Value(__p)
}

#[inline]
pub unsafe fn get_1_const_string_unique_ptr_Entry(
    __p: *const pair_const_string_unique_ptr_Entry,
) -> *const unique_ptr_Entry {
    __get_pair_1::get_const_string_unique_ptr_Entry(__p)
}

#[inline]
pub unsafe fn get_1_const_string_767f(__p: *const pair_const_string_CanonicalTypeIndex) -> *const CanonicalTypeIndex {
    __get_pair_1::get_const_string_CanonicalTypeIndex(__p)
}

#[inline]
pub unsafe fn get_1_i32_i32(__p: *const pair_i32_i32) -> *const i32 { __get_pair_1::get_i32_i32(__p) }

#[inline]
pub unsafe fn get_1_string_Value(__p: *const pair_string_Value) -> *const Value { __get_pair_1::get_string_Value(__p) }

#[inline]
pub unsafe fn get_1_string_usize(__p: *const pair_string_usize) -> *const usize { __get_pair_1::get_string_usize(__p) }

#[inline]
pub unsafe fn get_1_string_ByteSize(__p: *const pair_string_ByteSize) -> *const ByteSize {
    __get_pair_1::get_string_ByteSize(__p)
}

#[inline]
pub unsafe fn get_1_0ff9(__p: *const pair_CanonicalShuffle_d4f0) -> *const array_u8_16 {
    __get_pair_1::get_CanonicalShuffle_f720(__p)
}

#[inline]
pub unsafe fn get_0_bool_V_BigInt(__p: *mut pair_bool_V_BigInt) -> *mut bool { __get_pair_0::get_bool_V_BigInt(__p) }

#[inline]
pub unsafe fn get_0_bool_V_Smi(__p: *mut pair_bool_V_Smi) -> *mut bool { __get_pair_0::get_bool_V_Smi(__p) }

#[inline]
pub unsafe fn get_0_bool_V_String_(__p: *mut pair_bool_V_String_) -> *mut bool { __get_pair_0::get_bool_V_String_(__p) }

#[inline]
pub unsafe fn get_0_bool_V_Undefined(__p: *mut pair_bool_V_Undefined) -> *mut bool {
    __get_pair_0::get_bool_V_Undefined(__p)
}

#[inline]
pub unsafe fn get_0_bool_V_Number(__p: *mut pair_bool_V_Number) -> *mut bool { __get_pair_0::get_bool_V_Number(__p) }

#[inline]
pub unsafe fn get_0_const_i32_MutablePage_ptr(__p: *mut pair_const_i32_MutablePage_ptr) -> *const i32 {
    __get_pair_0::get_const_i32_MutablePage_ptr(__p)
}

#[inline]
pub unsafe fn get_0_const_u8_ptr_const_u8_ptr(__p: *mut pair_const_u8_ptr_const_u8_ptr) -> *mut *const u8 {
    __get_pair_0::get_const_u8_ptr_const_u8_ptr(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_39c06(
    __p: *mut __Cr_pair_i32_Lambda_ptr_a5b87,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_54641(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_6ad26(
    __p: *mut __Cr_pair_i32_Lambda_ptr_cfd65,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_6f5db(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4538f(
    __p: *mut __Cr_pair_i32_Lambda_ptr_54fa1,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_2f2c2(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_8a5c3(
    __p: *mut __Cr_pair_i32_Lambda_ptr_4c677,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_bd15a(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4d703(
    __p: *mut __Cr_pair_i32_Lambda_ptr_d3a69,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_aa08c(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_61fcd(
    __p: *mut __Cr_pair_i32_Lambda_ptr_5a888,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_ea4de(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_7dff6(
    __p: *mut __Cr_pair_i32_Lambda_ptr_cabd9,
) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_bee63(__p)
}

#[inline]
pub unsafe fn get_0_a937(__p: *mut pair_a550) -> *mut __hash_map_iterator_bca2 { __get_pair_0::get_0022(__p) }

#[inline]
pub unsafe fn get_0_d3a1(__p: *mut pair_b5d2) -> *mut __map_iterator_8192 { __get_pair_0::get_5744(__p) }

#[inline]
pub unsafe fn get_0_ab80(__p: *mut pair_1a71) -> *mut __map_iterator_c48a { __get_pair_0::get_ae64(__p) }

#[inline]
pub unsafe fn get_0_bfc7(__p: *mut pair_edce) -> *mut __map_iterator_1f0f { __get_pair_0::get_8c60(__p) }

#[inline]
pub unsafe fn get_0_pair_i32_i32_ptr_bool(__p: *mut pair_pair_i32_i32_ptr_bool) -> *mut *mut pair_i32_i32 {
    __get_pair_0::get_pair_i32_i32_ptr_bool(__p)
}

#[inline]
pub unsafe fn get_0_1746(__p: *mut pair_2f46) -> *mut *mut pair_i32_KnaMap_i32_i32_4 { __get_pair_0::get_0ede(__p) }

#[inline]
pub unsafe fn get_0_c04c(__p: *mut pair_70c2) -> *mut unique_ptr_MaglevCompilationInfo { __get_pair_0::get_8e34(__p) }

#[inline]
pub unsafe fn get_0_Local_Promise_2bd7(__p: *mut pair_Local_Promise_45d0) -> *mut Local_Promise {
    __get_pair_0::get_Local_Promise_8fdd(__p)
}

#[inline]
pub unsafe fn get_0_9a66(__p: *mut pair_158c) -> *mut DirectHandle_String_ { __get_pair_0::get_0296(__p) }

#[inline]
pub unsafe fn get_0_VirtualMemory_9423(__p: *mut pair_VirtualMemory_bce6) -> *mut VirtualMemory {
    __get_pair_0::get_VirtualMemory_0db9(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_48e62(
    __p: *mut __Cr_pair_iterator_bool_78ce5,
) -> *mut KnaMap_i32_i32_4_iterator {
    __get_pair_0::__Cr_get_iterator_bool_pair_iterator_bool_ref_563_739f1(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_iterator_bool_pair_iterator_bool_ref_610_61a0e(
    __p: *mut __Cr_pair_iterator_bool_c36cb,
) -> *mut KnaMap_i32_i32_iterator {
    __get_pair_0::__Cr_get_iterator_bool_pair_iterator_bool_ref_563_72f4b(__p)
}

#[inline]
pub unsafe fn get_0_00ea(__p: *mut pair_968c) -> *mut WasmModuleSignatureStorage { __get_pair_0::get_295c(__p) }

#[inline]
pub unsafe fn get_1_bool_V_BigInt(__p: *mut pair_bool_V_BigInt) -> *mut V_BigInt {
    __get_pair_1::get_bool_V_BigInt(__p)
}

#[inline]
pub unsafe fn get_1_bool_V_Smi(__p: *mut pair_bool_V_Smi) -> *mut V_Smi { __get_pair_1::get_bool_V_Smi(__p) }

#[inline]
pub unsafe fn get_1_bool_V_String_(__p: *mut pair_bool_V_String_) -> *mut V_String_ {
    __get_pair_1::get_bool_V_String_(__p)
}

#[inline]
pub unsafe fn get_1_bool_V_Undefined(__p: *mut pair_bool_V_Undefined) -> *mut V_Undefined {
    __get_pair_1::get_bool_V_Undefined(__p)
}

#[inline]
pub unsafe fn get_1_bool_V_Number(__p: *mut pair_bool_V_Number) -> *mut V_Number {
    __get_pair_1::get_bool_V_Number(__p)
}

#[inline]
pub unsafe fn get_1_const_i32_MutablePage_ptr(__p: *mut pair_const_i32_MutablePage_ptr) -> *mut *mut MutablePage {
    __get_pair_1::get_const_i32_MutablePage_ptr(__p)
}

#[inline]
pub unsafe fn get_1_const_u8_ptr_const_u8_ptr(__p: *mut pair_const_u8_ptr_const_u8_ptr) -> *mut *const u8 {
    __get_pair_1::get_const_u8_ptr_const_u8_ptr(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_ab6e3(
    __p: *mut __Cr_pair_i32_Lambda_ptr_a5b87,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_1af33 {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_10db6(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_48cd4(
    __p: *mut __Cr_pair_i32_Lambda_ptr_cfd65,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_b13ff {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_1bdf8(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_e1e1e(
    __p: *mut __Cr_pair_i32_Lambda_ptr_54fa1,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_3700d {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_e0609(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_0183a(
    __p: *mut __Cr_pair_i32_Lambda_ptr_4c677,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_874e6 {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_6efde(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_9d0f7(
    __p: *mut __Cr_pair_i32_Lambda_ptr_d3a69,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_14a78 {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_ed7bc(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_4f305(
    __p: *mut __Cr_pair_i32_Lambda_ptr_5a888,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_27e1b {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_bb47b(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_610_b6b7b(
    __p: *mut __Cr_pair_i32_Lambda_ptr_cabd9,
) -> *mut *mut internal_LocalHeap_ExecuteWhileParked_Lambda_Lambda_88_16247 {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_f6b11(__p)
}

#[inline]
pub unsafe fn get_1_b7d5(__p: *mut pair_a550) -> *mut bool { __get_pair_1::get_635e(__p) }

#[inline]
pub unsafe fn get_1_3e79(__p: *mut pair_b5d2) -> *mut bool { __get_pair_1::get_d952(__p) }

#[inline]
pub unsafe fn get_1_98a2(__p: *mut pair_1a71) -> *mut bool { __get_pair_1::get_09b5(__p) }

#[inline]
pub unsafe fn get_1_335f(__p: *mut pair_edce) -> *mut bool { __get_pair_1::get_f582(__p) }

#[inline]
pub unsafe fn get_1_pair_i32_i32_ptr_bool(__p: *mut pair_pair_i32_i32_ptr_bool) -> *mut bool {
    __get_pair_1::get_pair_i32_i32_ptr_bool(__p)
}

#[inline]
pub unsafe fn get_1_562e(__p: *mut pair_2f46) -> *mut bool { __get_pair_1::get_ad12(__p) }

#[inline]
pub unsafe fn get_1_1c9f(__p: *mut pair_70c2) -> *mut *mut Graph { __get_pair_1::get_698d(__p) }

#[inline]
pub unsafe fn get_1_Local_Promise_4e4f(__p: *mut pair_Local_Promise_45d0) -> *mut shared_ptr_WasmStreaming {
    __get_pair_1::get_Local_Promise_61fd(__p)
}

#[inline]
pub unsafe fn get_1_62ed(__p: *mut pair_158c) -> *mut MaybeDirectHandle_String_ { __get_pair_1::get_6d31(__p) }

#[inline]
pub unsafe fn get_1_VirtualMemory_a71e(__p: *mut pair_VirtualMemory_bce6) -> *mut unique_ptr_BoundedPageAllocator {
    __get_pair_1::get_VirtualMemory_0b40(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_354eb(
    __p: *mut __Cr_pair_iterator_bool_78ce5,
) -> *mut bool {
    __get_pair_1::__Cr_get_iterator_bool_pair_iterator_bool_ref_586_598d7(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_iterator_bool_pair_iterator_bool_ref_610_0b9f4(
    __p: *mut __Cr_pair_iterator_bool_c36cb,
) -> *mut bool {
    __get_pair_1::__Cr_get_iterator_bool_pair_iterator_bool_ref_586_87269(__p)
}

#[inline]
pub unsafe fn get_1_c981(__p: *mut pair_968c) -> *mut *const FunctionSig { __get_pair_1::get_43f4(__p) }

#[inline]
pub unsafe fn get_0_i32_isize(__p: *const pair_i32_isize) -> *const i32 { __get_pair_0::get_i32_isize(__p) }

#[inline]
pub unsafe fn get_1_i32_isize(__p: *const pair_i32_isize) -> *const isize { __get_pair_1::get_i32_isize(__p) }
