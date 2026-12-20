//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec, SyntheticModuleKind,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Object, Local_SharedArrayBuffer, Local_String_, MaybeLocal_Object, MaybeLocal_SharedArrayBuffer,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_u32};
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::Global_Module;
use crate::include::v8_platform::IdleTask;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__functional::function::__policy_storage;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::absl_AnyInvocable_fn_1c00c;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::ConstOrV_Word32_u32;
use crate::src::copies::lib::__memory::unique_ptr::{
    default_delete_IdleTask, default_delete_MemoryAllocator, unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask,
    unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_usize_1501;
use crate::src::copies::lib::__utility::pair::pair_usize_i32;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::tuple::{tuple_bool, tuple_i32, tuple_u32};
use crate::src::debug::debug_coverage::Coverage;
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_Map, Handle_String_, Handle_WasmExportedFunction,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::regexp::regexp_flags::Flag;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::zone::zone_segment::Segment;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_240_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_shared_ptr_TestInfo_012c5, __Cr_shared_ptr_TestInfo_01db1, __Cr_shared_ptr_TestInfo_03b8b,
    __Cr_shared_ptr_TestInfo_22a01, __Cr_shared_ptr_TestInfo_26190, __Cr_shared_ptr_TestInfo_292c7,
    __Cr_shared_ptr_TestInfo_32115, __Cr_shared_ptr_TestInfo_36875, __Cr_shared_ptr_TestInfo_42626,
    __Cr_shared_ptr_TestInfo_47978, __Cr_shared_ptr_TestInfo_48e9b, __Cr_shared_ptr_TestInfo_4a05c,
    __Cr_shared_ptr_TestInfo_58c94, __Cr_shared_ptr_TestInfo_70141, __Cr_shared_ptr_TestInfo_89a4d,
    __Cr_shared_ptr_TestInfo_8fbc1, __Cr_shared_ptr_TestInfo_906d9, __Cr_shared_ptr_TestInfo_99cfa,
    __Cr_shared_ptr_TestInfo_9a36f, __Cr_shared_ptr_TestInfo_a4087, __Cr_shared_ptr_TestInfo_a4fb9,
    __Cr_shared_ptr_TestInfo_ac99e, __Cr_shared_ptr_TestInfo_ace03, __Cr_shared_ptr_TestInfo_acf37,
    __Cr_shared_ptr_TestInfo_b1149, __Cr_shared_ptr_TestInfo_b693c, __Cr_shared_ptr_TestInfo_d00de,
    __Cr_shared_ptr_TestInfo_d1edd, __Cr_shared_ptr_TestInfo_dd7a5, __Cr_shared_ptr_TestInfo_e090a,
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_ConcurrentAllocationThread, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_u32,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_HeapObjectHeader_ptr_bool, pair_LocationOperand_LocationOperand, pair_f64_usize, pair_fn_const_void_ptr,
    pair_span_const_u8_9d38, pair_string_Regexp_ptr, pair_u32_string,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_Edge;
use crate::test_::unittests::copies::lib::list::{
    list_24c3, list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77,
    list_ff33, list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_016c, tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1,
    tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_ParameterType_i32,
    tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_a178, tuple_array_i32_4, tuple_b38f,
    tuple_bool_bool, tuple_c20e, tuple_ce01, tuple_cefd, tuple_d5eb, tuple_d73d, tuple_e895, tuple_f64, tuple_f893,
    tuple_fff1, tuple_i32_TestCaseData, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_string,
    tuple_string_CopyableAny, tuple_string_string, tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType,
    tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_f37d,
    Matcher_i32_ref, Matcher_u16_ref, Matcher_u32_ref, Matcher_u8_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, ParameterizedTestSuiteInfo_35d5_InstantiationInfo, ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo, ParameterizedTestSuiteInfo_86e2_InstantiationInfo, ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ParameterizedTestSuiteInfo_9090_InstantiationInfo, ParameterizedTestSuiteInfo_9591_InstantiationInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo, ParameterizedTestSuiteInfo_a031_InstantiationInfo, ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo, ParameterizedTestSuiteInfo_cc61_InstantiationInfo, ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo, ParameterizedTestSuiteInfo_e22d_InstantiationInfo, ParameterizedTestSuiteInfo_e542_InstantiationInfo,
ParameterizedTestSuiteInfo_ee71_InstantiationInfo, ParameterizedTestSuiteInfo_f291_InstantiationInfo};
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
use crate::test_::unittests::objects::managed_unittest::DeleteCounter;
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherDescriberInterface, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::re2::src::re2::dfa::{DFA_State, DFA_Workq};
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::{Prefilter, Prefilter_Info};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_4b31b(
    __x: *mut *mut ChunkSource_Chunk,
    __y: *mut *mut ChunkSource_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Value_ptr_Value_ptr_ref_Value_ptr_ref_41_39d7e(__x: *mut *mut Value, __y: *mut *mut Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AnyInvocable_fn_ptr(
    __x: *mut *mut absl_AnyInvocable_fn_1c00c,
    __y: *mut *mut absl_AnyInvocable_fn_1c00c,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_5fddf(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate) -> bool>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate) -> bool>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_ptr_ptr(__x: *mut *mut *const string, __y: *mut *mut *const string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6658(
    __x: *mut *mut *const MatcherDescriberInterface,
    __y: *mut *mut *const MatcherDescriberInterface,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TestInfo_ptr_ptr(__x: *mut *mut *const TestInfo, __y: *mut *mut *const TestInfo) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_u8_ptr(__x: *mut *const u8, __y: *mut *const u8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotSourceScopeData_ptr_ptr_SnapshotSourceScopeData_ptr_ptr_ref_SnapshotSou_64660(
    __x: *mut *mut *const SnapshotSourceScopeData,
    __y: *mut *mut *const SnapshotSourceScopeData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapGraphEdge_ptr_ptr(__x: *mut *mut *const HeapGraphEdge, __y: *mut *mut *const HeapGraphEdge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Operator_ptr_ptr(__x: *mut *mut *const Operator, __y: *mut *mut *const Operator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SubType_ptr_ptr(__x: *mut *mut *const SubType, __y: *mut *mut *const SubType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_void_ptr_ptr(__x: *mut *mut *const rt::c_void, __y: *mut *mut *const rt::c_void) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Block_ptr(__x: *mut *mut Block, __y: *mut *mut Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Allocation_ptr(
    __x: *mut *mut TestAllocationSampler_Allocation,
    __y: *mut *mut TestAllocationSampler_Allocation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d365(
    __x: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
    __y: *mut *mut BasicCrossThreadPersistent_GCed_69a7,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6e4c(
    __x: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
    __y: *mut *mut BasicCrossThreadPersistent_GCed_e4e9,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6b1c(__x: *mut *mut BasicMember_GCed_50b4, __y: *mut *mut BasicMember_GCed_50b4) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_edf4(
    __x: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __y: *mut *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c324(
    __x: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __y: *mut *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_cc04(
    __x: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __y: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_63ba(
    __x: *mut *mut BasicPersistent_EphemeronKey_9f7d,
    __y: *mut *mut BasicPersistent_EphemeronKey_9f7d,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_HeapObjectHeader_ptr_ptr(
    __x: *mut *mut *mut HeapObjectHeader,
    __y: *mut *mut *mut HeapObjectHeader,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_CopyableAny_ptr(__x: *mut *mut CopyableAny, __y: *mut *mut CopyableAny) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DictionaryEntry_string_ptr(
    __x: *mut *mut DictionaryEntry_string,
    __y: *mut *mut DictionaryEntry_string,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DictionaryEntry_vector_i32_ptr(
    __x: *mut *mut DictionaryEntry_vector_i32,
    __y: *mut *mut DictionaryEntry_vector_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DictionaryEntry_vector_u8_ptr(
    __x: *mut *mut DictionaryEntry_vector_u8,
    __y: *mut *mut DictionaryEntry_vector_u8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DictionaryEntry_vector_u16_ptr(
    __x: *mut *mut DictionaryEntry_vector_u16,
    __y: *mut *mut DictionaryEntry_vector_u16,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ElementOfImplCorpusType_ptr(
    __x: *mut *mut ElementOfImplCorpusType,
    __y: *mut *mut ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FilePathAndData_ptr(__x: *mut *mut FilePathAndData, __y: *mut *mut FilePathAndData) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FuzzTest_ptr_ptr(__x: *mut *mut *mut FuzzTest, __y: *mut *mut *mut FuzzTest) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Input_ptr_ptr(
    __x: *mut *mut *mut FuzzTestFuzzerImpl_Input,
    __y: *mut *mut *mut FuzzTestFuzzerImpl_Input,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Input_ptr(__x: *mut *mut FuzzTestFuzzerImpl_Input, __y: *mut *mut FuzzTestFuzzerImpl_Input) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Input(__x: *mut FuzzTestFuzzerImpl_Input, __y: *mut FuzzTestFuzzerImpl_Input) {
    let mut t = FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__x);
    let ___t = rt::guard(&raw mut t);
    FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_9045d(__x, __y);
    FuzzTestFuzzerImpl_Input::internal_op_assign_Input_ref_9045d(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Edge_ptr(__x: *mut *mut RegexpDFA_Edge, __y: *mut *mut RegexpDFA_Edge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Edge(__x: *mut RegexpDFA_Edge, __y: *mut RegexpDFA_Edge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_State_ptr(__x: *mut *mut RegexpDFA_State, __y: *mut *mut RegexpDFA_State) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StateTransition_ptr(
    __x: *mut *mut RegexpDFA_State_StateTransition,
    __y: *mut *mut RegexpDFA_State_StateTransition,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StateTransition(
    __x: *mut RegexpDFA_State_StateTransition,
    __y: *mut RegexpDFA_State_StateTransition,
) {
    let mut t = RegexpDFA_State_StateTransition::new(__x);
    let ___t = rt::guard(&raw mut t);
    RegexpDFA_State_StateTransition::op_assign(__x, __y);
    RegexpDFA_State_StateTransition::op_assign(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_ASTNode_ptr_ptr(__x: *mut *mut *mut ASTNode, __y: *mut *mut *mut ASTNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ASTNode_ptr(__x: *mut *mut ASTNode, __y: *mut *mut ASTNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IRObject_ptr(__x: *mut *mut IRObject, __y: *mut *mut IRObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_State_ptr_ptr_ptr(__x: *mut *mut *mut *mut DFA_State, __y: *mut *mut *mut *mut DFA_State) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Workq_ptr(__x: *mut *mut DFA_Workq, __y: *mut *mut DFA_Workq) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Frame_ptr(__x: *mut *mut Frame, __y: *mut *mut Frame) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Thread_ptr_ptr(__x: *mut *mut *mut NFA_Thread, __y: *mut *mut *mut NFA_Thread) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Prefilter_ptr_ptr(__x: *mut *mut *mut Prefilter, __y: *mut *mut *mut Prefilter) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Info_ptr(__x: *mut *mut Prefilter_Info, __y: *mut *mut Prefilter_Info) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry_ptr(__x: *mut *mut PrefilterTree_Entry, __y: *mut *mut PrefilterTree_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Inst_ptr(__x: *mut *mut Prog_Inst, __y: *mut *mut Prog_Inst) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RE2_ptr_ptr(__x: *mut *mut *mut RE2, __y: *mut *mut *mut RE2) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Regexp_ptr_ptr(__x: *mut *mut *mut Regexp, __y: *mut *mut *mut Regexp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Regexp_ptr(__x: *mut *mut Regexp, __y: *mut *mut Regexp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RuneRange_ptr(__x: *mut *mut RuneRange, __y: *mut *mut RuneRange) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IndexValue(__x: *mut SparseArray_i32_IndexValue, __y: *mut SparseArray_i32_IndexValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SparseArray_Thread_ptr_ptr(
    __x: *mut *mut SparseArray_Thread_ptr,
    __y: *mut *mut SparseArray_Thread_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Splice_ptr(__x: *mut *mut Splice, __y: *mut *mut Splice) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WalkState_bool_ptr_ptr(__x: *mut *mut *mut WalkState_bool, __y: *mut *mut *mut WalkState_bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WalkState_i32_ptr_ptr(__x: *mut *mut *mut WalkState_i32, __y: *mut *mut *mut WalkState_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WalkState_Frag_ptr_ptr(__x: *mut *mut *mut WalkState_Frag, __y: *mut *mut *mut WalkState_Frag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WalkState_Info_ptr_ptr_ptr(
    __x: *mut *mut *mut WalkState_Info_ptr,
    __y: *mut *mut *mut WalkState_Info_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WalkState_Regexp_ptr_ptr_ptr(
    __x: *mut *mut *mut WalkState_Regexp_ptr,
    __y: *mut *mut *mut WalkState_Regexp_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_i16_ptr(__x: *mut *mut i16, __y: *mut *mut i16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3ccb(__x: *mut __tree_const_iterator_usize_1501, __y: *mut __tree_const_iterator_usize_1501) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_array_i32_4_ptr(__x: *mut *mut array_i32_4, __y: *mut *mut array_i32_4) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_array_u8_16_ptr(__x: *mut *mut array_u8_16, __y: *mut *mut array_u8_16) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_default_delete_IdleTask(__x: *mut default_delete_IdleTask, __y: *mut default_delete_IdleTask) {}

#[inline]
pub unsafe fn swap_default_delete_MemoryAllocator(
    __x: *mut default_delete_MemoryAllocator,
    __y: *mut default_delete_MemoryAllocator,
) {
}

#[inline]
pub unsafe fn swap_list_CopyableAny_ptr(__x: *mut *mut list_CopyableAny, __y: *mut *mut list_CopyableAny) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_list_ElementOfImplCorpusType_ptr(
    __x: *mut *mut list_ElementOfImplCorpusType,
    __y: *mut *mut list_ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_list_i32_ptr(__x: *mut *mut list_i32, __y: *mut *mut list_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_list_tuple_i8_ptr(__x: *mut *mut list_tuple_i8, __y: *mut *mut list_tuple_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_5a80(__x: *mut *mut list_db77, __y: *mut *mut list_db77) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e6d9(
    __x: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
    __y: *mut *mut list_tuple_ElementOfImplCorpusType_u8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f0ff(__x: *mut *mut list_6dd3, __y: *mut *mut list_6dd3) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ce62(__x: *mut *mut list_tuple_string_CopyableAny, __y: *mut *mut list_tuple_string_CopyableAny) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0f0e(__x: *mut *mut list_ff33, __y: *mut *mut list_ff33) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_411b(__x: *mut *mut list_98dd, __y: *mut *mut list_98dd) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ef92(__x: *mut *mut list_c7b7, __y: *mut *mut list_c7b7) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f9a3(__x: *mut *mut list_c801, __y: *mut *mut list_c801) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_49b3(
    __x: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
    __y: *mut *mut list_tuple_u8_ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e257(__x: *mut *mut list_24c3, __y: *mut *mut list_24c3) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_map_i32_i32_ptr(__x: *mut *mut map_i32_i32, __y: *mut *mut map_i32_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_optional_ASTNode_ptr(__x: *mut *mut optional_ASTNode, __y: *mut *mut optional_ASTNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_338f(__x: *mut *mut pair_HeapObjectHeader_ptr_bool, __y: *mut *mut pair_HeapObjectHeader_ptr_bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_f64_usize_ptr(__x: *mut *mut pair_f64_usize, __y: *mut *mut pair_f64_usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_be26(__x: *mut *mut pair_span_const_u8_9d38, __y: *mut *mut pair_span_const_u8_9d38) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_Regexp_ptr_ptr(
    __x: *mut *mut pair_string_Regexp_ptr,
    __y: *mut *mut pair_string_Regexp_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_u32_string_ptr(__x: *mut *mut pair_u32_string, __y: *mut *mut pair_u32_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_usize_i32_ptr(__x: *mut *mut pair_usize_i32, __y: *mut *mut pair_usize_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b39a(
    __x: *mut *mut pair_LocationOperand_LocationOperand,
    __y: *mut *mut pair_LocationOperand_LocationOperand,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_fn_const_void_ptr_ptr(
    __x: *mut *mut pair_fn_const_void_ptr,
    __y: *mut *mut pair_fn_const_void_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_86359(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_32115,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_32115,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_00d53(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_48e9b,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_48e9b,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_a983f(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_a4087,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_a4087,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_7fb3d(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_ace03,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_ace03,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_69b28(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_e1c50,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_e1c50,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_cf5e9(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_e090a,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_e090a,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_e6b0f(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_70141,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_70141,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_866c1(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_d1edd,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_d1edd,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_2da4f(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_dd7a5,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_9791d(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_292c7,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_292c7,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_de94c(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_b1149,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_b1149,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_05f12(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_58c94,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_58c94,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_fce2d(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_47978,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_47978,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_c3185(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_a4fb9,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_5750b(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_8fbc1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_54e9c(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_acf37,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_acf37,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_efabc(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_e733f,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_e733f,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_b01c2(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_906d9,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_906d9,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_29a00(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_36875,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_36875,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_bdc8e(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_ac99e,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_ac99e,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_8590c(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_d00de,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_d00de,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_7266e(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_03b8b,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_03b8b,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_2a5ab(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_f29e3,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_f29e3,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_7cde7(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_01db1,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_01db1,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_0f421(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_26190,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_26190,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_6c868(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_99cfa,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_99cfa,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_c20fa(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_9a36f,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_9a36f,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_b22f2(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_89a4d,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_89a4d,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_8aa49(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_22a01,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_22a01,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_b3973(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_b693c,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_b693c,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_c894f(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_42626,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_42626,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_a0266(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_4a05c,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_4a05c,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_shared_ptr_TestInfo_ptr_shared_ptr_TestInfo_ptr_ref_shared_ptr_TestInfo_55f8b(
    __x: *mut *mut __Cr_shared_ptr_TestInfo_012c5,
    __y: *mut *mut __Cr_shared_ptr_TestInfo_012c5,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_bool_bool_ptr(__x: *mut *mut tuple_bool_bool, __y: *mut *mut tuple_bool_bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_bool_ptr(__x: *mut *mut tuple_bool, __y: *mut *mut tuple_bool) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i8_ptr(__x: *mut *mut tuple_i8, __y: *mut *mut tuple_i8) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_f64_ptr(__x: *mut *mut tuple_f64, __y: *mut *mut tuple_f64) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9810(__x: *mut *mut tuple_CopyableAny_7dda, __y: *mut *mut tuple_CopyableAny_7dda) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ee33(__x: *mut *mut tuple_CopyableAny_aefe, __y: *mut *mut tuple_CopyableAny_aefe) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9cc2(__x: *mut *mut tuple_CopyableAny_CopyableAny, __y: *mut *mut tuple_CopyableAny_CopyableAny) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_CopyableAny_ptr(__x: *mut *mut tuple_CopyableAny, __y: *mut *mut tuple_CopyableAny) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6639(__x: *mut *mut tuple_b38f, __y: *mut *mut tuple_b38f) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3b95(__x: *mut *mut tuple_1705, __y: *mut *mut tuple_1705) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0f69(__x: *mut *mut tuple_c20e, __y: *mut *mut tuple_c20e) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ff34(__x: *mut *mut tuple_5abf, __y: *mut *mut tuple_5abf) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1c08(__x: *mut *mut tuple_8723, __y: *mut *mut tuple_8723) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c109(__x: *mut *mut tuple_59c5, __y: *mut *mut tuple_59c5) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_75d5(__x: *mut *mut tuple_cefd, __y: *mut *mut tuple_cefd) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9425(__x: *mut *mut tuple_225c, __y: *mut *mut tuple_225c) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_8d54(__x: *mut *mut tuple_292b, __y: *mut *mut tuple_292b) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_510d(
    __x: *mut *mut tuple_ElementOfImplCorpusType_u8,
    __y: *mut *mut tuple_ElementOfImplCorpusType_u8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6e9e(__x: *mut *mut tuple_ElementOfImplCorpusType, __y: *mut *mut tuple_ElementOfImplCorpusType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_db81(
    __x: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __y: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i32_i32_tuple_i32_ptr(
    __x: *mut *mut tuple_i32_i32_tuple_i32,
    __y: *mut *mut tuple_i32_i32_tuple_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i32_i32_vector_u8_bool_ptr(
    __x: *mut *mut tuple_i32_i32_vector_u8_bool,
    __y: *mut *mut tuple_i32_i32_vector_u8_bool,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i32_i32_vector_u8_ptr(
    __x: *mut *mut tuple_i32_i32_vector_u8,
    __y: *mut *mut tuple_i32_i32_vector_u8,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i32_TestCaseData_ptr(
    __x: *mut *mut tuple_i32_TestCaseData,
    __y: *mut *mut tuple_i32_TestCaseData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_i32_ptr(__x: *mut *mut tuple_i32, __y: *mut *mut tuple_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_array_i32_4_ptr(__x: *mut *mut tuple_array_i32_4, __y: *mut *mut tuple_array_i32_4) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_list_CopyableAny_ptr(
    __x: *mut *mut tuple_list_CopyableAny,
    __y: *mut *mut tuple_list_CopyableAny,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_list_i32_list_i32_ptr(
    __x: *mut *mut tuple_list_i32_list_i32,
    __y: *mut *mut tuple_list_i32_list_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7e81(__x: *mut *mut tuple_fff1, __y: *mut *mut tuple_fff1) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e2ba(
    __x: *mut *mut tuple_list_tuple_string_CopyableAny,
    __y: *mut *mut tuple_list_tuple_string_CopyableAny,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a48a(__x: *mut *mut tuple_4b37, __y: *mut *mut tuple_4b37) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1c88(__x: *mut *mut tuple_7018, __y: *mut *mut tuple_7018) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_83df(__x: *mut *mut tuple_a178, __y: *mut *mut tuple_a178) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1217(__x: *mut *mut tuple_5bd2, __y: *mut *mut tuple_5bd2) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_039a(__x: *mut *mut tuple_44cc, __y: *mut *mut tuple_44cc) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_string_CopyableAny_ptr(
    __x: *mut *mut tuple_string_CopyableAny,
    __y: *mut *mut tuple_string_CopyableAny,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_string_string_ptr(__x: *mut *mut tuple_string_string, __y: *mut *mut tuple_string_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_string_ptr(__x: *mut *mut tuple_string, __y: *mut *mut tuple_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fea6(__x: *mut *mut tuple_8356, __y: *mut *mut tuple_8356) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_tuple_CopyableAny_ptr(
    __x: *mut *mut tuple_tuple_CopyableAny,
    __y: *mut *mut tuple_tuple_CopyableAny,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_89a3(
    __x: *mut *mut tuple_tuple_ElementOfImplCorpusType,
    __y: *mut *mut tuple_tuple_ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0f0b(__x: *mut *mut tuple_59d1, __y: *mut *mut tuple_59d1) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_715b(__x: *mut *mut tuple_07ea, __y: *mut *mut tuple_07ea) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f2a3(__x: *mut *mut tuple_e895, __y: *mut *mut tuple_e895) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0e51(__x: *mut *mut tuple_7caf, __y: *mut *mut tuple_7caf) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_8749(__x: *mut *mut tuple_8365, __y: *mut *mut tuple_8365) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9bda(__x: *mut *mut tuple_d73d, __y: *mut *mut tuple_d73d) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0da6(__x: *mut *mut tuple_f893, __y: *mut *mut tuple_f893) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_variant_Flag_Flag_ptr(
    __x: *mut *mut tuple_variant_Flag_Flag,
    __y: *mut *mut tuple_variant_Flag_Flag,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_vector_i32_i32_ptr(__x: *mut *mut tuple_vector_i32_i32, __y: *mut *mut tuple_vector_i32_i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2ae9(
    __x: *mut *mut tuple_u8_ElementOfImplCorpusType,
    __y: *mut *mut tuple_u8_ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_u32_ptr(__x: *mut *mut tuple_u32, __y: *mut *mut tuple_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9081(__x: *mut *mut tuple_d5eb, __y: *mut *mut tuple_d5eb) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_3b03(__x: *mut *mut tuple_ce01, __y: *mut *mut tuple_ce01) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a111(__x: *mut *mut tuple_016c, __y: *mut *mut tuple_016c) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_ParameterType_i32_ptr(
    __x: *mut *mut tuple_ParameterType_i32,
    __y: *mut *mut tuple_ParameterType_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_bfeb(
    __x: *mut *mut tuple_ValueType_bool_SharedFlag,
    __y: *mut *mut tuple_ValueType_bool_SharedFlag,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_tuple_ValueType_SharedFlag_ptr(
    __x: *mut *mut tuple_ValueType_SharedFlag,
    __y: *mut *mut tuple_ValueType_SharedFlag,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_CustomSpaceBase_ptr(
    __x: *mut *mut unique_ptr_CustomSpaceBase,
    __y: *mut *mut unique_ptr_CustomSpaceBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_u8_array_ptr(__x: *mut *mut unique_ptr_u8_array, __y: *mut *mut unique_ptr_u8_array) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_u32_ptr(__x: *mut *mut unique_ptr_u32, __y: *mut *mut unique_ptr_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_DeserializeThread_ptr(
    __x: *mut *mut unique_ptr_DeserializeThread,
    __y: *mut *mut unique_ptr_DeserializeThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_MergeThread_ptr(
    __x: *mut *mut unique_ptr_MergeThread,
    __y: *mut *mut unique_ptr_MergeThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_CachedData_ptr(
    __x: *mut *mut unique_ptr_CachedData,
    __y: *mut *mut unique_ptr_CachedData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b84b(
    __x: *mut *mut unique_ptr_ConsumeCodeCacheTask,
    __y: *mut *mut unique_ptr_ConsumeCodeCacheTask,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fbe3(
    __x: *mut *mut unique_ptr_ConcurrentAllocationThread,
    __y: *mut *mut unique_ptr_ConcurrentAllocationThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_32cd(
    __x: *mut *mut unique_ptr_IdentityMapOnClientThread,
    __y: *mut *mut unique_ptr_IdentityMapOnClientThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9620(
    __x: *mut *mut unique_ptr_InfiniteLooperThread,
    __y: *mut *mut unique_ptr_InfiniteLooperThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0d0e(__x: *mut *mut unique_ptr_9903, __y: *mut *mut unique_ptr_9903) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_b169(
    __x: *mut *mut unique_ptr_SharedFixedArrayAllocationThread,
    __y: *mut *mut unique_ptr_SharedFixedArrayAllocationThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d4ca(__x: *mut *mut unique_ptr_c5fa, __y: *mut *mut unique_ptr_c5fa) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a44f(
    __x: *mut *mut unique_ptr_SharedMapSpaceAllocationThread,
    __y: *mut *mut unique_ptr_SharedMapSpaceAllocationThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_c7d3(
    __x: *mut *mut unique_ptr_SharedOldSpaceAllocationThread,
    __y: *mut *mut unique_ptr_SharedOldSpaceAllocationThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_55a8(__x: *mut *mut unique_ptr_6b6d, __y: *mut *mut unique_ptr_6b6d) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_66d5(__x: *mut *mut unique_ptr_c1d7, __y: *mut *mut unique_ptr_c1d7) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4d8f(__x: *mut *mut unique_ptr_b3bc, __y: *mut *mut unique_ptr_b3bc) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a1ba(
    __x: *mut *mut unique_ptr_IsolateAllocatingThread,
    __y: *mut *mut unique_ptr_IsolateAllocatingThread,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_5883(
    __x: *mut *mut variant_i8_ElementOfImplCorpusType,
    __y: *mut *mut variant_i8_ElementOfImplCorpusType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4dbb(__x: *mut *mut variant_CopyableAny_dc04, __y: *mut *mut variant_CopyableAny_dc04) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a2dc(__x: *mut *mut variant_CopyableAny_f486, __y: *mut *mut variant_CopyableAny_f486) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ce8f(__x: *mut *mut variant_ede0, __y: *mut *mut variant_ede0) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_7bce(
    __x: *mut *mut variant_ElementOfImplCorpusType_i32,
    __y: *mut *mut variant_ElementOfImplCorpusType_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_d18d(__x: *mut *mut variant_d3fa, __y: *mut *mut variant_d3fa) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0864(__x: *mut *mut variant_e1d0, __y: *mut *mut variant_e1d0) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_9fc5(
    __x: *mut *mut variant_ElementOfImplCorpusType_u32,
    __y: *mut *mut variant_ElementOfImplCorpusType_u32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1488(__x: *mut *mut variant_09ab, __y: *mut *mut variant_09ab) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_569e(__x: *mut *mut variant_00fe, __y: *mut *mut variant_00fe) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_2a6f(__x: *mut *mut variant_37e9, __y: *mut *mut variant_37e9) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_1d7c(__x: *mut *mut variant_1f78, __y: *mut *mut variant_1f78) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_variant_Flag_Flag_ptr(__x: *mut *mut variant_Flag_Flag, __y: *mut *mut variant_Flag_Flag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Edge_ptr(__x: *mut *mut vector_Edge, __y: *mut *mut vector_Edge) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_u16_ptr(__x: *mut *mut __Cr_vector_u16_afb8d, __y: *mut *mut __Cr_vector_u16_afb8d) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_i32_ref_ptr(__x: *mut *mut Matcher_i32_ref, __y: *mut *mut Matcher_i32_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_6055(__x: *mut *mut Matcher_f37d, __y: *mut *mut Matcher_f37d) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_string_ref_ptr(__x: *mut *mut Matcher_string_ref, __y: *mut *mut Matcher_string_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_u8_ref_ptr(__x: *mut *mut Matcher_u8_ref, __y: *mut *mut Matcher_u8_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_u32_ref_ptr(__x: *mut *mut Matcher_u32_ref, __y: *mut *mut Matcher_u32_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_u16_ref_ptr(__x: *mut *mut Matcher_u16_ref, __y: *mut *mut Matcher_u16_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_TryAbortResult_ref_ptr(
    __x: *mut *mut Matcher_TryAbortResult_ref,
    __y: *mut *mut Matcher_TryAbortResult_ref,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_BasicBlock_ptr_ref_ptr(
    __x: *mut *mut Matcher_BasicBlock_ptr_ref,
    __y: *mut *mut Matcher_BasicBlock_ptr_ref,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_Node_ptr_ptr(__x: *mut *mut Matcher_Node_ptr, __y: *mut *mut Matcher_Node_ptr) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Matcher_Node_ptr_ref_ptr(__x: *mut *mut Matcher_Node_ptr_ref, __y: *mut *mut Matcher_Node_ptr_ref) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_ab9bc(
    __x: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_4e9ed(
    __x: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_c741f(
    __x: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_d2f25(
    __x: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_5a2c2(
    __x: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_87a03(
    __x: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_cb8d7(
    __x: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_5e05b(
    __x: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_15079(
    __x: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_6ccb8(
    __x: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_3f937(
    __x: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_58d67(
    __x: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_6b7ee(
    __x: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_2c82b(
    __x: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_9ab86(
    __x: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_196d4(
    __x: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_4c41c(
    __x: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_08b38(
    __x: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_0428d(
    __x: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_d84f0(
    __x: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_b9d9a(
    __x: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_3fb97(
    __x: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_38e59(
    __x: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_27961(
    __x: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_39f04(
    __x: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_bddc2(
    __x: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_43cd9(
    __x: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_18a73(
    __x: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_47844(
    __x: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_b1cce(
    __x: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_c9ec5(
    __x: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_d59b2(
    __x: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_InstantiationInfo_ptr_InstantiationInfo_ptr_ref_InstantiationInfo_ptr_797d1(
    __x: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __y: *mut *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_cce9(
    __x: *mut *mut *mut ParameterizedTestSuiteInfoBase,
    __y: *mut *mut *mut ParameterizedTestSuiteInfoBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_161b3(
    __x: *mut Option<unsafe fn(*const __policy_storage) -> usize>,
    __y: *mut Option<unsafe fn(*const __policy_storage) -> usize>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DriverActionSpec_ptr(__x: *mut *mut DriverActionSpec, __y: *mut *mut DriverActionSpec) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EdgeSpec_ptr(__x: *mut *mut EdgeSpec, __y: *mut *mut EdgeSpec) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourceModuleSpec_ptr(__x: *mut *mut SourceModuleSpec, __y: *mut *mut SourceModuleSpec) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StmtSpec_ptr(__x: *mut *mut StmtSpec, __y: *mut *mut StmtSpec) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SyntheticModuleKind_ptr(__x: *mut *mut SyntheticModuleKind, __y: *mut *mut SyntheticModuleKind) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Global_Module_ptr(__x: *mut *mut Global_Module, __y: *mut *mut Global_Module) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_IdleTask_ptr(__x: *mut *mut IdleTask, __y: *mut *mut IdleTask) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Isolate_ptr_ptr(__x: *mut *mut *mut Isolate, __y: *mut *mut *mut Isolate) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Local_String__ptr(__x: *mut *mut Local_String_, __y: *mut *mut Local_String_) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_14b58(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local_Object) -> Maybe_bool>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local_Object) -> Maybe_bool>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_b751d(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local_SharedArrayBuffer) -> Maybe_u32>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, *mut Local_SharedArrayBuffer) -> Maybe_u32>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_32955(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate) -> MaybeLocal_Object>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate) -> MaybeLocal_Object>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_9a284(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, u32) -> MaybeLocal_SharedArrayBuffer>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Isolate, u32) -> MaybeLocal_SharedArrayBuffer>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TracedReference_Object_ptr(
    __x: *mut *mut TracedReference_Object,
    __y: *mut *mut TracedReference_Object,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Location_ptr(__x: *mut *mut Location, __y: *mut *mut Location) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ScopeType_ptr(__x: *mut *mut ScopeIterator_ScopeType, __y: *mut *mut ScopeIterator_ScopeType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectRequest_ptr(
    __x: *mut *mut InnerPointerResolutionTest_ObjectRequest,
    __y: *mut *mut InnerPointerResolutionTest_ObjectRequest,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SnapshotScopeId_ptr(__x: *mut *mut SnapshotScopeId, __y: *mut *mut SnapshotScopeId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SnapshotScopeId(__x: *mut SnapshotScopeId, __y: *mut SnapshotScopeId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotSourceScopeData_ptr_ptr_SnapshotSourceScopeData_ptr_ptr_ref_SnapshotSou_42387(
    __x: *mut *mut *mut SnapshotSourceScopeData,
    __y: *mut *mut *mut SnapshotSourceScopeData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SnapshotSourceScopeData_ptr(
    __x: *mut *mut SnapshotSourceScopeData,
    __y: *mut *mut SnapshotSourceScopeData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TracedReferenceWrapper_ptr_ptr(
    __x: *mut *mut *mut TracedReferenceWrapper,
    __y: *mut *mut *mut TracedReferenceWrapper,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_VariableDefinition_ptr(__x: *mut *mut VariableDefinition, __y: *mut *mut VariableDefinition) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Chunk_ptr_Chunk_ptr_ref_Chunk_ptr_ref_41_c05d4(
    __x: *mut *mut Collector_i32_Chunk,
    __y: *mut *mut Collector_i32_Chunk,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Coverage_ptr(__x: *mut *mut Coverage, __y: *mut *mut Coverage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DeleteCounter_ptr(__x: *mut *mut DeleteCounter, __y: *mut *mut DeleteCounter) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_8d1f(
    __x: *mut *mut DirectHandleUnchecked_HeapNumber,
    __y: *mut *mut DirectHandleUnchecked_HeapNumber,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_e4b2(__x: *mut *mut DirectHandleUnchecked_JSObject, __y: *mut *mut DirectHandleUnchecked_JSObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FeedbackSlot_ptr(__x: *mut *mut FeedbackSlot, __y: *mut *mut FeedbackSlot) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_FixedArray_ptr(__x: *mut *mut Handle_FixedArray, __y: *mut *mut Handle_FixedArray) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_HeapNumber_ptr(__x: *mut *mut Handle_HeapNumber, __y: *mut *mut Handle_HeapNumber) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_JSArray_ptr(__x: *mut *mut Handle_JSArray, __y: *mut *mut Handle_JSArray) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_Map_ptr(__x: *mut *mut Handle_Map, __y: *mut *mut Handle_Map) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_String__ptr(__x: *mut *mut Handle_String_, __y: *mut *mut Handle_String_) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Handle_WasmExportedFunction_ptr(
    __x: *mut *mut Handle_WasmExportedFunction,
    __y: *mut *mut Handle_WasmExportedFunction,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MemoryAllocator_ptr(__x: *mut *mut MemoryAllocator, __y: *mut *mut MemoryAllocator) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ParkedThread_ptr_ptr(__x: *mut *mut *mut ParkedThread, __y: *mut *mut *mut ParkedThread) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PositionTableEntry_ptr(__x: *mut *mut PositionTableEntry, __y: *mut *mut PositionTableEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PropertyDetails_ptr(__x: *mut *mut PropertyDetails, __y: *mut *mut PropertyDetails) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Register_ptr(__x: *mut *mut Register, __y: *mut *mut Register) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RunningThread_ptr_ptr(__x: *mut *mut *mut RunningThread, __y: *mut *mut *mut RunningThread) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Segment_ptr_ptr(__x: *mut *mut *mut Segment, __y: *mut *mut *mut Segment) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SegmentBase_ptr(
    __x: *mut *mut SegmentedTableBase_SegmentBase,
    __y: *mut *mut SegmentedTableBase_SegmentBase,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_FixedArray_ptr(__x: *mut *mut Tagged_FixedArray, __y: *mut *mut Tagged_FixedArray) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Tagged_Object(__x: *mut Tagged_Object, __y: *mut Tagged_Object) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_Value_ptr_Value_ptr_ref_Value_ptr_ref_41_8e9b8(
    __x: *mut *mut Token_Value,
    __y: *mut *mut Token_Value,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmCodePointer_ptr(__x: *mut *mut WasmCodePointer, __y: *mut *mut WasmCodePointer) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_XMMRegister_ptr(__x: *mut *mut XMMRegister, __y: *mut *mut XMMRegister) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AllocatedOperand_ptr(__x: *mut *mut AllocatedOperand, __y: *mut *mut AllocatedOperand) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AllocatedOperand(__x: *mut AllocatedOperand, __y: *mut AllocatedOperand) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConstantOperand_ptr(__x: *mut *mut ConstantOperand, __y: *mut *mut ConstantOperand) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FeedbackSource_ptr(__x: *mut *mut FeedbackSource, __y: *mut *mut FeedbackSource) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FrameStateDescriptor_ptr_ptr_ptr(
    __x: *mut *mut *mut *mut FrameStateDescriptor,
    __y: *mut *mut *mut *mut FrameStateDescriptor,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Instruction_ptr_ptr_ptr(__x: *mut *mut *mut *mut Instruction, __y: *mut *mut *mut *mut Instruction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InstructionOperand(__x: *mut InstructionOperand, __y: *mut InstructionOperand) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BlockCompletion_ptr(
    __x: *mut *mut InstructionSequenceTest_BlockCompletion,
    __y: *mut *mut InstructionSequenceTest_BlockCompletion,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LoopData_ptr(
    __x: *mut *mut InstructionSequenceTest_LoopData,
    __y: *mut *mut InstructionSequenceTest_LoopData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_PersistentMap_i32_i32_ptr(
    __x: *mut *mut PersistentMap_i32_i32,
    __y: *mut *mut PersistentMap_i32_i32,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_fn_fn_ref_fn_ref_41_2a9ac(
    __x: *mut Option<unsafe fn(*const __policy_storage, *mut Node) -> Reduction>,
    __y: *mut Option<unsafe fn(*const __policy_storage, *mut Node) -> Reduction>,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Type_ptr(__x: *mut *mut Type, __y: *mut *mut Type) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Block_ptr_ptr(
    __x: *mut *mut *mut crate::src::compiler::turboshaft::graph::Block,
    __y: *mut *mut *mut crate::src::compiler::turboshaft::graph::Block,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConstOrV_Word32_u32(__x: *mut ConstOrV_Word32_u32, __y: *mut ConstOrV_Word32_u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_8fb0e(
    __x: *mut *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_d0d13(
    __x: *mut *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_i32_Data_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_ref_SnapshotData_ptr_ptr_r_9579c(
    __x: *mut *mut *mut SnapshotTable_i32_SnapshotData,
    __y: *mut *mut *mut SnapshotTable_i32_SnapshotData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_826e(
    __x: *mut *mut *mut SnapshotTableEntry_bool_KeyData,
    __y: *mut *mut *mut SnapshotTableEntry_bool_KeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_f7a7(
    __x: *mut *mut *mut SnapshotTableEntry_i32_Data,
    __y: *mut *mut *mut SnapshotTableEntry_i32_Data,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_39bf(
    __x: *mut *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __y: *mut *mut *mut SnapshotTableEntry_i32_NoKeyData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RegisterTransfer_ptr(
    __x: *mut *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __y: *mut *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GoldenCase_ptr(__x: *mut *mut GoldenCase, __y: *mut *mut GoldenCase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StackEntry_ptr(
    __x: *mut *mut HAMT_i32_i32_Iterator__StackEntry,
    __y: *mut *mut HAMT_i32_i32_Iterator__StackEntry,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Flag_ptr(__x: *mut *mut Flag, __y: *mut *mut Flag) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Node_ptr_ptr(
    __x: *mut *mut *mut crate::src::regexp::regexp_nodes::Node,
    __y: *mut *mut *mut crate::src::regexp::regexp_nodes::Node,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_InternalFieldData_ptr_ptr(
    __x: *mut *mut *mut InternalFieldData,
    __y: *mut *mut *mut InternalFieldData,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_OneByteResource_ptr_ptr(__x: *mut *mut *mut OneByteResource, __y: *mut *mut *mut OneByteResource) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TwoByteResource_ptr_ptr(__x: *mut *mut *mut TwoByteResource, __y: *mut *mut *mut TwoByteResource) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DebugSideTableEntry_ptr(__x: *mut *mut DebugSideTableEntry, __y: *mut *mut DebugSideTableEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FuzzBinopOp_ptr(__x: *mut *mut FuzzBinopOp, __y: *mut *mut FuzzBinopOp) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_FieldType_ptr(__x: *mut *mut FieldType, __y: *mut *mut FieldType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Module_ptr(__x: *mut *mut Module, __y: *mut *mut Module) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RecursionGroup_ptr(__x: *mut *mut RecursionGroup, __y: *mut *mut RecursionGroup) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SubType_ptr(__x: *mut *mut SubType, __y: *mut *mut SubType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ValType_ptr(__x: *mut *mut ValType, __y: *mut *mut ValType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmModuleCompiled_ptr(__x: *mut *mut WasmModuleCompiled, __y: *mut *mut WasmModuleCompiled) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmModuleDecoded_ptr(__x: *mut *mut WasmModuleDecoded, __y: *mut *mut WasmModuleDecoded) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_WasmModuleInstantiated_ptr(
    __x: *mut *mut WasmModuleInstantiated,
    __y: *mut *mut WasmModuleInstantiated,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
