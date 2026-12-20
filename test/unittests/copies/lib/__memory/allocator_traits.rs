// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::experimental::fuzztests::modules_fuzztest::{ModuleGraphSpec, SourceModuleSpec};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_GCed_131072_161b, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_8_StrongPersistentPolicy,
};
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__filesystem::path::path;
use crate::lib::__functional::function::{
    __Cr_function_7c2b3, __Cr_function_8eaa9, __Cr_function_fn_1027a, __Cr_function_fn_3eedd, __Cr_function_fn_96194,
    __Cr_function_fn_ccfbc, __Cr_function_fn_d0930,
};
use crate::lib::__hash_table::{__hash_node_54bb, __hash_node_5591};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::{
    __Cr_allocator_OnceAction_fn_01d1c, __Cr_allocator_OnceAction_fn_12dd2, allocator, allocator_1011, allocator_176d,
    allocator_375c, allocator_3db1, allocator_4e6e, allocator_5354, allocator_5891, allocator_75ea, allocator_77ff,
    allocator_856a, allocator_94d0, allocator_AnyInvocable_fn, allocator_DictionaryEntry_string,
    allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr_ref, allocator_Matcher_u16_ref,
    allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_OnceImpl_usize, allocator_a10f, allocator_c820,
    allocator_ce71, allocator_d23a, allocator_e7c9, allocator_f882, allocator_optional_ASTNode,
    allocator_pair_vector_i32_vector_i32, allocator_string_view, allocator_tuple_string,
    allocator_tuple_tuple_CopyableAny,
};
use crate::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_OnceAction_fn_054af, __Cr_allocator_traits_allocator_OnceAction_fn_2695a,
    __Cr_allocator_traits_allocator_OnceAction_fn_51569, __Cr_allocator_traits_allocator_OnceAction_fn_551fb,
    __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c, allocator_traits, allocator_traits_00ca,
    allocator_traits_3b36, allocator_traits_6f41, allocator_traits_a3f5, allocator_traits_allocator_Global_Function,
    allocator_traits_allocator_Matcher_Node_ptr, allocator_traits_allocator_PersistentMap_i32_i32,
    allocator_traits_allocator_TracedReference_Object, allocator_traits_allocator_optional_i32,
    allocator_traits_allocator_tuple_CopyableAny, allocator_traits_allocator_tuple_ModuleGraphSpec,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_allocator_tuple_vector_Module,
    allocator_traits_b670, allocator_traits_d584, allocator_traits_f702, allocator_traits_ff4b,
};
use crate::lib::__memory::shared_ptr::{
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
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CompactableCustomSpace_b43ea, __Cr_unique_ptr_CompactableCustomSpace_e458b,
    __Cr_unique_ptr_CompactableCustomSpace_f9513, __Cr_unique_ptr_Task_abff1, unique_ptr_6b6d, unique_ptr_9903,
    unique_ptr_CachedData, unique_ptr_CompactableCustomSpaceForSampler, unique_ptr_ConcurrentAllocationThread,
    unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpace1, unique_ptr_CustomSpace2, unique_ptr_CustomSpaceBase,
    unique_ptr_CustomSpaceForTest, unique_ptr_DefaultCompactableCustomSpace, unique_ptr_DelegatingTracingController,
    unique_ptr_DeserializeThread, unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread,
    unique_ptr_IsolateAllocatingThread, unique_ptr_MergeThread, unique_ptr_MutexTestThread,
    unique_ptr_NotCompactableCustomSpace, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread,
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__tree_node___value_type_i32_i32_void_ptr;
use crate::lib::__utility::pair::{
    pair, pair_3bd7, pair_const_i32_MoveOnlyType_i32, pair_const_i32_string, pair_const_string_5cdf,
    pair_const_string_9b1d, pair_const_string_CachedKey, pair_const_string_CapturedOperation,
    pair_const_string_Global_Module, pair_const_string_JsonValue, pair_const_string_Value, pair_const_string_bool,
    pair_const_string_f1fd, pair_const_string_unique_ptr_Entry, pair_const_u32_string,
    pair_const_usize_MoveOnlyType_usize, pair_span_const_u8_9d38,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{
    __Cr_vector_Value_e452e, __Cr_vector_Value_ee7f6, vector_JsType, vector_Module, vector_RecursionGroup,
    vector_SourceModuleSpec, vector_SubType, vector_i32, vector_string, vector_u16,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::list::{
    __list_node, __list_node_261e, list_6dd3, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801,
    list_i32, list_tuple_string_CopyableAny,
};
use crate::lib::map::{map_i32_i32, map_string_Value};
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{
    CoreImpl_0_9a01, CoreImpl_0_void_ce91, Impl,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_016c, tuple_1705, tuple_292b, tuple_4b37, tuple_5abf, tuple_7018,
    tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ParameterType_i32, tuple_ValueType_SharedFlag,
    tuple_ValueType_bool_SharedFlag, tuple_WasmOpcode_ca5a, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01,
    tuple_d5eb, tuple_fff1, tuple_i32_TestCaseData, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool,
    tuple_list_i32_list_i32, tuple_set_i32_set_i32, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8,
    tuple_string_string, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_CopyableAny_dc04, variant_CopyableAny_f486, variant_FunctionType_a37b, variant_d3fa,
    variant_e1d0,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::ConstantOperand;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::inspector::string_16::String16;
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::src::wasm::value_type::{IndependentHeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::{
    AddressType, WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmTag,
};
use crate::src::wasm::wasm_objects::WasmModuleObject;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType;
use crate::test_::unittests::base::utils::random_number_generator_unittest::RandomNumberGeneratorTest;
use crate::test_::unittests::compiler::backend::turboshaft_instruction_selector_unittest::{
    TurboshaftInstructionSelectorAddSub128Test, TurboshaftInstructionSelectorBranchIfOverflowTest,
    TurboshaftInstructionSelectorChangeInt32ToInt64Test, TurboshaftInstructionSelectorChangeUint32ToUint64Test,
    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test, TurboshaftInstructionSelectorMemoryAccessTest,
    TurboshaftInstructionSelectorSIMDArchShuffleTest, TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
    TurboshaftInstructionSelectorSIMDSwizzleConstantTest, TurboshaftInstructionSelectorTestWithParam_MachineType,
};
use crate::test_::unittests::compiler::common_operator_unittest::{CommonSharedOperatorTest, SharedOperator};
use crate::test_::unittests::compiler::js_operator_unittest::JSSharedOperatorTest;
use crate::test_::unittests::compiler::machine_operator_unittest::{MachineLoadOperatorTest, MachineStoreOperatorTest};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::{ParameterType, SlotConstraintTest};
use crate::test_::unittests::compiler::simplified_operator_unittest::{
    PureOperator, SimplifiedElementAccessOperatorTest, SimplifiedPureOperatorTest,
};
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{
    BoundedLoop, BoundedPartialLoop, LoopUnrollingAnalyzerPartialUnrollTest, LoopUnrollingAnalyzerSmallLoopTest,
};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::{
    MockPlatform, MockPlatform_MockForegroundTaskRunner,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_3c3d3,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_9f008,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_b720b,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_ebf23,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_046b4,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_7fd67,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_8a93e,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a21f4,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a49ad,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_abc7a,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_d3c44,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_e9a69, __Cr___destroy_at_TestCase_TestCase_ptr_58_4ef39,
    __Cr___destroy_at_TestCase_TestCase_ptr_58_51725, __Cr___destroy_at_TestCase_TestCase_ptr_58_b3dfc,
    __Cr___destroy_at_TestCase_TestCase_ptr_58_ca66f, __Cr___destroy_at_TestResolver_TestResolver_ptr_58_32757,
    __Cr___destroy_at_TestResolver_TestResolver_ptr_58_938c4, __Cr___destroy_at_TestResolver_TestResolver_ptr_58_c89f9,
    __construct_at_03e7, __construct_at_0528, __construct_at_05e4, __construct_at_0734, __construct_at_0886,
    __construct_at_094c, __construct_at_0a21, __construct_at_0b84, __construct_at_0cee, __construct_at_0f16,
    __construct_at_104d, __construct_at_1196, __construct_at_16d5, __construct_at_1cd6, __construct_at_1dda,
    __construct_at_1f2c, __construct_at_20e3, __construct_at_21bf, __construct_at_2294, __construct_at_24e7,
    __construct_at_2592, __construct_at_25ba, __construct_at_27ba, __construct_at_27f4, __construct_at_2aa4,
    __construct_at_2ba9, __construct_at_2d12, __construct_at_2f12, __construct_at_30f4, __construct_at_3104,
    __construct_at_319a, __construct_at_34af, __construct_at_354d, __construct_at_3955, __construct_at_397b,
    __construct_at_3b9e, __construct_at_3c64, __construct_at_3cc1, __construct_at_3d4b, __construct_at_3ecc,
    __construct_at_3fbc, __construct_at_418a, __construct_at_41a3, __construct_at_42b0, __construct_at_4397,
    __construct_at_43e2, __construct_at_464e, __construct_at_4683, __construct_at_468a, __construct_at_46de,
    __construct_at_4711, __construct_at_496e, __construct_at_4c10, __construct_at_5248, __construct_at_52ee,
    __construct_at_531e, __construct_at_53cb, __construct_at_53f4, __construct_at_581c, __construct_at_5bbc,
    __construct_at_5fd2, __construct_at_5ffd, __construct_at_627e, __construct_at_6290, __construct_at_642a,
    __construct_at_6486, __construct_at_6535, __construct_at_6583, __construct_at_6982, __construct_at_6bbd,
    __construct_at_6bcc, __construct_at_6c8e, __construct_at_6d58, __construct_at_6d8f, __construct_at_7078,
    __construct_at_70e9, __construct_at_71a5, __construct_at_7322, __construct_at_7413, __construct_at_7457,
    __construct_at_75fe, __construct_at_7898, __construct_at_7931, __construct_at_7937, __construct_at_79e9,
    __construct_at_81c9, __construct_at_827e, __construct_at_831d, __construct_at_8414, __construct_at_842b,
    __construct_at_8460, __construct_at_8866, __construct_at_886e, __construct_at_8ba8, __construct_at_8ca2,
    __construct_at_8cdc, __construct_at_8d1e, __construct_at_8e0e, __construct_at_909f, __construct_at_9150,
    __construct_at_936e, __construct_at_9476, __construct_at_95ed, __construct_at_98df, __construct_at_9f43,
    __construct_at_ASTNode_ASTNode_ASTNode_ptr, __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr,
    __construct_at_AnyInvocable_fn_d2d6, __construct_at_Block_Block_Block_ptr, __construct_at_Block_usize_Block_ptr,
    __construct_at_BreakPoint_5e73, __construct_at_BreakpointValues_1a2a, __construct_at_CompileResolver_9b74,
    __construct_at_ConstantOperand_a382, __construct_at_DeleteCounter_9824,
    __construct_at_EmptyResolver_EmptyResolver_ptr, __construct_at_Entry_Entry_Entry_ptr,
    __construct_at_Entry_Entry_ptr, __construct_at_FilePathAndData_6868, __construct_at_Frame_Frame_Frame_ptr,
    __construct_at_Frame_a8d9, __construct_at_FuzzTest_48ef, __construct_at_Global_Function_d6ba,
    __construct_at_GoldenCase_473d, __construct_at_GoldenCase_9923, __construct_at_IRObject_3719,
    __construct_at_IRObject_IRObject_IRObject_ptr, __construct_at_IRObject_IRObject_ptr, __construct_at_IRObject_cad2,
    __construct_at_Input_Input_Input_ptr, __construct_at_JumpTablePatcher_61f6, __construct_at_JumpTableRunner_38a2,
    __construct_at_Matcher_Node_ptr_3d90, __construct_at_Matcher_Node_ptr_94a8, __construct_at_Matcher_i32_ref_3620,
    __construct_at_Matcher_u16_ref_a8f5, __construct_at_Matcher_u32_ref_9553, __construct_at_Matcher_u8_ref_3995,
    __construct_at_MetricsRecorder_129b, __construct_at_MockTaskRunner_134a, __construct_at_MockTaskRunner_6b5d,
    __construct_at_MockTaskRunner_aabd, __construct_at_MockTaskRunner_ade5, __construct_at_Module_Module_Module_ptr,
    __construct_at_OnceAction_fn_0b9f, __construct_at_OnceAction_fn_2554, __construct_at_OnceAction_fn_5f6d,
    __construct_at_OnceAction_fn_9110, __construct_at_OnceAction_fn_bdac, __construct_at_OnceAction_fn_cc48,
    __construct_at_OnceAction_fn_dd4f, __construct_at_OnceAction_fn_efe6, __construct_at_OnceImpl_usize_a179,
    __construct_at_RecursionGroup_067b, __construct_at_RecursionGroup_991e, __construct_at_SourceModuleSpec_954c,
    __construct_at_Splice_d7b1, __construct_at_StateTransition_610e, __construct_at_StateTransition_b91a,
    __construct_at_State_State_State_ptr, __construct_at_State_State_ptr, __construct_at_State_State_ref_State_ptr,
    __construct_at_SubType_SubType_SubType_ptr, __construct_at_SubType_SubType_ref_SubType_ptr,
    __construct_at_TestCase_87c3, __construct_at_TestCase_96ad, __construct_at_TestCase_b07d,
    __construct_at_TestCase_caad, __construct_at_TestPlatform_3ba7, __construct_at_TestResolver_8c6c,
    __construct_at_TestResolver_TestResolver_ptr, __construct_at_TestResolver_e700,
    __construct_at_Value_Value_Value_ptr, __construct_at_Value_Value_ref_Value_ptr,
    __construct_at_WasmElemSegment_4d19, __construct_at_WasmElemSegment_5193, __construct_at_WasmTag_8de6,
    __construct_at_a3d2, __construct_at_a6af, __construct_at_a708, __construct_at_ae30, __construct_at_ae3b,
    __construct_at_b03a, __construct_at_b07e, __construct_at_b0d0, __construct_at_b0ed, __construct_at_b108,
    __construct_at_b1fe, __construct_at_b245, __construct_at_b333, __construct_at_b673, __construct_at_b799,
    __construct_at_b9c3, __construct_at_bbc0, __construct_at_bcb0, __construct_at_bd12, __construct_at_bd70,
    __construct_at_bdfe, __construct_at_be10, __construct_at_bee4, __construct_at_bf46, __construct_at_c02f,
    __construct_at_c03a, __construct_at_c144, __construct_at_c36b, __construct_at_c6d6, __construct_at_c735,
    __construct_at_cad0, __construct_at_cae4, __construct_at_cf38, __construct_at_cffc, __construct_at_d045,
    __construct_at_d216, __construct_at_d342, __construct_at_d43f, __construct_at_d6fa, __construct_at_dac3,
    __construct_at_dc28, __construct_at_dcd9, __construct_at_dced, __construct_at_dd64, __construct_at_dd81,
    __construct_at_de13, __construct_at_dede, __construct_at_dfa6, __construct_at_e330, __construct_at_e43f,
    __construct_at_e4d1, __construct_at_e5d5, __construct_at_e66e, __construct_at_e705, __construct_at_e73a,
    __construct_at_ea4b, __construct_at_ec01, __construct_at_ecf7, __construct_at_ed96, __construct_at_eda1,
    __construct_at_ee47, __construct_at_eee7, __construct_at_f055, __construct_at_f3c2, __construct_at_f5a0,
    __construct_at_f7cb, __construct_at_fb7b, __construct_at_fc5e, __construct_at_fe13, __construct_at_febd,
    __construct_at_i8_u8_ref_i8_ptr, __construct_at_list_CopyableAny_d636, __construct_at_list_i32_c99a,
    __construct_at_map_i32_i32_1b3f, __construct_at_map_i32_i32_map_i32_i32_ptr, __construct_at_optional_ASTNode_dcd5,
    __construct_at_optional_i32_optional_i32_ptr, __construct_at_pair_u32_string_7e62, __construct_at_string_view_3334,
    __construct_at_string_view_string_view_ptr, __construct_at_tuple_bool_bool_e22f, __construct_at_tuple_string_4be1,
    __construct_at_tuple_string_5ab0, __construct_at_tuple_string_8358, __construct_at_vector_bool_e42c,
    __construct_at_vector_string_1d82, __construct_at_vector_u16_6391, __destroy_at_012c, __destroy_at_0690,
    __destroy_at_0e2d, __destroy_at_1ab3, __destroy_at_1b4f, __destroy_at_1d73, __destroy_at_21a5, __destroy_at_230f,
    __destroy_at_2386, __destroy_at_2687, __destroy_at_2ffe, __destroy_at_370e, __destroy_at_3f29, __destroy_at_48e5,
    __destroy_at_4a10, __destroy_at_4e15, __destroy_at_4e28, __destroy_at_5442, __destroy_at_60bb, __destroy_at_62c3,
    __destroy_at_6a78, __destroy_at_6b47, __destroy_at_6dbe, __destroy_at_7dcd, __destroy_at_8557, __destroy_at_8a86,
    __destroy_at_8ac7, __destroy_at_911c, __destroy_at_91d1, __destroy_at_947c, __destroy_at_94a2, __destroy_at_94c0,
    __destroy_at_ASTNode, __destroy_at_AnyInvocable_fn, __destroy_at_Block, __destroy_at_BreakPoint,
    __destroy_at_BreakpointValues, __destroy_at_CompileResolver, __destroy_at_DebugSideTableEntry,
    __destroy_at_DeleteCounter, __destroy_at_DictionaryEntry_string, __destroy_at_EmptyResolver, __destroy_at_Entry,
    __destroy_at_FilePathAndData, __destroy_at_Frame, __destroy_at_FunctionType, __destroy_at_GoldenCase,
    __destroy_at_IRObject, __destroy_at_Input, __destroy_at_JumpTablePatcher, __destroy_at_JumpTableRunner,
    __destroy_at_Matcher_string_ref, __destroy_at_MetricsRecorder, __destroy_at_Module, __destroy_at_ModuleGraphSpec,
    __destroy_at_OnceImpl_usize, __destroy_at_RecursionGroup, __destroy_at_SnapshotSourceScopeData,
    __destroy_at_SourceModuleSpec, __destroy_at_State, __destroy_at_StateTransition, __destroy_at_StructType,
    __destroy_at_SubType, __destroy_at_ThreadWithNewIsolate, __destroy_at_UnrecognizedFlag, __destroy_at_Value,
    __destroy_at_VariableDefinition, __destroy_at_a1ab, __destroy_at_a2bd, __destroy_at_a363, __destroy_at_a45d,
    __destroy_at_b521, __destroy_at_b893, __destroy_at_c274, __destroy_at_d7b7, __destroy_at_db2b, __destroy_at_e333,
    __destroy_at_e3c5, __destroy_at_efb4, __destroy_at_f36d, __destroy_at_fa1b, __destroy_at_fff4,
    __destroy_at_list_CopyableAny, __destroy_at_list_tuple_string_CopyableAny, __destroy_at_map_i32_i32,
    __destroy_at_map_string_Value, __destroy_at_optional_ASTNode, __destroy_at_pair_const_string_Global_Module,
    __destroy_at_pair_unique_ptr_Task_TimeTicks, __destroy_at_pair_vector_i32_vector_i32, __destroy_at_set_i32,
    __destroy_at_tuple_CopyableAny, __destroy_at_tuple_CopyableAny_CopyableAny, __destroy_at_tuple_ModuleGraphSpec,
    __destroy_at_tuple_i32_i32_vector_u8, __destroy_at_tuple_i32_i32_vector_u8_bool,
    __destroy_at_tuple_list_CopyableAny, __destroy_at_tuple_list_i32_list_i32, __destroy_at_tuple_set_i32_set_i32,
    __destroy_at_tuple_string, __destroy_at_tuple_string_Flags_vector_u16, __destroy_at_tuple_string_Flags_vector_u8,
    __destroy_at_tuple_string_string, __destroy_at_tuple_tuple_CopyableAny, __destroy_at_tuple_vector_Module,
    __destroy_at_tuple_vector_i32_i32, __destroy_at_unique_ptr_CachedData,
    __destroy_at_unique_ptr_ConsumeCodeCacheTask, __destroy_at_unique_ptr_DeserializeThread,
    __destroy_at_unique_ptr_InfiniteLooperThread, __destroy_at_unique_ptr_MergeThread,
    __destroy_at_unique_ptr_MutexTestThread, __destroy_at_vector_Module, __destroy_at_vector_RecursionGroup,
    __destroy_at_vector_SourceModuleSpec, __destroy_at_vector_SubType, __destroy_at_vector_Value,
    __destroy_at_vector_bool,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::execution::microtask_queue_unittest::{MicrotaskQueueTest, MicrotaskQueueTestConfig};
use crate::test_::unittests::flags::flag_definitions_unittest::{ExperimentalFlagImplicationTest, FlagAndName};
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::{BytecodeGeneratorTest, GoldenCase};
use crate::test_::unittests::interpreter::source_positions_unittest::{SourcePositionTest, TestCaseData};
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotSourceScopeData, VariableDefinition};
use crate::test_::unittests::sandbox::bytecode_verifier_unittest::BytecodeVerifierForbiddenRuntimeFunctionTest;
use crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver;
use crate::test_::unittests::wasm::function_body_decoder_unittest::{
    FunctionBodyDecoderTestAtomicInvalid, FunctionBodyDecoderTestAtomicInvalidPacked,
    FunctionBodyDecoderTestAtomicRMWInvalid, FunctionBodyDecoderTestOnBothMemoryTypes, FunctionBodyDecoderTestTable64,
};
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::memory_protection_unittest::ParameterizedMemoryProtectionTestWithSignalHandling;
use crate::test_::unittests::wasm::streaming_compilation_unittest::{CompilationState, MockPlatform_MockTaskRunner};
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
use crate::test_::unittests::wasm::trap_handler_native_unittest::{TrapHandlerStyle, TrapHandlerTest};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FunctionType, RecursionGroup, StructType, SubType};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompilationStatus, CompileResolver, MetricsRecorder};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    ThreadWithNewIsolate, WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::test_::unittests::wasm::wasm_usecounters::{CompileType, WasmUseCounterTest};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State, RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction, OnceAction_fn, ReturnAction_OnceImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, Matcher_f37d, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfo_TestInfo;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::regexp::Regexp;

impl allocator_traits<allocator<Value>> {
    #[inline]
    pub unsafe fn construct_Value_Value_0(p1: allocator<Value>, __p: *mut Value, __args: *mut Value) {
        __construct_at_Value_Value_Value_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Value_Value_ref_0(p1: allocator<Value>, __p: *mut Value, __args: *const Value) {
        __construct_at_Value_Value_ref_Value_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Value_0(p1: allocator<Value>, __p: *mut Value) { __destroy_at_Value(__p); }
}

impl allocator_traits<allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>> {
    #[inline]
    pub unsafe fn construct_LastEdgeAndCounter_0(
        p1: allocator<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>,
        __p: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) {
        __construct_at_7322(__p);
    }
}

impl allocator_traits<allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>> {
    #[inline]
    pub unsafe fn __Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_a01dd(
        p1: allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_96ad(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_11f59(
        p1: allocator<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_58_4ef39(__p);
    }
}

impl allocator_traits<allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>> {
    #[inline]
    pub unsafe fn __Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_17f9f(
        p1: allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_87c3(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_60044(
        p1: allocator<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_58_ca66f(__p);
    }
}

impl allocator_traits<allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>> {
    #[inline]
    pub unsafe fn __Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_bcfaf(
        p1: allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_caad(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_dd412(
        p1: allocator<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_58_b3dfc(__p);
    }
}

impl allocator_traits<allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>> {
    #[inline]
    pub unsafe fn __Cr_construct_TestCase_TestCase_ref_0_allocator_TestCase_ref_TestCase_ptr_TestCase_re_f32f3(
        p1: allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_b07d(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestCase_0_allocator_TestCase_ref_TestCase_ptr_372_c4d63(
        p1: allocator<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_58_51725(__p);
    }
}

impl allocator_traits<allocator_AnyInvocable_fn> {
    #[inline]
    pub unsafe fn construct_AnyInvocable_fn_a905(
        p1: allocator_AnyInvocable_fn,
        __p: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
        __args: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) {
        __construct_at_AnyInvocable_fn_d2d6(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_AnyInvocable_fn_0(
        p1: allocator_AnyInvocable_fn,
        __p: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) {
        __destroy_at_AnyInvocable_fn(__p);
    }
}

impl allocator_traits<allocator<i8>> {
    #[inline]
    pub unsafe fn construct_i8_u8_ref_0(p1: allocator<i8>, __p: *mut i8, __args: u8) {
        __construct_at_i8_u8_ref_i8_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<Block>> {
    #[inline]
    pub unsafe fn construct_Block_Block_0(p1: allocator<Block>, __p: *mut Block, __args: *mut Block) {
        __construct_at_Block_Block_Block_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Block_usize_0(p1: allocator<Block>, __p: *mut Block, __args: usize) {
        __construct_at_Block_usize_Block_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Block_0(p1: allocator<Block>, __p: *mut Block) { __destroy_at_Block(__p); }
}

impl allocator_traits<allocator_375c> {
    #[inline]
    pub unsafe fn construct_97c9(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        __construct_at_bf46(__p);
    }

    #[inline]
    pub unsafe fn construct_1b09(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        __args: *const BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        __construct_at_2f12(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d289(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        __args: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        __construct_at_4397(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_2e84(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        __destroy_at_8a86(__p);
    }
}

impl allocator_traits<allocator_3db1> {
    #[inline]
    pub unsafe fn construct_af05(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        __construct_at_43e2(__p);
    }

    #[inline]
    pub unsafe fn construct_a560(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        __args: *const BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        __construct_at_3ecc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e732(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        __args: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        __construct_at_3955(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_6d7d(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        __destroy_at_2ffe(__p);
    }
}

impl allocator_traits<allocator<BasicMember_const_GCed_a77d>> {
    #[inline]
    pub unsafe fn construct_e523(
        p1: allocator<BasicMember_const_GCed_a77d>,
        __p: *mut BasicMember_const_GCed_a77d,
        __args: *mut BasicMember_const_GCed_a77d,
    ) {
        __construct_at_4683(__p, __args);
    }
}

impl allocator_traits<allocator_ce71> {
    #[inline]
    pub unsafe fn construct_0642(p1: allocator_ce71, __p: *mut BasicPersistent<GCed, StrongPersistentPolicy>) {
        __construct_at_9150(__p);
    }

    #[inline]
    pub unsafe fn construct_5aa8(
        p1: allocator_ce71,
        __p: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
        __args: *const BasicPersistent<GCed, StrongPersistentPolicy>,
    ) {
        __construct_at_21bf(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_628d(
        p1: allocator_ce71,
        __p: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
        __args: *mut BasicPersistent<GCed, StrongPersistentPolicy>,
    ) {
        __construct_at_7931(__p, __args);
    }
}

impl allocator_traits<allocator_75ea> {
    #[inline]
    pub unsafe fn construct_9234(p1: allocator_75ea, __p: *mut BasicPersistent<GCed, WeakPersistentPolicy>) {
        __construct_at_e73a(__p);
    }

    #[inline]
    pub unsafe fn construct_9810(
        p1: allocator_75ea,
        __p: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
        __args: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) {
        __construct_at_cae4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e9b2(
        p1: allocator_75ea,
        __p: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
        __args: *mut BasicPersistent<GCed, WeakPersistentPolicy>,
    ) {
        __construct_at_b07e(__p, __args);
    }
}

impl allocator_traits<allocator<BasicPersistent_GCed_131072_161b>> {
    #[inline]
    pub unsafe fn construct_440d(
        p1: allocator<BasicPersistent_GCed_131072_161b>,
        __p: *mut BasicPersistent_GCed_131072_161b,
    ) {
        __construct_at_1cd6(__p);
    }
}

impl allocator_traits<allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>> {
    #[inline]
    pub unsafe fn construct_f9de(
        p1: allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
        __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
        __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) {
        __construct_at_8ca2(__p, __args);
    }
}

impl allocator_traits<allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>> {
    #[inline]
    pub unsafe fn construct_26f2(
        p1: allocator<BasicPersistent_GCed_8_StrongPersistentPolicy>,
        __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
    ) {
        __construct_at_71a5(__p);
    }
}

impl allocator_traits<allocator_77ff> {
    #[inline]
    pub unsafe fn construct_c79f(
        p1: allocator_77ff,
        __p: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
        __args: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
    ) {
        __construct_at_b0d0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b804(
        p1: allocator_77ff,
        __p: *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
        __args: *mut EphemeronKey,
    ) {
        __construct_at_f5a0(__p, __args);
    }
}

impl allocator_traits<allocator<TestPlatform>> {
    #[inline]
    pub unsafe fn construct_TestPlatform_e2fe(
        p1: allocator<TestPlatform>,
        __p: *mut TestPlatform,
        __args: *mut unique_ptr_DelegatingTracingController,
    ) {
        __construct_at_TestPlatform_3ba7(__p, __args);
    }
}

impl allocator_traits<allocator_DictionaryEntry_string> {
    #[inline]
    pub unsafe fn construct_b5e4(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry<basic_string<i8>>,
        __args: *const DictionaryEntry<basic_string<i8>>,
    ) {
        __construct_at_75fe(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f609(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry<basic_string<i8>>,
        __args: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __construct_at_468a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DictionaryEntry_string_0(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        __destroy_at_DictionaryEntry_string(__p);
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn construct_371e(
        p1: allocator<DictionaryEntry<vector_JsType>>,
        __p: *mut DictionaryEntry<vector_JsType>,
        __args: *const DictionaryEntry<vector_JsType>,
    ) {
        __construct_at_b1fe(__p, __args);
    }
}

impl allocator_traits<allocator<FilePathAndData>> {
    #[inline]
    pub unsafe fn construct_FilePathAndData_50db(
        p1: allocator<FilePathAndData>,
        __p: *mut FilePathAndData,
        __args: *mut FilePathAndData,
    ) {
        __construct_at_FilePathAndData_6868(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_FilePathAndData_0(p1: allocator<FilePathAndData>, __p: *mut FilePathAndData) {
        __destroy_at_FilePathAndData(__p);
    }
}

impl allocator_traits<allocator<FuzzTest>> {
    #[inline]
    pub unsafe fn construct_FuzzTest_de01(
        p1: allocator<FuzzTest>,
        __p: *mut FuzzTest,
        __args: *mut BasicTestInfo,
        __args_4: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
    ) {
        __construct_at_FuzzTest_48ef(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<FuzzTestFuzzerImpl_Input>> {
    #[inline]
    pub unsafe fn construct_Input_Input_0(
        p1: allocator<FuzzTestFuzzerImpl_Input>,
        __p: *mut FuzzTestFuzzerImpl_Input,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) {
        __construct_at_Input_Input_Input_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Input_0(p1: allocator<FuzzTestFuzzerImpl_Input>, __p: *mut FuzzTestFuzzerImpl_Input) {
        __destroy_at_Input(__p);
    }
}

impl allocator_traits<allocator<RegexpDFA_State_StateTransition>> {
    #[inline]
    pub unsafe fn construct_StateTransition_1593(
        p1: allocator<RegexpDFA_State_StateTransition>,
        __p: *mut RegexpDFA_State_StateTransition,
        __args: *const RegexpDFA_State_StateTransition,
    ) {
        __construct_at_StateTransition_610e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_StateTransition_65ad(
        p1: allocator<RegexpDFA_State_StateTransition>,
        __p: *mut RegexpDFA_State_StateTransition,
        __args: *mut RegexpDFA_State_StateTransition,
    ) {
        __construct_at_StateTransition_b91a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_StateTransition_0(
        p1: allocator<RegexpDFA_State_StateTransition>,
        __p: *mut RegexpDFA_State_StateTransition,
    ) {
        __destroy_at_StateTransition(__p);
    }
}

impl allocator_traits<allocator<RegexpDFA_State>> {
    #[inline]
    pub unsafe fn construct_State_0(p1: allocator<RegexpDFA_State>, __p: *mut RegexpDFA_State) {
        __construct_at_State_State_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_State_State_ref_0(
        p1: allocator<RegexpDFA_State>,
        __p: *mut RegexpDFA_State,
        __args: *const RegexpDFA_State,
    ) {
        __construct_at_State_State_ref_State_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_State_State_0(
        p1: allocator<RegexpDFA_State>,
        __p: *mut RegexpDFA_State,
        __args: *mut RegexpDFA_State,
    ) {
        __construct_at_State_State_State_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_State_0(p1: allocator<RegexpDFA_State>, __p: *mut RegexpDFA_State) {
        __destroy_at_State(__p);
    }
}

impl allocator_traits<allocator<ASTNode>> {
    #[inline]
    pub unsafe fn construct_ASTNode_ASTNode_ref_0(p1: allocator<ASTNode>, __p: *mut ASTNode, __args: *const ASTNode) {
        __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ASTNode_ASTNode_0(p1: allocator<ASTNode>, __p: *mut ASTNode, __args: *mut ASTNode) {
        __construct_at_ASTNode_ASTNode_ASTNode_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ASTNode_0(p1: allocator<ASTNode>, __p: *mut ASTNode) { __destroy_at_ASTNode(__p); }
}

impl allocator_traits<allocator<IRObject>> {
    #[inline]
    pub unsafe fn construct_IRObject_0(p1: allocator<IRObject>, __p: *mut IRObject) {
        __construct_at_IRObject_IRObject_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_09b2e(
        p1: allocator<IRObject>,
        __p: *mut IRObject,
        __args: *const IRObject,
    ) {
        __construct_at_IRObject_3719(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_c2f29(
        p1: allocator<IRObject>,
        __p: *mut IRObject,
        __args: *mut IRObject,
    ) {
        __construct_at_IRObject_cad2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_IRObject_IRObject_0(p1: allocator<IRObject>, __p: *mut IRObject, __args: *mut IRObject) {
        __construct_at_IRObject_IRObject_IRObject_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_IRObject_0(p1: allocator<IRObject>, __p: *mut IRObject) { __destroy_at_IRObject(__p); }
}

impl allocator_traits<allocator<Frame>> {
    #[inline]
    pub unsafe fn construct_Frame_Frame_0(p1: allocator<Frame>, __p: *mut Frame, __args: *mut Frame) {
        __construct_at_Frame_Frame_Frame_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Frame_cadf(p1: allocator<Frame>, __p: *mut Frame, __args: *mut *mut Regexp, __args_4: i32) {
        __construct_at_Frame_a8d9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_Frame_0(p1: allocator<Frame>, __p: *mut Frame) { __destroy_at_Frame(__p); }
}

impl allocator_traits<allocator<PrefilterTree_Entry>> {
    #[inline]
    pub unsafe fn construct_Entry_0(p1: allocator<PrefilterTree_Entry>, __p: *mut PrefilterTree_Entry) {
        __construct_at_Entry_Entry_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_23816(
        p1: allocator<PrefilterTree_Entry>,
        __p: *mut PrefilterTree_Entry,
        __args: *mut PrefilterTree_Entry,
    ) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_d2edb(
        p1: allocator<PrefilterTree_Entry>,
        __p: *mut PrefilterTree_Entry,
    ) {
        __destroy_at_Entry(__p);
    }
}

impl allocator_traits<allocator<Splice>> {
    #[inline]
    pub unsafe fn construct_Splice_7533(
        p1: allocator<Splice>,
        __p: *mut Splice,
        __args: *mut Regexp,
        __args_4: *mut *mut Regexp,
        __args_5: i32,
    ) {
        __construct_at_Splice_d7b1(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_5591>> {
    #[inline]
    pub unsafe fn construct_4302(
        p1: allocator<__hash_node_5591>,
        __p: *mut pair<i32, String16>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_d43f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_a10f> {
    #[inline]
    pub unsafe fn construct_fde3(
        p1: allocator_a10f,
        __p: *mut pair_const_string_bool,
        __args: *mut pair<*mut i8, bool>,
    ) {
        __construct_at_2ba9(__p, __args);
    }
}

impl allocator_traits<allocator_5354> {
    #[inline]
    pub unsafe fn construct_39b6(
        p1: allocator_5354,
        __p: *mut pair_const_string_unique_ptr_Entry,
        __args: *const i8,
        __args_4: *mut *mut rt::c_void,
    ) {
        __construct_at_a708(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_3fda(p1: allocator_5354, __p: *mut pair_const_string_unique_ptr_Entry) {
        __destroy_at_60bb(__p);
    }
}

impl allocator_traits<allocator_1011> {
    #[inline]
    pub unsafe fn construct_6408(
        p1: allocator_1011,
        __p: *mut pair_const_string_CachedKey,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_20e3(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_54bb>> {
    #[inline]
    pub unsafe fn construct_b990(
        p1: allocator<__hash_node_54bb>,
        __p: *mut pair<u32, BranchHintMap>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut u32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_2294(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__list_node_261e>> {
    #[inline]
    pub unsafe fn construct_db86(
        p1: allocator<__list_node_261e>,
        __p: *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks>,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_4: *mut TimeTicks,
    ) {
        __construct_at_6535(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_pair_unique_ptr_Task_TimeTicks_0(
        p1: allocator<__list_node_261e>,
        __p: *mut pair<__Cr_unique_ptr_Task_abff1, TimeTicks>,
    ) {
        __destroy_at_pair_unique_ptr_Task_TimeTicks(__p);
    }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn construct_JumpTablePatcher_5ebc(
        p1: allocator<__list_node<JumpTablePatcher>>,
        __p: *mut JumpTablePatcher,
        __args: *mut Isolate,
        __args_4: usize,
        __args_5: i32,
        __args_6: usize,
        __args_7: usize,
        __args_8: *mut Mutex,
    ) {
        __construct_at_JumpTablePatcher_61f6(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn destroy_JumpTablePatcher_0(p1: allocator<__list_node<JumpTablePatcher>>, __p: *mut JumpTablePatcher) {
        __destroy_at_JumpTablePatcher(__p);
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn construct_JumpTableRunner_111c(
        p1: allocator<__list_node<JumpTableRunner>>,
        __p: *mut JumpTableRunner,
        __args: *mut Isolate,
        __args_4: usize,
        __args_5: i32,
    ) {
        __construct_at_JumpTableRunner_38a2(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_JumpTableRunner_0(p1: allocator<__list_node<JumpTableRunner>>, __p: *mut JumpTableRunner) {
        __destroy_at_JumpTableRunner(__p);
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn __Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_2aa4d(
        p1: allocator<__list_node<ThreadWithNewIsolate>>,
        __p: *mut ThreadWithNewIsolate,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) {
        __construct_at_ecf7(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_8bd42(
        p1: allocator<__list_node<ThreadWithNewIsolate>>,
        __p: *mut ThreadWithNewIsolate,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) {
        __construct_at_bd70(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ThreadWithNewIsolate_0(
        p1: allocator<__list_node<ThreadWithNewIsolate>>,
        __p: *mut ThreadWithNewIsolate,
    ) {
        __destroy_at_ThreadWithNewIsolate(__p);
    }
}

impl allocator_traits<allocator<__tree_node___value_type_i32_i32_void_ptr>> {
    #[inline]
    pub unsafe fn construct_7005(
        p1: allocator<__tree_node___value_type_i32_i32_void_ptr>,
        __p: *mut pair<i32, i32>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_39ed7<*const i32>,
    ) {
        __construct_at_8866(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_d23a> {
    #[inline]
    pub unsafe fn construct_22b8(
        p1: allocator_d23a,
        __p: *mut pair_const_i32_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_febd(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_e7c9> {
    #[inline]
    pub unsafe fn construct_f4c8(
        p1: allocator_e7c9,
        __p: *mut pair_const_i32_MoveOnlyType_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const i32>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_ea4b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_b507(
        p1: allocator_e7c9,
        __p: *mut pair_const_i32_MoveOnlyType_i32,
        __args: *mut pair_const_i32_MoveOnlyType_i32,
    ) {
        __construct_at_f055(__p, __args);
    }
}

impl allocator_traits<allocator_856a> {
    #[inline]
    pub unsafe fn construct_d319(
        p1: allocator_856a,
        __p: *mut pair_const_string_Value,
        __args: *mut pair_const_string_Value,
    ) {
        __construct_at_3c64(__p, __args);
    }
}

impl allocator_traits<allocator_5891> {
    #[inline]
    pub unsafe fn construct_f66b(
        p1: allocator_5891,
        __p: *mut pair_const_string_Global_Module,
        __args: *mut basic_string<i8>,
        __args_4: *mut Global<Module>,
    ) {
        __construct_at_909f(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn destroy_c37b(p1: allocator_5891, __p: *mut pair_const_string_Global_Module) {
        __destroy_at_pair_const_string_Global_Module(__p);
    }
}

impl allocator_traits<allocator_f882> {
    #[inline]
    pub unsafe fn construct_c1ab(
        p1: allocator_f882,
        __p: *mut pair_const_string_CapturedOperation,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_eda1(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_990d(
        p1: allocator_f882,
        __p: *mut pair_const_string_CapturedOperation,
        __args: *mut pair_const_string_CapturedOperation,
    ) {
        __construct_at_f3c2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_e879(p1: allocator_f882, __p: *mut pair_const_string_CapturedOperation) {
        __destroy_at_230f(__p);
    }
}

impl allocator_traits<allocator_4e6e> {
    #[inline]
    pub unsafe fn construct_5bc3(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_dac3(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_94d0> {
    #[inline]
    pub unsafe fn construct_81c8(
        p1: allocator_94d0,
        __p: *mut pair_const_usize_MoveOnlyType_usize,
        __args: *mut pair_const_usize_MoveOnlyType_usize,
    ) {
        __construct_at_24e7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3ebf(
        p1: allocator_94d0,
        __p: *mut pair_const_usize_MoveOnlyType_usize,
        __args: usize,
        __args_4: *mut MoveOnlyType<usize>,
    ) {
        __construct_at_ae30(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<list_CopyableAny>> {
    #[inline]
    pub unsafe fn construct_list_CopyableAny_6ecf(
        p1: allocator<list_CopyableAny>,
        __p: *mut list_CopyableAny,
        __args: *const list_CopyableAny,
    ) {
        __construct_at_list_CopyableAny_d636(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_list_CopyableAny_0(p1: allocator<list_CopyableAny>, __p: *mut list_CopyableAny) {
        __destroy_at_list_CopyableAny(__p);
    }
}

impl allocator_traits<allocator<list_ElementOfImplCorpusType>> {
    #[inline]
    pub unsafe fn construct_e448(
        p1: allocator<list_ElementOfImplCorpusType>,
        __p: *mut list_ElementOfImplCorpusType,
        __args: *const list_ElementOfImplCorpusType,
    ) {
        __construct_at_dcd9(__p, __args);
    }
}

impl allocator_traits<allocator<list_i32>> {
    #[inline]
    pub unsafe fn construct_list_i32_list_i32_ref_0(
        p1: allocator<list_i32>,
        __p: *mut list_i32,
        __args: *const list_i32,
    ) {
        __construct_at_list_i32_c99a(__p, __args);
    }
}

impl allocator_traits<allocator<list_6dd3>> {
    #[inline]
    pub unsafe fn construct_71f6(p1: allocator<list_6dd3>, __p: *mut list_6dd3, __args: *const list_6dd3) {
        __construct_at_46de(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_0794(p1: allocator<list_6dd3>, __p: *mut list_6dd3) { __destroy_at_a2bd(__p); }
}

impl allocator_traits<allocator<list_tuple_string_CopyableAny>> {
    #[inline]
    pub unsafe fn construct_b2ec(
        p1: allocator<list_tuple_string_CopyableAny>,
        __p: *mut list_tuple_string_CopyableAny,
        __args: *const list_tuple_string_CopyableAny,
    ) {
        __construct_at_cffc(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_list_tuple_string_CopyableAny_0(
        p1: allocator<list_tuple_string_CopyableAny>,
        __p: *mut list_tuple_string_CopyableAny,
    ) {
        __destroy_at_list_tuple_string_CopyableAny(__p);
    }
}

impl allocator_traits<allocator<list_c7b7>> {
    #[inline]
    pub unsafe fn construct_f593(p1: allocator<list_c7b7>, __p: *mut list_c7b7, __args: *const list_c7b7) {
        __construct_at_b245(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_cb63(p1: allocator<list_c7b7>, __p: *mut list_c7b7) { __destroy_at_8557(__p); }
}

impl allocator_traits<allocator<list_24c3>> {
    #[inline]
    pub unsafe fn construct_cb08(p1: allocator<list_24c3>, __p: *mut list_24c3, __args: *const list_24c3) {
        __construct_at_7413(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2a61(p1: allocator<list_24c3>, __p: *mut list_24c3, __args: *mut list_24c3) {
        __construct_at_de13(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_e316(p1: allocator<list_24c3>, __p: *mut list_24c3) { __destroy_at_2687(__p); }
}

impl allocator_traits<allocator<map_i32_i32>> {
    #[inline]
    pub unsafe fn construct_map_i32_i32_0(p1: allocator<map_i32_i32>, __p: *mut map_i32_i32) {
        __construct_at_map_i32_i32_map_i32_i32_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_map_i32_i32_map_i32_i32_0(
        p1: allocator<map_i32_i32>,
        __p: *mut map_i32_i32,
        __args: *mut map_i32_i32,
    ) {
        __construct_at_map_i32_i32_1b3f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_map_i32_i32_0(p1: allocator<map_i32_i32>, __p: *mut map_i32_i32) {
        __destroy_at_map_i32_i32(__p);
    }
}

impl allocator_traits<allocator_optional_ASTNode> {
    #[inline]
    pub unsafe fn construct_optional_ASTNode_148b(
        p1: allocator_optional_ASTNode,
        __p: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
        __args: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        __construct_at_optional_ASTNode_dcd5(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_optional_ASTNode_0(
        p1: allocator_optional_ASTNode,
        __p: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        __destroy_at_optional_ASTNode(__p);
    }
}

impl allocator_traits_allocator_optional_i32 {
    #[inline]
    pub unsafe fn construct_optional_i32_0(
        p1: allocator<__Cr_optional_15d95<i32>>,
        __p: *mut __Cr_optional_15d95<i32>,
    ) {
        __construct_at_optional_i32_optional_i32_ptr(__p);
    }
}

impl allocator_traits<allocator<pair_const_string_f1fd>> {
    #[inline]
    pub unsafe fn construct_04a2(
        p1: allocator<pair_const_string_f1fd>,
        __p: *mut pair_const_string_f1fd,
        __args: *mut pair_const_string_f1fd,
    ) {
        __construct_at_354d(__p, __args);
    }
}

impl allocator_traits<allocator_pair_vector_i32_vector_i32> {
    #[inline]
    pub unsafe fn construct_c6c1(
        p1: allocator_pair_vector_i32_vector_i32,
        __p: *mut pair<vector_i32, vector_i32>,
        __args: *const pair<vector_i32, vector_i32>,
    ) {
        __construct_at_5fd2(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_pair_vector_i32_vector_i32_0(
        p1: allocator_pair_vector_i32_vector_i32,
        __p: *mut pair<vector_i32, vector_i32>,
    ) {
        __destroy_at_pair_vector_i32_vector_i32(__p);
    }
}

impl allocator_traits<allocator<pair_3bd7>> {
    #[inline]
    pub unsafe fn construct_1e9c(p1: allocator<pair_3bd7>, __p: *mut pair_3bd7, __args: *const pair_3bd7) {
        __construct_at_b333(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_d543(p1: allocator<pair_3bd7>, __p: *mut pair_3bd7) { __destroy_at_911c(__p); }
}

impl allocator_traits<allocator<pair_const_u32_string>> {
    #[inline]
    pub unsafe fn construct_pair_u32_string_d14f(
        p1: allocator<pair_const_u32_string>,
        __p: *mut pair_const_u32_string,
        __args: u32,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_pair_u32_string_7e62(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_32115>> {
    #[inline]
    pub unsafe fn construct_21e0(
        p1: allocator<__Cr_shared_ptr_TestInfo_32115>,
        __p: *mut __Cr_shared_ptr_TestInfo_32115,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<RandomNumberGeneratorTest, i32>,
    ) {
        __construct_at_2aa4(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_48e9b>> {
    #[inline]
    pub unsafe fn construct_2204(
        p1: allocator<__Cr_shared_ptr_TestInfo_48e9b>,
        __p: *mut __Cr_shared_ptr_TestInfo_48e9b,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            BytecodeVerifierForbiddenRuntimeFunctionTest,
            Runtime_FunctionId,
        >,
    ) {
        __construct_at_627e(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_a4087>> {
    #[inline]
    pub unsafe fn construct_c811(
        p1: allocator<__Cr_shared_ptr_TestInfo_a4087>,
        __p: *mut __Cr_shared_ptr_TestInfo_a4087,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<ExperimentalFlagImplicationTest, FlagAndName>,
    ) {
        __construct_at_cad0(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_ace03>> {
    #[inline]
    pub unsafe fn construct_6477(
        p1: allocator<__Cr_shared_ptr_TestInfo_ace03>,
        __p: *mut __Cr_shared_ptr_TestInfo_ace03,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<MicrotaskQueueTest, MicrotaskQueueTestConfig>,
    ) {
        __construct_at_25ba(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_e1c50>> {
    #[inline]
    pub unsafe fn construct_bed1(
        p1: allocator<__Cr_shared_ptr_TestInfo_e1c50>,
        __p: *mut __Cr_shared_ptr_TestInfo_e1c50,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<SlotConstraintTest, tuple_ParameterType_i32>,
    ) {
        __construct_at_7078(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_e090a>> {
    #[inline]
    pub unsafe fn construct_964d(
        p1: allocator<__Cr_shared_ptr_TestInfo_e090a>,
        __p: *mut __Cr_shared_ptr_TestInfo_e090a,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<CommonSharedOperatorTest, SharedOperator>,
    ) {
        __construct_at_6bbd(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_70141>> {
    #[inline]
    pub unsafe fn construct_25c5(
        p1: allocator<__Cr_shared_ptr_TestInfo_70141>,
        __p: *mut __Cr_shared_ptr_TestInfo_70141,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            JSSharedOperatorTest,
            crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        >,
    ) {
        __construct_at_4711(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_d1edd>> {
    #[inline]
    pub unsafe fn construct_ce5c(
        p1: allocator<__Cr_shared_ptr_TestInfo_d1edd>,
        __p: *mut __Cr_shared_ptr_TestInfo_d1edd,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<MachineLoadOperatorTest, tuple_ce01>,
    ) {
        __construct_at_ae3b(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_dd7a5>> {
    #[inline]
    pub unsafe fn construct_f2e3(
        p1: allocator<__Cr_shared_ptr_TestInfo_dd7a5>,
        __p: *mut __Cr_shared_ptr_TestInfo_dd7a5,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<MachineStoreOperatorTest, tuple_d5eb>,
    ) {
        __construct_at_6c8e(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_292c7>> {
    #[inline]
    pub unsafe fn construct_f5e0(
        p1: allocator<__Cr_shared_ptr_TestInfo_292c7>,
        __p: *mut __Cr_shared_ptr_TestInfo_292c7,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedElementAccessOperatorTest, ElementAccess>,
    ) {
        __construct_at_7457(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_b1149>> {
    #[inline]
    pub unsafe fn construct_abcd(
        p1: allocator<__Cr_shared_ptr_TestInfo_b1149>,
        __p: *mut __Cr_shared_ptr_TestInfo_b1149,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<SimplifiedPureOperatorTest, PureOperator>,
    ) {
        __construct_at_eee7(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_58c94>> {
    #[inline]
    pub unsafe fn construct_7520(
        p1: allocator<__Cr_shared_ptr_TestInfo_58c94>,
        __p: *mut __Cr_shared_ptr_TestInfo_58c94,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerSmallLoopTest, BoundedLoop>,
    ) {
        __construct_at_418a(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_47978>> {
    #[inline]
    pub unsafe fn construct_61e3(
        p1: allocator<__Cr_shared_ptr_TestInfo_47978>,
        __p: *mut __Cr_shared_ptr_TestInfo_47978,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<LoopUnrollingAnalyzerPartialUnrollTest, BoundedPartialLoop>,
    ) {
        __construct_at_03e7(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_a4fb9>> {
    #[inline]
    pub unsafe fn construct_a9f3(
        p1: allocator<__Cr_shared_ptr_TestInfo_a4fb9>,
        __p: *mut __Cr_shared_ptr_TestInfo_a4fb9,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            MachineType,
        >,
    ) {
        __construct_at_34af(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_8fbc1>> {
    #[inline]
    pub unsafe fn construct_bdea(
        p1: allocator<__Cr_shared_ptr_TestInfo_8fbc1>,
        __p: *mut __Cr_shared_ptr_TestInfo_8fbc1,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            BinaryOperation,
        >,
    ) {
        __construct_at_41a3(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_acf37>> {
    #[inline]
    pub unsafe fn construct_bd2f(
        p1: allocator<__Cr_shared_ptr_TestInfo_acf37>,
        __p: *mut __Cr_shared_ptr_TestInfo_acf37,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            LoadWithToInt64Extension,
        >,
    ) {
        __construct_at_fe13(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_e733f>> {
    #[inline]
    pub unsafe fn construct_827b(
        p1: allocator<__Cr_shared_ptr_TestInfo_e733f>,
        __p: *mut __Cr_shared_ptr_TestInfo_e733f,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            MachInst2,
        >,
    ) {
        __construct_at_8460(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_906d9>> {
    #[inline]
    pub unsafe fn construct_e162(
        p1: allocator<__Cr_shared_ptr_TestInfo_906d9>,
        __p: *mut __Cr_shared_ptr_TestInfo_906d9,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorMemoryAccessTest, MemoryAccess>,
    ) {
        __construct_at_0528(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_36875>> {
    #[inline]
    pub unsafe fn construct_c9f5(
        p1: allocator<__Cr_shared_ptr_TestInfo_36875>,
        __p: *mut __Cr_shared_ptr_TestInfo_36875,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorAddSub128Test, AddOrSub128>,
    ) {
        __construct_at_0f16(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_ac99e>> {
    #[inline]
    pub unsafe fn construct_48f6(
        p1: allocator<__Cr_shared_ptr_TestInfo_ac99e>,
        __p: *mut __Cr_shared_ptr_TestInfo_ac99e,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<TurboshaftInstructionSelectorSIMDArchShuffleTest, ArchShuffle>,
    ) {
        __construct_at_bcb0(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_d00de>> {
    #[inline]
    pub unsafe fn construct_7ea4(
        p1: allocator<__Cr_shared_ptr_TestInfo_d00de>,
        __p: *mut __Cr_shared_ptr_TestInfo_d00de,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            OverflowBinopOp,
        >,
    ) {
        __construct_at_e330(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_03b8b>> {
    #[inline]
    pub unsafe fn construct_ff3d(
        p1: allocator<__Cr_shared_ptr_TestInfo_03b8b>,
        __p: *mut __Cr_shared_ptr_TestInfo_03b8b,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            ShuffleWithZeroInput,
        >,
    ) {
        __construct_at_3fbc(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_f29e3>> {
    #[inline]
    pub unsafe fn construct_9001(
        p1: allocator<__Cr_shared_ptr_TestInfo_f29e3>,
        __p: *mut __Cr_shared_ptr_TestInfo_f29e3,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            SwizzleConstants,
        >,
    ) {
        __construct_at_2d12(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_01db1>> {
    #[inline]
    pub unsafe fn construct_2501(
        p1: allocator<__Cr_shared_ptr_TestInfo_01db1>,
        __p: *mut __Cr_shared_ptr_TestInfo_01db1,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<BytecodeGeneratorTest, path>,
    ) {
        __construct_at_0a21(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_26190>> {
    #[inline]
    pub unsafe fn construct_2ed1(
        p1: allocator<__Cr_shared_ptr_TestInfo_26190>,
        __p: *mut __Cr_shared_ptr_TestInfo_26190,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<SourcePositionTest, tuple_i32_TestCaseData>,
    ) {
        __construct_at_bdfe(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_99cfa>> {
    #[inline]
    pub unsafe fn construct_228c(
        p1: allocator<__Cr_shared_ptr_TestInfo_99cfa>,
        __p: *mut __Cr_shared_ptr_TestInfo_99cfa,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) {
        __construct_at_b108(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_9a36f>> {
    #[inline]
    pub unsafe fn construct_9952(
        p1: allocator<__Cr_shared_ptr_TestInfo_9a36f>,
        __p: *mut __Cr_shared_ptr_TestInfo_9a36f,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicInvalidPacked,
            tuple_ValueType_SharedFlag,
        >,
    ) {
        __construct_at_0734(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_89a4d>> {
    #[inline]
    pub unsafe fn construct_233f(
        p1: allocator<__Cr_shared_ptr_TestInfo_89a4d>,
        __p: *mut __Cr_shared_ptr_TestInfo_89a4d,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            FunctionBodyDecoderTestAtomicRMWInvalid,
            tuple_ValueType_bool_SharedFlag,
        >,
    ) {
        __construct_at_6583(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_22a01>> {
    #[inline]
    pub unsafe fn construct_c258(
        p1: allocator<__Cr_shared_ptr_TestInfo_22a01>,
        __p: *mut __Cr_shared_ptr_TestInfo_22a01,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestOnBothMemoryTypes, AddressType>,
    ) {
        __construct_at_531e(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_b693c>> {
    #[inline]
    pub unsafe fn construct_8a29(
        p1: allocator<__Cr_shared_ptr_TestInfo_b693c>,
        __p: *mut __Cr_shared_ptr_TestInfo_b693c,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<FunctionBodyDecoderTestTable64, AddressType>,
    ) {
        __construct_at_104d(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_42626>> {
    #[inline]
    pub unsafe fn construct_0df1(
        p1: allocator<__Cr_shared_ptr_TestInfo_42626>,
        __p: *mut __Cr_shared_ptr_TestInfo_42626,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<
            ParameterizedMemoryProtectionTestWithSignalHandling,
            tuple_bool_bool,
        >,
    ) {
        __construct_at_d342(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_4a05c>> {
    #[inline]
    pub unsafe fn construct_15bf(
        p1: allocator<__Cr_shared_ptr_TestInfo_4a05c>,
        __p: *mut __Cr_shared_ptr_TestInfo_4a05c,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<TrapHandlerTest, TrapHandlerStyle>,
    ) {
        __construct_at_e66e(__p, __args);
    }
}

impl allocator_traits<allocator<__Cr_shared_ptr_TestInfo_012c5>> {
    #[inline]
    pub unsafe fn construct_8a23(
        p1: allocator<__Cr_shared_ptr_TestInfo_012c5>,
        __p: *mut __Cr_shared_ptr_TestInfo_012c5,
        __args: *mut ParameterizedTestSuiteInfo_TestInfo<WasmUseCounterTest, CompileType>,
    ) {
        __construct_at_dced(__p, __args);
    }
}

impl allocator_traits<allocator_string_view> {
    #[inline]
    pub unsafe fn construct_string_view_0(p1: allocator_string_view, __p: *mut basic_string_view<i8, char_traits_i8>) {
        __construct_at_string_view_string_view_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_string_view_raw_view_ref_0(
        p1: allocator_string_view,
        __p: *mut basic_string_view<i8, char_traits_i8>,
        __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) {
        __construct_at_string_view_3334(__p, __args);
    }
}

impl allocator_traits<allocator<tuple_bool_bool>> {
    #[inline]
    pub unsafe fn construct_tuple_bool_bool_e185(
        p1: allocator<tuple_bool_bool>,
        __p: *mut tuple_bool_bool,
        __args: bool,
        __args_4: bool,
    ) {
        __construct_at_tuple_bool_bool_e22f(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_CopyableAny_7dda>> {
    #[inline]
    pub unsafe fn construct_fd2b(
        p1: allocator<tuple_CopyableAny_7dda>,
        __p: *mut tuple_CopyableAny_7dda,
        __args: *const tuple_CopyableAny_7dda,
    ) {
        __construct_at_e705(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6e28(
        p1: allocator<tuple_CopyableAny_7dda>,
        __p: *mut tuple_CopyableAny_7dda,
        __args: *mut tuple_CopyableAny_7dda,
    ) {
        __construct_at_52ee(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_6899(p1: allocator<tuple_CopyableAny_7dda>, __p: *mut tuple_CopyableAny_7dda) {
        __destroy_at_1b4f(__p);
    }
}

impl allocator_traits<allocator<tuple_CopyableAny_aefe>> {
    #[inline]
    pub unsafe fn construct_06de(
        p1: allocator<tuple_CopyableAny_aefe>,
        __p: *mut tuple_CopyableAny_aefe,
        __args: *const tuple_CopyableAny_aefe,
    ) {
        __construct_at_581c(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7fc9(
        p1: allocator<tuple_CopyableAny_aefe>,
        __p: *mut tuple_CopyableAny_aefe,
        __args: *mut tuple_CopyableAny_aefe,
    ) {
        __construct_at_98df(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_eb58(p1: allocator<tuple_CopyableAny_aefe>, __p: *mut tuple_CopyableAny_aefe) {
        __destroy_at_91d1(__p);
    }
}

impl allocator_traits<allocator<tuple_CopyableAny_CopyableAny>> {
    #[inline]
    pub unsafe fn construct_d7bd(
        p1: allocator<tuple_CopyableAny_CopyableAny>,
        __p: *mut tuple_CopyableAny_CopyableAny,
        __args: *const tuple_CopyableAny_CopyableAny,
    ) {
        __construct_at_6486(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_584c(
        p1: allocator<tuple_CopyableAny_CopyableAny>,
        __p: *mut tuple_CopyableAny_CopyableAny,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        __construct_at_0886(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_CopyableAny_CopyableAny_0(
        p1: allocator<tuple_CopyableAny_CopyableAny>,
        __p: *mut tuple_CopyableAny_CopyableAny,
    ) {
        __destroy_at_tuple_CopyableAny_CopyableAny(__p);
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn construct_76cd(
        p1: allocator<__Cr_tuple_39ed7<CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<CopyableAny>,
        __args: *const __Cr_tuple_39ed7<CopyableAny>,
    ) {
        __construct_at_d216(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7c63(
        p1: allocator<__Cr_tuple_39ed7<CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<CopyableAny>,
        __args: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) {
        __construct_at_5248(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_CopyableAny_0(
        p1: allocator<__Cr_tuple_39ed7<CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) {
        __destroy_at_tuple_CopyableAny(__p);
    }
}

impl allocator_traits<allocator<tuple_b38f>> {
    #[inline]
    pub unsafe fn construct_716b(p1: allocator<tuple_b38f>, __p: *mut tuple_b38f, __args: *const tuple_b38f) {
        __construct_at_8cdc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5d11(p1: allocator<tuple_b38f>, __p: *mut tuple_b38f, __args: *mut tuple_b38f) {
        __construct_at_bd12(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_d465(p1: allocator<tuple_b38f>, __p: *mut tuple_b38f) { __destroy_at_4e15(__p); }
}

impl allocator_traits<allocator<tuple_1705>> {
    #[inline]
    pub unsafe fn construct_dadf(p1: allocator<tuple_1705>, __p: *mut tuple_1705, __args: *const tuple_1705) {
        __construct_at_464e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ad11(p1: allocator<tuple_1705>, __p: *mut tuple_1705, __args: *mut tuple_1705) {
        __construct_at_642a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_1121(p1: allocator<tuple_1705>, __p: *mut tuple_1705) { __destroy_at_947c(__p); }
}

impl allocator_traits<allocator<tuple_c20e>> {
    #[inline]
    pub unsafe fn construct_0676(p1: allocator<tuple_c20e>, __p: *mut tuple_c20e, __args: *const tuple_c20e) {
        __construct_at_2592(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b9fd(p1: allocator<tuple_c20e>, __p: *mut tuple_c20e, __args: *mut tuple_c20e) {
        __construct_at_8414(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_cda6(p1: allocator<tuple_c20e>, __p: *mut tuple_c20e) { __destroy_at_94c0(__p); }
}

impl allocator_traits<allocator<tuple_5abf>> {
    #[inline]
    pub unsafe fn construct_351a(p1: allocator<tuple_5abf>, __p: *mut tuple_5abf, __args: *const tuple_5abf) {
        __construct_at_3cc1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d008(p1: allocator<tuple_5abf>, __p: *mut tuple_5abf, __args: *mut tuple_5abf) {
        __construct_at_496e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_5a77(p1: allocator<tuple_5abf>, __p: *mut tuple_5abf) { __destroy_at_94a2(__p); }
}

impl allocator_traits<allocator<tuple_8723>> {
    #[inline]
    pub unsafe fn construct_00d0(p1: allocator<tuple_8723>, __p: *mut tuple_8723, __args: *const tuple_8723) {
        __construct_at_c735(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_02db(p1: allocator<tuple_8723>, __p: *mut tuple_8723, __args: *mut tuple_8723) {
        __construct_at_5ffd(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_fc4e(p1: allocator<tuple_8723>, __p: *mut tuple_8723) { __destroy_at_8ac7(__p); }
}

impl allocator_traits<allocator<tuple_292b>> {
    #[inline]
    pub unsafe fn construct_dbc5(p1: allocator<tuple_292b>, __p: *mut tuple_292b, __args: *const tuple_292b) {
        __construct_at_ed96(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9777(p1: allocator<tuple_292b>, __p: *mut tuple_292b, __args: *mut tuple_292b) {
        __construct_at_dede(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_baa0(p1: allocator<tuple_292b>, __p: *mut tuple_292b) { __destroy_at_c274(__p); }
}

impl allocator_traits<allocator<tuple_ASTNode_CopyableAny_CopyableAny>> {
    #[inline]
    pub unsafe fn construct_ba98(
        p1: allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
        __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __args: *const tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __construct_at_3b9e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ddfa(
        p1: allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
        __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __construct_at_c02f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_a97c(
        p1: allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
        __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __destroy_at_6dbe(__p);
    }
}

impl allocator_traits<allocator<tuple_i32_i32_vector_u8_bool>> {
    #[inline]
    pub unsafe fn construct_bdc1(
        p1: allocator<tuple_i32_i32_vector_u8_bool>,
        __p: *mut tuple_i32_i32_vector_u8_bool,
        __args: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __construct_at_7937(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d57c(
        p1: allocator<tuple_i32_i32_vector_u8_bool>,
        __p: *mut tuple_i32_i32_vector_u8_bool,
        __args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __construct_at_d6fa(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_i32_i32_vector_u8_bool_0(
        p1: allocator<tuple_i32_i32_vector_u8_bool>,
        __p: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __destroy_at_tuple_i32_i32_vector_u8_bool(__p);
    }
}

impl allocator_traits<allocator<tuple_i32_i32_vector_u8>> {
    #[inline]
    pub unsafe fn construct_8d88(
        p1: allocator<tuple_i32_i32_vector_u8>,
        __p: *mut tuple_i32_i32_vector_u8,
        __args: *const tuple_i32_i32_vector_u8,
    ) {
        __construct_at_831d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1950(
        p1: allocator<tuple_i32_i32_vector_u8>,
        __p: *mut tuple_i32_i32_vector_u8,
        __args: *mut tuple_i32_i32_vector_u8,
    ) {
        __construct_at_27f4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_i32_i32_vector_u8_0(
        p1: allocator<tuple_i32_i32_vector_u8>,
        __p: *mut tuple_i32_i32_vector_u8,
    ) {
        __destroy_at_tuple_i32_i32_vector_u8(__p);
    }
}

impl allocator_traits<allocator<tuple_i32_TestCaseData>> {
    #[inline]
    pub unsafe fn construct_bc89(
        p1: allocator<tuple_i32_TestCaseData>,
        __p: *mut tuple_i32_TestCaseData,
        __args: i32,
        __args_4: *const TestCaseData,
    ) {
        __construct_at_c03a(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn construct_1c55(
        p1: allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<list_CopyableAny>,
        __args: *const __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __construct_at_05e4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_list_CopyableAny_0(
        p1: allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        __destroy_at_tuple_list_CopyableAny(__p);
    }
}

impl allocator_traits<allocator<tuple_list_i32_list_i32>> {
    #[inline]
    pub unsafe fn construct_5f79(
        p1: allocator<tuple_list_i32_list_i32>,
        __p: *mut tuple_list_i32_list_i32,
        __args: *const tuple_list_i32_list_i32,
    ) {
        __construct_at_c36b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9d9e(
        p1: allocator<tuple_list_i32_list_i32>,
        __p: *mut tuple_list_i32_list_i32,
        __args: *mut tuple_list_i32_list_i32,
    ) {
        __construct_at_70e9(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_list_i32_list_i32_0(
        p1: allocator<tuple_list_i32_list_i32>,
        __p: *mut tuple_list_i32_list_i32,
    ) {
        __destroy_at_tuple_list_i32_list_i32(__p);
    }
}

impl allocator_traits<allocator<tuple_fff1>> {
    #[inline]
    pub unsafe fn construct_835a(p1: allocator<tuple_fff1>, __p: *mut tuple_fff1, __args: *const tuple_fff1) {
        __construct_at_dc28(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7269(p1: allocator<tuple_fff1>, __p: *mut tuple_fff1, __args: *mut tuple_fff1) {
        __construct_at_8e0e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_6918(p1: allocator<tuple_fff1>, __p: *mut tuple_fff1) { __destroy_at_370e(__p); }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn construct_7f51(
        p1: allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __args: *const __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __construct_at_6bcc(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_08da(
        p1: allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
        __p: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        __destroy_at_48e5(__p);
    }
}

impl allocator_traits<allocator<tuple_4b37>> {
    #[inline]
    pub unsafe fn construct_ee7e(p1: allocator<tuple_4b37>, __p: *mut tuple_4b37, __args: *const tuple_4b37) {
        __construct_at_dfa6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3a1b(p1: allocator<tuple_4b37>, __p: *mut tuple_4b37, __args: *mut tuple_4b37) {
        __construct_at_886e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ae6e(p1: allocator<tuple_4b37>, __p: *mut tuple_4b37) { __destroy_at_4a10(__p); }
}

impl allocator_traits<allocator<tuple_7018>> {
    #[inline]
    pub unsafe fn construct_600d(p1: allocator<tuple_7018>, __p: *mut tuple_7018, __args: *const tuple_7018) {
        __construct_at_dd64(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2385(p1: allocator<tuple_7018>, __p: *mut tuple_7018, __args: *mut tuple_7018) {
        __construct_at_094c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_eb8f(p1: allocator<tuple_7018>, __p: *mut tuple_7018) { __destroy_at_21a5(__p); }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn construct_cbbc(
        p1: allocator<__Cr_tuple_39ed7<list_c801>>,
        __p: *mut __Cr_tuple_39ed7<list_c801>,
        __args: *const __Cr_tuple_39ed7<list_c801>,
    ) {
        __construct_at_fc5e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_608e(p1: allocator<__Cr_tuple_39ed7<list_c801>>, __p: *mut __Cr_tuple_39ed7<list_c801>) {
        __destroy_at_efb4(__p);
    }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn construct_0b1d(
        p1: allocator<__Cr_tuple_39ed7<list_24c3>>,
        __p: *mut __Cr_tuple_39ed7<list_24c3>,
        __args: *const __Cr_tuple_39ed7<list_24c3>,
    ) {
        __construct_at_bee4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_70b4(
        p1: allocator<__Cr_tuple_39ed7<list_24c3>>,
        __p: *mut __Cr_tuple_39ed7<list_24c3>,
        __args: *mut __Cr_tuple_39ed7<list_24c3>,
    ) {
        __construct_at_6290(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_d1df(p1: allocator<__Cr_tuple_39ed7<list_24c3>>, __p: *mut __Cr_tuple_39ed7<list_24c3>) {
        __destroy_at_b521(__p);
    }
}

impl allocator_traits<allocator<tuple_string_string>> {
    #[inline]
    pub unsafe fn construct_cd9a(
        p1: allocator<tuple_string_string>,
        __p: *mut tuple_string_string,
        __args: *const tuple_string_string,
    ) {
        __construct_at_319a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_43d0(
        p1: allocator<tuple_string_string>,
        __p: *mut tuple_string_string,
        __args: *mut tuple_string_string,
    ) {
        __construct_at_6d8f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_string_string_0(p1: allocator<tuple_string_string>, __p: *mut tuple_string_string) {
        __destroy_at_tuple_string_string(__p);
    }
}

impl allocator_traits<allocator_tuple_string> {
    #[inline]
    pub unsafe fn construct_tuple_string_tuple_string_ref_0(
        p1: allocator_tuple_string,
        __p: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        __args: *const __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __construct_at_tuple_string_5ab0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_string_string_0(
        p1: allocator_tuple_string,
        __p: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) {
        __construct_at_tuple_string_4be1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_string_tuple_string_0(
        p1: allocator_tuple_string,
        __p: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        __args: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        __construct_at_tuple_string_8358(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_string_0(p1: allocator_tuple_string, __p: *mut __Cr_tuple_39ed7<basic_string<i8>>) {
        __destroy_at_tuple_string(__p);
    }
}

impl allocator_traits<allocator<tuple_8356>> {
    #[inline]
    pub unsafe fn construct_1705(p1: allocator<tuple_8356>, __p: *mut tuple_8356, __args: *const tuple_8356) {
        __construct_at_bbc0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2bb8(p1: allocator<tuple_8356>, __p: *mut tuple_8356, __args: *mut tuple_8356) {
        __construct_at_95ed(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_2fc3(p1: allocator<tuple_8356>, __p: *mut tuple_8356) { __destroy_at_62c3(__p); }
}

impl allocator_traits<allocator_tuple_tuple_CopyableAny> {
    #[inline]
    pub unsafe fn construct_2368(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __args: *const __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        __construct_at_b799(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_717e(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __args: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        __construct_at_b0ed(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_tuple_CopyableAny_0(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        __destroy_at_tuple_tuple_CopyableAny(__p);
    }
}

impl allocator_traits_f702 {
    #[inline]
    pub unsafe fn construct_e241(
        p1: allocator<__Cr_tuple_39ed7<tuple_fff1>>,
        __p: *mut __Cr_tuple_39ed7<tuple_fff1>,
        __args: *const __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __construct_at_0cee(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d6af(
        p1: allocator<__Cr_tuple_39ed7<tuple_fff1>>,
        __p: *mut __Cr_tuple_39ed7<tuple_fff1>,
        __args: *mut __Cr_tuple_39ed7<tuple_fff1>,
    ) {
        __construct_at_7898(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_c83a(p1: allocator<__Cr_tuple_39ed7<tuple_fff1>>, __p: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        __destroy_at_2386(__p);
    }
}

impl allocator_traits<allocator<tuple_vector_i32_i32>> {
    #[inline]
    pub unsafe fn construct_7829(
        p1: allocator<tuple_vector_i32_i32>,
        __p: *mut tuple_vector_i32_i32,
        __args: *const tuple_vector_i32_i32,
    ) {
        __construct_at_4c10(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2ce7(
        p1: allocator<tuple_vector_i32_i32>,
        __p: *mut tuple_vector_i32_i32,
        __args: *mut tuple_vector_i32_i32,
    ) {
        __construct_at_be10(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_tuple_vector_i32_i32_0(p1: allocator<tuple_vector_i32_i32>, __p: *mut tuple_vector_i32_i32) {
        __destroy_at_tuple_vector_i32_i32(__p);
    }
}

impl allocator_traits<allocator<tuple_d5eb>> {
    #[inline]
    pub unsafe fn construct_00a3(
        p1: allocator<tuple_d5eb>,
        __p: *mut tuple_d5eb,
        __args: MachineRepresentation,
        __args_4: tuple_016c,
    ) {
        __construct_at_b673(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_ce01>> {
    #[inline]
    pub unsafe fn construct_a1dd(
        p1: allocator<tuple_ce01>,
        __p: *mut tuple_ce01,
        __args: MachineRepresentation,
        __args_4: MachineType,
    ) {
        __construct_at_dd81(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_016c>> {
    #[inline]
    pub unsafe fn construct_de21(
        p1: allocator<tuple_016c>,
        __p: *mut tuple_016c,
        __args: MachineRepresentation,
        __args_4: WriteBarrierKind,
    ) {
        __construct_at_c144(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_ParameterType_i32>> {
    #[inline]
    pub unsafe fn construct_1d0d(
        p1: allocator<tuple_ParameterType_i32>,
        __p: *mut tuple_ParameterType_i32,
        __args: ParameterType,
        __args_4: i32,
    ) {
        __construct_at_53cb(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<tuple_ValueType_bool_SharedFlag>> {
    #[inline]
    pub unsafe fn construct_f2a4(
        p1: allocator<tuple_ValueType_bool_SharedFlag>,
        __p: *mut tuple_ValueType_bool_SharedFlag,
        __args: ValueType,
        __args_4: bool,
        __args_5: StrongAlias<SharedFlagTag, bool>,
    ) {
        __construct_at_8d1e(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<tuple_ValueType_SharedFlag>> {
    #[inline]
    pub unsafe fn construct_3d3d(
        p1: allocator<tuple_ValueType_SharedFlag>,
        __p: *mut tuple_ValueType_SharedFlag,
        __args: ValueType,
        __args_4: StrongAlias<SharedFlagTag, bool>,
    ) {
        __construct_at_c6d6(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<unique_ptr_CustomSpaceBase>> {
    #[inline]
    pub unsafe fn construct_6c03(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
    ) {
        __construct_at_cf38(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f65c(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
    ) {
        __construct_at_9476(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9483(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
    ) {
        __construct_at_42b0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5a54(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
    ) {
        __construct_at_ec01(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b5c0(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpace1,
    ) {
        __construct_at_1dda(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ba0a(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpace2,
    ) {
        __construct_at_842b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3c88(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpaceForTest,
    ) {
        __construct_at_b9c3(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_bd59(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_DefaultCompactableCustomSpace,
    ) {
        __construct_at_a3d2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_82bb(
        p1: allocator<unique_ptr_CustomSpaceBase>,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_NotCompactableCustomSpace,
    ) {
        __construct_at_9f43(__p, __args);
    }
}

impl allocator_traits<allocator<variant_CopyableAny_dc04>> {
    #[inline]
    pub unsafe fn construct_fb1c(
        p1: allocator<variant_CopyableAny_dc04>,
        __p: *mut variant_CopyableAny_dc04,
        __args: *const variant_CopyableAny_dc04,
    ) {
        __construct_at_e5d5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_cfb8(
        p1: allocator<variant_CopyableAny_dc04>,
        __p: *mut variant_CopyableAny_dc04,
        __args: *mut variant_CopyableAny_dc04,
    ) {
        __construct_at_f7cb(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_4710(p1: allocator<variant_CopyableAny_dc04>, __p: *mut variant_CopyableAny_dc04) {
        __destroy_at_a45d(__p);
    }
}

impl allocator_traits<allocator<variant_CopyableAny_f486>> {
    #[inline]
    pub unsafe fn construct_abcb(
        p1: allocator<variant_CopyableAny_f486>,
        __p: *mut variant_CopyableAny_f486,
        __args: *const variant_CopyableAny_f486,
    ) {
        __construct_at_79e9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1d6a(
        p1: allocator<variant_CopyableAny_f486>,
        __p: *mut variant_CopyableAny_f486,
        __args: *mut variant_CopyableAny_f486,
    ) {
        __construct_at_1f2c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_464b(p1: allocator<variant_CopyableAny_f486>, __p: *mut variant_CopyableAny_f486) {
        __destroy_at_1d73(__p);
    }
}

impl allocator_traits<allocator<variant_d3fa>> {
    #[inline]
    pub unsafe fn construct_7c17(p1: allocator<variant_d3fa>, __p: *mut variant_d3fa, __args: *const variant_d3fa) {
        __construct_at_397b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d5f8(p1: allocator<variant_d3fa>, __p: *mut variant_d3fa, __args: *mut variant_d3fa) {
        __construct_at_30f4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_7d62(p1: allocator<variant_d3fa>, __p: *mut variant_d3fa) { __destroy_at_a1ab(__p); }
}

impl allocator_traits<allocator<variant_e1d0>> {
    #[inline]
    pub unsafe fn construct_a138(p1: allocator<variant_e1d0>, __p: *mut variant_e1d0, __args: *const variant_e1d0) {
        __construct_at_6982(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a3a2(p1: allocator<variant_e1d0>, __p: *mut variant_e1d0, __args: *mut variant_e1d0) {
        __construct_at_e43f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_c2e8(p1: allocator<variant_e1d0>, __p: *mut variant_e1d0) { __destroy_at_e333(__p); }
}

impl allocator_traits<allocator<variant_00fe>> {
    #[inline]
    pub unsafe fn construct_f252(p1: allocator<variant_00fe>, __p: *mut variant_00fe, __args: *const variant_00fe) {
        __construct_at_16d5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9bc9(p1: allocator<variant_00fe>, __p: *mut variant_00fe, __args: *mut variant_00fe) {
        __construct_at_e4d1(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_e9cd(p1: allocator<variant_00fe>, __p: *mut variant_00fe) { __destroy_at_e3c5(__p); }
}

impl allocator_traits<allocator<vector_bool>> {
    #[inline]
    pub unsafe fn construct_vector_bool_vector_bool_ref_0(
        p1: allocator<vector_bool>,
        __p: *mut vector_bool,
        __args: *const vector_bool,
    ) {
        __construct_at_vector_bool_e42c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_vector_bool_0(p1: allocator<vector_bool>, __p: *mut vector_bool) {
        __destroy_at_vector_bool(__p);
    }
}

impl allocator_traits<allocator<vector_string>> {
    #[inline]
    pub unsafe fn construct_vector_string_8655(
        p1: allocator<vector_string>,
        __p: *mut vector_string,
        __args: *const vector_string,
    ) {
        __construct_at_vector_string_1d82(__p, __args);
    }
}

impl allocator_traits<allocator<vector_u16>> {
    #[inline]
    pub unsafe fn construct_vector_u16_7d49(
        p1: allocator<vector_u16>,
        __p: *mut vector_u16,
        __args: __wrap_iter<*const u16>,
        __args_4: __wrap_iter<*const u16>,
    ) {
        __construct_at_vector_u16_6391(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<Matcher_i32_ref>> {
    #[inline]
    pub unsafe fn construct_Matcher_i32_ref_953f(
        p1: allocator<Matcher_i32_ref>,
        __p: *mut Matcher_i32_ref,
        __args: *mut Matcher_i32_ref,
    ) {
        __construct_at_Matcher_i32_ref_3620(__p, __args);
    }
}

impl allocator_traits<allocator<Matcher_f37d>> {
    #[inline]
    pub unsafe fn construct_360c(p1: allocator<Matcher_f37d>, __p: *mut Matcher_f37d, __args: *mut Matcher_f37d) {
        __construct_at_6d58(__p, __args);
    }
}

impl allocator_traits<allocator<Matcher_string_ref>> {
    #[inline]
    pub unsafe fn construct_6d2c(
        p1: allocator<Matcher_string_ref>,
        __p: *mut Matcher_string_ref,
        __args: *mut Matcher_string_ref,
    ) {
        __construct_at_81c9(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Matcher_string_ref_0(p1: allocator<Matcher_string_ref>, __p: *mut Matcher_string_ref) {
        __destroy_at_Matcher_string_ref(__p);
    }
}

impl allocator_traits<allocator_Matcher_u8_ref> {
    #[inline]
    pub unsafe fn construct_Matcher_u8_ref_Matcher_u8_ref_0(
        p1: allocator_Matcher_u8_ref,
        __p: *mut Matcher<*const u8, u8>,
        __args: *mut Matcher<*const u8, u8>,
    ) {
        __construct_at_Matcher_u8_ref_3995(__p, __args);
    }
}

impl allocator_traits<allocator_Matcher_u32_ref> {
    #[inline]
    pub unsafe fn construct_Matcher_u32_ref_f60e(
        p1: allocator_Matcher_u32_ref,
        __p: *mut Matcher<*const u32, u32>,
        __args: *mut Matcher<*const u32, u32>,
    ) {
        __construct_at_Matcher_u32_ref_9553(__p, __args);
    }
}

impl allocator_traits<allocator_Matcher_u16_ref> {
    #[inline]
    pub unsafe fn construct_Matcher_u16_ref_afae(
        p1: allocator_Matcher_u16_ref,
        __p: *mut Matcher<*const u16, u16>,
        __args: *mut Matcher<*const u16, u16>,
    ) {
        __construct_at_Matcher_u16_ref_a8f5(__p, __args);
    }
}

impl allocator_traits<allocator<Matcher_TryAbortResult_ref>> {
    #[inline]
    pub unsafe fn construct_12a5(
        p1: allocator<Matcher_TryAbortResult_ref>,
        __p: *mut Matcher_TryAbortResult_ref,
        __args: *mut Matcher_TryAbortResult_ref,
    ) {
        __construct_at_936e(__p, __args);
    }
}

impl allocator_traits<allocator_Matcher_BasicBlock_ptr_ref> {
    #[inline]
    pub unsafe fn construct_0774(
        p1: allocator_Matcher_BasicBlock_ptr_ref,
        __p: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
        __args: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
    ) {
        __construct_at_827e(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn construct_Matcher_Node_ptr_cd36(
        p1: allocator<Matcher<*mut Node>>,
        __p: *mut Matcher<*mut Node>,
        __args: *const Matcher<*mut Node>,
    ) {
        __construct_at_Matcher_Node_ptr_94a8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Matcher_Node_ptr_2f10(
        p1: allocator<Matcher<*mut Node>>,
        __p: *mut Matcher<*mut Node>,
        __args: *mut Matcher<*mut Node>,
    ) {
        __construct_at_Matcher_Node_ptr_3d90(__p, __args);
    }
}

impl allocator_traits<allocator_Matcher_Node_ptr_ref> {
    #[inline]
    pub unsafe fn construct_bf79(
        p1: allocator_Matcher_Node_ptr_ref,
        __p: *mut Matcher<*const *mut Node, *mut Node>,
        __args: *mut Matcher<*const *mut Node, *mut Node>,
    ) {
        __construct_at_53f4(__p, __args);
    }
}

impl allocator_traits<__Cr_allocator_OnceAction_fn_12dd2> {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_830e1(
        p1: __Cr_allocator_OnceAction_fn_12dd2,
        __p: *mut OnceAction<__Cr_function_8eaa9<*mut crate::include::v8_isolate::Isolate>>,
        __args: *mut OnceAction<__Cr_function_8eaa9<*mut crate::include::v8_isolate::Isolate>>,
    ) {
        __construct_at_OnceAction_fn_0b9f(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_f2c15(
        p1: __Cr_allocator_OnceAction_fn_12dd2,
        __p: *mut OnceAction<__Cr_function_8eaa9<*mut crate::include::v8_isolate::Isolate>>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a21f4(__p);
    }
}

impl allocator_traits<__Cr_allocator_OnceAction_fn_01d1c> {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_94010(
        p1: __Cr_allocator_OnceAction_fn_01d1c,
        __p: *mut OnceAction<__Cr_function_7c2b3<usize>>,
        __args: *mut OnceAction<__Cr_function_7c2b3<usize>>,
    ) {
        __construct_at_OnceAction_fn_9110(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5f9ef(
        p1: __Cr_allocator_OnceAction_fn_01d1c,
        __p: *mut OnceAction<__Cr_function_7c2b3<usize>>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_d3c44(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_551fb {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_21d6a(
        p1: allocator<OnceAction<__Cr_function_fn_ccfbc>>,
        __p: *mut OnceAction<__Cr_function_fn_ccfbc>,
        __args: *mut OnceAction<__Cr_function_fn_ccfbc>,
    ) {
        __construct_at_OnceAction_fn_dd4f(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5d67b(
        p1: allocator<OnceAction<__Cr_function_fn_ccfbc>>,
        __p: *mut OnceAction<__Cr_function_fn_ccfbc>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_a49ad(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_51bbe(
        p1: allocator<OnceAction<__Cr_function_fn_1027a>>,
        __p: *mut OnceAction<__Cr_function_fn_1027a>,
        __args: *mut OnceAction<__Cr_function_fn_1027a>,
    ) {
        __construct_at_OnceAction_fn_cc48(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_46bbd(
        p1: allocator<OnceAction<__Cr_function_fn_1027a>>,
        __p: *mut OnceAction<__Cr_function_fn_1027a>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_abc7a(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_2695a {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_d782f(
        p1: allocator<OnceAction<__Cr_function_fn_96194>>,
        __p: *mut OnceAction<__Cr_function_fn_96194>,
        __args: *mut OnceAction<__Cr_function_fn_96194>,
    ) {
        __construct_at_OnceAction_fn_bdac(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_5b37a(
        p1: allocator<OnceAction<__Cr_function_fn_96194>>,
        __p: *mut OnceAction<__Cr_function_fn_96194>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_e9a69(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_51569 {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_dfb9a(
        p1: allocator<OnceAction<__Cr_function_fn_3eedd>>,
        __p: *mut OnceAction<__Cr_function_fn_3eedd>,
        __args: *mut OnceAction<__Cr_function_fn_3eedd>,
    ) {
        __construct_at_OnceAction_fn_2554(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_f52d3(
        p1: allocator<OnceAction<__Cr_function_fn_3eedd>>,
        __p: *mut OnceAction<__Cr_function_fn_3eedd>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_8a93e(__p);
    }
}

impl allocator_traits<allocator<OnceAction_fn>> {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_d383c(
        p1: allocator<OnceAction_fn>,
        __p: *mut OnceAction_fn,
        __args: *mut OnceAction_fn,
    ) {
        __construct_at_OnceAction_fn_5f6d(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_0b695(
        p1: allocator<OnceAction_fn>,
        __p: *mut OnceAction_fn,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_046b4(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_054af {
    #[inline]
    pub unsafe fn __Cr_construct_OnceAction_fn_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_O_2fe6f(
        p1: allocator<OnceAction<__Cr_function_fn_d0930>>,
        __p: *mut OnceAction<__Cr_function_fn_d0930>,
        __args: *mut OnceAction<__Cr_function_fn_d0930>,
    ) {
        __construct_at_OnceAction_fn_efe6(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_OnceAction_fn_0_allocator_OnceAction_fn_ref_OnceAction_fn_ptr_3_4a104(
        p1: allocator<OnceAction<__Cr_function_fn_d0930>>,
        __p: *mut OnceAction<__Cr_function_fn_d0930>,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_58_7fd67(__p);
    }
}

impl allocator_traits<allocator_OnceImpl_usize> {
    #[inline]
    pub unsafe fn construct_OnceImpl_usize_OnceImpl_usize_0(
        p1: allocator_OnceImpl_usize,
        __p: *mut ReturnAction_OnceImpl<i32, usize>,
        __args: ReturnAction_OnceImpl<i32, usize>,
    ) {
        __construct_at_OnceImpl_usize_a179(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_OnceImpl_usize_0(p1: allocator_OnceImpl_usize, __p: *mut ReturnAction_OnceImpl<i32, usize>) {
        __destroy_at_OnceImpl_usize(__p);
    }
}

impl allocator_traits<allocator<SourceModuleSpec>> {
    #[inline]
    pub unsafe fn construct_SourceModuleSpec_18b3(
        p1: allocator<SourceModuleSpec>,
        __p: *mut SourceModuleSpec,
        __args: *mut SourceModuleSpec,
    ) {
        __construct_at_SourceModuleSpec_954c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SourceModuleSpec_0(p1: allocator<SourceModuleSpec>, __p: *mut SourceModuleSpec) {
        __destroy_at_SourceModuleSpec(__p);
    }
}

impl allocator_traits_allocator_Global_Function {
    #[inline]
    pub unsafe fn construct_Global_Function_0(p1: allocator<Global<Function>>, __p: *mut Global<Function>) {
        __construct_at_Global_Function_d6ba(__p);
    }
}

impl allocator_traits_allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn construct_TracedReference_Object_0(
        p1: allocator<TracedReference<Object>>,
        __p: *mut TracedReference<Object>,
    ) {
        __construct_at_a6af(__p);
    }

    #[inline]
    pub unsafe fn construct_56d1(
        p1: allocator<TracedReference<Object>>,
        __p: *mut TracedReference<Object>,
        __args: *mut crate::include::v8_isolate::Isolate,
        __args_4: Local<Object>,
    ) {
        __construct_at_ee47(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_71d0(
        p1: allocator<TracedReference<Object>>,
        __p: *mut TracedReference<Object>,
        __args: *mut TracedReference<Object>,
    ) {
        __construct_at_b03a(__p, __args);
    }
}

impl allocator_traits<allocator<MockPlatform_MockForegroundTaskRunner>> {
    #[inline]
    pub unsafe fn construct_339a(
        p1: allocator<MockPlatform_MockForegroundTaskRunner>,
        __p: *mut MockPlatform_MockForegroundTaskRunner,
        __args: *mut MockPlatform,
    ) {
        __construct_at_27ba(__p, __args);
    }
}

impl allocator_traits<allocator<MockTaskRunner>> {
    #[inline]
    pub unsafe fn __Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_89421(
        p1: allocator<MockTaskRunner>,
        __p: *mut MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_aabd(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_fcd09(
        p1: allocator<MockTaskRunner>,
        __p: *mut MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_b720b(__p);
    }
}

impl allocator_traits<allocator<SnapshotSourceScopeData>> {
    #[inline]
    pub unsafe fn construct_786d(
        p1: allocator<SnapshotSourceScopeData>,
        __p: *mut SnapshotSourceScopeData,
        __args: *mut SnapshotSourceScopeData,
    ) {
        __construct_at_3104(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SnapshotSourceScopeData_0(
        p1: allocator<SnapshotSourceScopeData>,
        __p: *mut SnapshotSourceScopeData,
    ) {
        __destroy_at_SnapshotSourceScopeData(__p);
    }
}

impl allocator_traits<allocator<VariableDefinition>> {
    #[inline]
    pub unsafe fn construct_4598(
        p1: allocator<VariableDefinition>,
        __p: *mut VariableDefinition,
        __args: *mut VariableDefinition,
    ) {
        __construct_at_1196(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_VariableDefinition_0(p1: allocator<VariableDefinition>, __p: *mut VariableDefinition) {
        __destroy_at_VariableDefinition(__p);
    }
}

impl allocator_traits<allocator<DeleteCounter>> {
    #[inline]
    pub unsafe fn construct_DeleteCounter_i32_ptr_0(
        p1: allocator<DeleteCounter>,
        __p: *mut DeleteCounter,
        __args: *mut i32,
    ) {
        __construct_at_DeleteCounter_9824(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DeleteCounter_0(p1: allocator<DeleteCounter>, __p: *mut DeleteCounter) {
        __destroy_at_DeleteCounter(__p);
    }
}

impl allocator_traits<allocator<PositionTableEntry>> {
    #[inline]
    pub unsafe fn construct_PositionTableEntry_0(p1: allocator<PositionTableEntry>, __p: *mut PositionTableEntry) {
        __construct_at_3d4b(__p);
    }
}

impl allocator_traits<allocator<WithSharedManagedTag>> {
    #[inline]
    pub unsafe fn construct_WithSharedManagedTag_i32_0(
        p1: allocator<WithSharedManagedTag>,
        __p: *mut WithSharedManagedTag,
        __args: i32,
    ) {
        __construct_at_d045(__p, __args);
    }
}

impl allocator_traits<allocator<ConstantOperand>> {
    #[inline]
    pub unsafe fn construct_ConstantOperand_i32_ref_0(
        p1: allocator<ConstantOperand>,
        __p: *mut ConstantOperand,
        __args: i32,
    ) {
        __construct_at_ConstantOperand_a382(__p, __args);
    }
}

impl allocator_traits_allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn construct_PersistentMap_i32_i32_Zone_ptr_0(
        p1: allocator<compiler_PersistentMap_7814f<i32>>,
        __p: *mut compiler_PersistentMap_7814f<i32>,
        __args: *mut Zone,
    ) {
        __construct_at_5bbc(__p, __args);
    }
}

impl allocator_traits<allocator<GoldenCase>> {
    #[inline]
    pub unsafe fn construct_GoldenCase_0fba(
        p1: allocator<GoldenCase>,
        __p: *mut GoldenCase,
        __args: *mut basic_string<i8>,
        __args_4: *mut basic_string<i8>,
        __args_5: *mut i32,
    ) {
        __construct_at_GoldenCase_473d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_GoldenCase_GoldenCase_0(
        p1: allocator<GoldenCase>,
        __p: *mut GoldenCase,
        __args: *mut GoldenCase,
    ) {
        __construct_at_GoldenCase_9923(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_GoldenCase_0(p1: allocator<GoldenCase>, __p: *mut GoldenCase) {
        __destroy_at_GoldenCase(__p);
    }
}

impl allocator_traits<allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>> {
    #[inline]
    pub unsafe fn __Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_20894(
        p1: allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
        __p: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_6b5d(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_3f971(
        p1: allocator<crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner>,
        __p: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_9f008(__p);
    }
}

impl allocator_traits<allocator<BreakHandler_BreakPoint>> {
    #[inline]
    pub unsafe fn construct_BreakPoint_BreakPoint_ref_0(
        p1: allocator<BreakHandler_BreakPoint>,
        __p: *mut BreakHandler_BreakPoint,
        __args: *const BreakHandler_BreakPoint,
    ) {
        __construct_at_BreakPoint_5e73(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BreakPoint_0(p1: allocator<BreakHandler_BreakPoint>, __p: *mut BreakHandler_BreakPoint) {
        __destroy_at_BreakPoint(__p);
    }
}

impl allocator_traits<allocator<CollectValuesBreakHandler_BreakpointValues>> {
    #[inline]
    pub unsafe fn construct_BreakpointValues_dde4(
        p1: allocator<CollectValuesBreakHandler_BreakpointValues>,
        __p: *mut CollectValuesBreakHandler_BreakpointValues,
        __args: *const CollectValuesBreakHandler_BreakpointValues,
    ) {
        __construct_at_BreakpointValues_1a2a(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BreakpointValues_0(
        p1: allocator<CollectValuesBreakHandler_BreakpointValues>,
        __p: *mut CollectValuesBreakHandler_BreakpointValues,
    ) {
        __destroy_at_BreakpointValues(__p);
    }
}

impl allocator_traits<allocator<CompileResolver>> {
    #[inline]
    pub unsafe fn construct_CompileResolver_4337(
        p1: allocator<CompileResolver>,
        __p: *mut CompileResolver,
        __args: *mut CompilationStatus,
        __args_4: *mut basic_string<i8>,
        __args_5: *mut Isolate,
        __args_6: *mut CppGCManaged_Ptr<NativeModule>,
    ) {
        __construct_at_CompileResolver_9b74(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_CompileResolver_0(p1: allocator<CompileResolver>, __p: *mut CompileResolver) {
        __destroy_at_CompileResolver(__p);
    }
}

impl allocator_traits<allocator<DebugSideTableEntry>> {
    #[inline]
    pub unsafe fn construct_e883(
        p1: allocator<DebugSideTableEntry>,
        __p: *mut DebugSideTableEntry,
        __args: *const DebugSideTableEntry,
    ) {
        __construct_at_fb7b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0052(
        p1: allocator<DebugSideTableEntry>,
        __p: *mut DebugSideTableEntry,
        __args: i32,
        __args_4: *mut __Cr_vector_Value_ee7f6,
    ) {
        __construct_at_8ba8(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_297d(
        p1: allocator<DebugSideTableEntry>,
        __p: *mut DebugSideTableEntry,
        __args: *mut DebugSideTableEntry,
    ) {
        __construct_at_0b84(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_DebugSideTableEntry_0(p1: allocator<DebugSideTableEntry>, __p: *mut DebugSideTableEntry) {
        __destroy_at_DebugSideTableEntry(__p);
    }
}

impl allocator_traits<allocator<MockPlatform_MockTaskRunner>> {
    #[inline]
    pub unsafe fn __Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_85c26(
        p1: allocator<MockPlatform_MockTaskRunner>,
        __p: *mut MockPlatform_MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_ade5(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_38b04(
        p1: allocator<MockPlatform_MockTaskRunner>,
        __p: *mut MockPlatform_MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_3c3d3(__p);
    }
}

impl allocator_traits<allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>> {
    #[inline]
    pub unsafe fn __Cr_construct_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_82602(
        p1: allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>,
        __p: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_134a(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MockTaskRunner_0_allocator_MockTaskRunner_ref_MockTaskRunner_ptr_f25ac(
        p1: allocator<crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner>,
        __p: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_58_ebf23(__p);
    }
}

impl allocator_traits<allocator<TestResolver>> {
    #[inline]
    pub unsafe fn construct_TestResolver_atomic_i32_ptr_0(
        p1: allocator<TestResolver>,
        __p: *mut TestResolver,
        __args: *mut atomic_i32,
    ) {
        __construct_at_TestResolver_8c6c(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_7d640(
        p1: allocator<TestResolver>,
        __p: *mut TestResolver,
    ) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_58_32757(__p);
    }
}

impl allocator_traits<allocator<crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver>> {
    #[inline]
    pub unsafe fn construct_TestResolver_aa03(
        p1: allocator<crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver>,
        __p: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
        __args: *mut Isolate,
        __args_4: *mut CompilationState,
        __args_5: *mut basic_string<i8>,
        __args_6: *mut Handle<WasmModuleObject>,
    ) {
        __construct_at_TestResolver_e700(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_3f68a(
        p1: allocator<crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver>,
        __p: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
    ) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_58_938c4(__p);
    }
}

impl allocator_traits<allocator<EmptyResolver>> {
    #[inline]
    pub unsafe fn construct_EmptyResolver_0(p1: allocator<EmptyResolver>, __p: *mut EmptyResolver) {
        __construct_at_EmptyResolver_EmptyResolver_ptr(__p);
    }

    #[inline]
    pub unsafe fn destroy_EmptyResolver_0(p1: allocator<EmptyResolver>, __p: *mut EmptyResolver) {
        __destroy_at_EmptyResolver(__p);
    }
}

impl allocator_traits<allocator<MetricsRecorder>> {
    #[inline]
    pub unsafe fn construct_MetricsRecorder_0(p1: allocator<MetricsRecorder>, __p: *mut MetricsRecorder) {
        __construct_at_MetricsRecorder_129b(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_MetricsRecorder_0_allocator_MetricsRecorder_ref_MetricsRecorder_p_6d1d1(
        p1: allocator<MetricsRecorder>,
        __p: *mut MetricsRecorder,
    ) {
        __destroy_at_MetricsRecorder(__p);
    }
}

impl allocator_traits<allocator<WasmCompileHelper_TestResolver>> {
    #[inline]
    pub unsafe fn construct_TestResolver_0(
        p1: allocator<WasmCompileHelper_TestResolver>,
        __p: *mut WasmCompileHelper_TestResolver,
    ) {
        __construct_at_TestResolver_TestResolver_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_26472(
        p1: allocator<WasmCompileHelper_TestResolver>,
        __p: *mut WasmCompileHelper_TestResolver,
    ) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_58_c89f9(__p);
    }
}

impl allocator_traits<allocator<WasmElemSegment>> {
    #[inline]
    pub unsafe fn construct_WasmElemSegment_aee8(
        p1: allocator<WasmElemSegment>,
        __p: *mut WasmElemSegment,
        __args: WasmElemSegment_Status,
        __args_4: StrongAlias<SharedFlagTag, bool>,
        __args_5: IndependentHeapType,
        __args_6: WasmElemSegment_ElementType,
        __args_7: i32,
        __args_8: i32,
    ) {
        __construct_at_WasmElemSegment_4d19(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn construct_WasmElemSegment_fd54(
        p1: allocator<WasmElemSegment>,
        __p: *mut WasmElemSegment,
        __args: WasmElemSegment_Status,
        __args_4: StrongAlias<SharedFlagTag, bool>,
        __args_5: ValueType,
        __args_6: WasmElemSegment_ElementType,
        __args_7: i32,
        __args_8: i32,
    ) {
        __construct_at_WasmElemSegment_5193(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }
}

impl allocator_traits<allocator<WasmTag>> {
    #[inline]
    pub unsafe fn construct_WasmTag_1a30(
        p1: allocator<WasmTag>,
        __p: *mut WasmTag,
        __args: *mut Signature<ValueType>,
        __args_4: ModuleTypeIndex,
    ) {
        __construct_at_WasmTag_8de6(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>> {
    #[inline]
    pub unsafe fn construct_Module_Module_0(
        p1: allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
        __p: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
        __args: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    ) {
        __construct_at_Module_Module_Module_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Module_0(
        p1: allocator<crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module>,
        __p: *mut crate::test_::unittests::wasm::type_canonicalization_fuzztest::Module,
    ) {
        __destroy_at_Module(__p);
    }
}

impl allocator_traits<allocator<RecursionGroup>> {
    #[inline]
    pub unsafe fn construct_RecursionGroup_7f18(
        p1: allocator<RecursionGroup>,
        __p: *mut RecursionGroup,
        __args: *const RecursionGroup,
    ) {
        __construct_at_RecursionGroup_991e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_RecursionGroup_RecursionGroup_0(
        p1: allocator<RecursionGroup>,
        __p: *mut RecursionGroup,
        __args: *mut RecursionGroup,
    ) {
        __construct_at_RecursionGroup_067b(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_RecursionGroup_0(p1: allocator<RecursionGroup>, __p: *mut RecursionGroup) {
        __destroy_at_RecursionGroup(__p);
    }
}

impl allocator_traits<allocator<SubType>> {
    #[inline]
    pub unsafe fn construct_SubType_SubType_ref_0(p1: allocator<SubType>, __p: *mut SubType, __args: *const SubType) {
        __construct_at_SubType_SubType_ref_SubType_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SubType_SubType_0(p1: allocator<SubType>, __p: *mut SubType, __args: *mut SubType) {
        __construct_at_SubType_SubType_SubType_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_SubType_0(p1: allocator<SubType>, __p: *mut SubType) { __destroy_at_SubType(__p); }
}

impl allocator_traits<allocator<UnrecognizedFlag>> {
    #[inline]
    pub unsafe fn destroy_UnrecognizedFlag_0(p1: allocator<UnrecognizedFlag>, __p: *mut UnrecognizedFlag) {
        __destroy_at_UnrecognizedFlag(__p);
    }
}

impl allocator_traits<allocator_c820> {
    #[inline]
    pub unsafe fn destroy_3372(p1: allocator_c820, __p: *mut pair_const_string_9b1d) { __destroy_at_6b47(__p); }
}

impl allocator_traits<allocator_176d> {
    #[inline]
    pub unsafe fn destroy_f2ab(p1: allocator_176d, __p: *mut pair_const_string_5cdf) { __destroy_at_6a78(__p); }
}

impl allocator_traits<allocator<map_string_Value>> {
    #[inline]
    pub unsafe fn destroy_map_string_Value_0(p1: allocator<map_string_Value>, __p: *mut map_string_Value) {
        __destroy_at_map_string_Value(__p);
    }
}

impl allocator_traits<allocator<pair_span_const_u8_9d38>> {
    #[inline]
    pub unsafe fn destroy_d9d3(p1: allocator<pair_span_const_u8_9d38>, __p: *mut pair_span_const_u8_9d38) {
        __destroy_at_db2b(__p);
    }
}

impl allocator_traits<allocator<set_i32>> {
    #[inline]
    pub unsafe fn destroy_set_i32_0(p1: allocator<set_i32>, __p: *mut set_i32) { __destroy_at_set_i32(__p); }
}

impl allocator_traits<allocator<tuple_set_i32_set_i32>> {
    #[inline]
    pub unsafe fn destroy_tuple_set_i32_set_i32_0(
        p1: allocator<tuple_set_i32_set_i32>,
        __p: *mut tuple_set_i32_set_i32,
    ) {
        __destroy_at_tuple_set_i32_set_i32(__p);
    }
}

impl allocator_traits<allocator<tuple_string_Flags_vector_u8>> {
    #[inline]
    pub unsafe fn destroy_tuple_string_Flags_vector_u8_0(
        p1: allocator<tuple_string_Flags_vector_u8>,
        __p: *mut tuple_string_Flags_vector_u8,
    ) {
        __destroy_at_tuple_string_Flags_vector_u8(__p);
    }
}

impl allocator_traits<allocator<tuple_string_Flags_vector_u16>> {
    #[inline]
    pub unsafe fn destroy_tuple_string_Flags_vector_u16_0(
        p1: allocator<tuple_string_Flags_vector_u16>,
        __p: *mut tuple_string_Flags_vector_u16,
    ) {
        __destroy_at_tuple_string_Flags_vector_u16(__p);
    }
}

impl allocator_traits_allocator_tuple_vector_Module {
    #[inline]
    pub unsafe fn destroy_tuple_vector_Module_0(
        p1: allocator<__Cr_tuple_39ed7<vector_Module>>,
        __p: *mut __Cr_tuple_39ed7<vector_Module>,
    ) {
        __destroy_at_tuple_vector_Module(__p);
    }
}

impl allocator_traits_allocator_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy_tuple_ModuleGraphSpec_0(
        p1: allocator<__Cr_tuple_39ed7<ModuleGraphSpec>>,
        __p: *mut __Cr_tuple_39ed7<ModuleGraphSpec>,
    ) {
        __destroy_at_tuple_ModuleGraphSpec(__p);
    }
}

impl allocator_traits<allocator<tuple_WasmOpcode_ca5a>> {
    #[inline]
    pub unsafe fn destroy_e3e5(p1: allocator<tuple_WasmOpcode_ca5a>, __p: *mut tuple_WasmOpcode_ca5a) {
        __destroy_at_5442(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_MutexTestThread>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MutexTestThread_0(
        p1: allocator<unique_ptr_MutexTestThread>,
        __p: *mut unique_ptr_MutexTestThread,
    ) {
        __destroy_at_unique_ptr_MutexTestThread(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_DeserializeThread>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_DeserializeThread_0(
        p1: allocator<unique_ptr_DeserializeThread>,
        __p: *mut unique_ptr_DeserializeThread,
    ) {
        __destroy_at_unique_ptr_DeserializeThread(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_MergeThread>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MergeThread_0(
        p1: allocator<unique_ptr_MergeThread>,
        __p: *mut unique_ptr_MergeThread,
    ) {
        __destroy_at_unique_ptr_MergeThread(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_CachedData>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CachedData_0(
        p1: allocator<unique_ptr_CachedData>,
        __p: *mut unique_ptr_CachedData,
    ) {
        __destroy_at_unique_ptr_CachedData(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ConsumeCodeCacheTask>> {
    #[inline]
    pub unsafe fn destroy_0a4e(
        p1: allocator<unique_ptr_ConsumeCodeCacheTask>,
        __p: *mut unique_ptr_ConsumeCodeCacheTask,
    ) {
        __destroy_at_unique_ptr_ConsumeCodeCacheTask(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_ConcurrentAllocationThread>> {
    #[inline]
    pub unsafe fn destroy_cacc(
        p1: allocator<unique_ptr_ConcurrentAllocationThread>,
        __p: *mut unique_ptr_ConcurrentAllocationThread,
    ) {
        __destroy_at_7dcd(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_IdentityMapOnClientThread>> {
    #[inline]
    pub unsafe fn destroy_f2c2(
        p1: allocator<unique_ptr_IdentityMapOnClientThread>,
        __p: *mut unique_ptr_IdentityMapOnClientThread,
    ) {
        __destroy_at_f36d(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_InfiniteLooperThread>> {
    #[inline]
    pub unsafe fn destroy_6f99(
        p1: allocator<unique_ptr_InfiniteLooperThread>,
        __p: *mut unique_ptr_InfiniteLooperThread,
    ) {
        __destroy_at_unique_ptr_InfiniteLooperThread(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_9903>> {
    #[inline]
    pub unsafe fn destroy_760a(p1: allocator<unique_ptr_9903>, __p: *mut unique_ptr_9903) { __destroy_at_3f29(__p); }
}

impl allocator_traits<allocator<unique_ptr_SharedFixedArrayAllocationThread>> {
    #[inline]
    pub unsafe fn destroy_5a9e(
        p1: allocator<unique_ptr_SharedFixedArrayAllocationThread>,
        __p: *mut unique_ptr_SharedFixedArrayAllocationThread,
    ) {
        __destroy_at_4e28(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_c5fa>> {
    #[inline]
    pub unsafe fn destroy_a25b(p1: allocator<unique_ptr_c5fa>, __p: *mut unique_ptr_c5fa) { __destroy_at_a363(__p); }
}

impl allocator_traits<allocator<unique_ptr_SharedMapSpaceAllocationThread>> {
    #[inline]
    pub unsafe fn destroy_1e00(
        p1: allocator<unique_ptr_SharedMapSpaceAllocationThread>,
        __p: *mut unique_ptr_SharedMapSpaceAllocationThread,
    ) {
        __destroy_at_d7b7(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_SharedOldSpaceAllocationThread>> {
    #[inline]
    pub unsafe fn destroy_4d8c(
        p1: allocator<unique_ptr_SharedOldSpaceAllocationThread>,
        __p: *mut unique_ptr_SharedOldSpaceAllocationThread,
    ) {
        __destroy_at_012c(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_6b6d>> {
    #[inline]
    pub unsafe fn destroy_99c6(p1: allocator<unique_ptr_6b6d>, __p: *mut unique_ptr_6b6d) { __destroy_at_fff4(__p); }
}

impl allocator_traits<allocator<unique_ptr_c1d7>> {
    #[inline]
    pub unsafe fn destroy_3405(p1: allocator<unique_ptr_c1d7>, __p: *mut unique_ptr_c1d7) { __destroy_at_1ab3(__p); }
}

impl allocator_traits<allocator<unique_ptr_b3bc>> {
    #[inline]
    pub unsafe fn destroy_4872(p1: allocator<unique_ptr_b3bc>, __p: *mut unique_ptr_b3bc) { __destroy_at_0690(__p); }
}

impl allocator_traits<allocator<unique_ptr_TestingAssemblerBuffer>> {
    #[inline]
    pub unsafe fn destroy_277f(
        p1: allocator<unique_ptr_TestingAssemblerBuffer>,
        __p: *mut unique_ptr_TestingAssemblerBuffer,
    ) {
        __destroy_at_fa1b(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_IsolateAllocatingThread>> {
    #[inline]
    pub unsafe fn destroy_108a(
        p1: allocator<unique_ptr_IsolateAllocatingThread>,
        __p: *mut unique_ptr_IsolateAllocatingThread,
    ) {
        __destroy_at_0e2d(__p);
    }
}

impl allocator_traits<allocator<variant_FunctionType_a37b>> {
    #[inline]
    pub unsafe fn destroy_72fe(p1: allocator<variant_FunctionType_a37b>, __p: *mut variant_FunctionType_a37b) {
        __destroy_at_b893(__p);
    }
}

impl allocator_traits<allocator<__Cr_vector_Value_e452e>> {
    #[inline]
    pub unsafe fn destroy_vector_Value_0(p1: allocator<__Cr_vector_Value_e452e>, __p: *mut __Cr_vector_Value_e452e) {
        __destroy_at_vector_Value(__p);
    }
}

impl allocator_traits<allocator<vector_SourceModuleSpec>> {
    #[inline]
    pub unsafe fn destroy_vector_SourceModuleSpec_0(
        p1: allocator<vector_SourceModuleSpec>,
        __p: *mut vector_SourceModuleSpec,
    ) {
        __destroy_at_vector_SourceModuleSpec(__p);
    }
}

impl allocator_traits<allocator<vector_Module>> {
    #[inline]
    pub unsafe fn destroy_vector_Module_0(p1: allocator<vector_Module>, __p: *mut vector_Module) {
        __destroy_at_vector_Module(__p);
    }
}

impl allocator_traits<allocator<vector_RecursionGroup>> {
    #[inline]
    pub unsafe fn destroy_vector_RecursionGroup_0(
        p1: allocator<vector_RecursionGroup>,
        __p: *mut vector_RecursionGroup,
    ) {
        __destroy_at_vector_RecursionGroup(__p);
    }
}

impl allocator_traits<allocator<vector_SubType>> {
    #[inline]
    pub unsafe fn destroy_vector_SubType_0(p1: allocator<vector_SubType>, __p: *mut vector_SubType) {
        __destroy_at_vector_SubType(__p);
    }
}

impl allocator_traits<allocator<ModuleGraphSpec>> {
    #[inline]
    pub unsafe fn destroy_ModuleGraphSpec_0(p1: allocator<ModuleGraphSpec>, __p: *mut ModuleGraphSpec) {
        __destroy_at_ModuleGraphSpec(__p);
    }
}

impl allocator_traits<allocator<FunctionType>> {
    #[inline]
    pub unsafe fn destroy_FunctionType_0(p1: allocator<FunctionType>, __p: *mut FunctionType) {
        __destroy_at_FunctionType(__p);
    }
}

impl allocator_traits<allocator<StructType>> {
    #[inline]
    pub unsafe fn destroy_StructType_0(p1: allocator<StructType>, __p: *mut StructType) {
        __destroy_at_StructType(__p);
    }
}
