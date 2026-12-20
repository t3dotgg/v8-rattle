// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::experimental::fuzztests::modules_fuzztest::{
    DriverActionSpec, EdgeSpec, ModuleGraphSpec, ModuleGraphTest_ExportSnapshot, SourceModuleSpec, StmtSpec,
    SyntheticModuleKind,
};
use crate::imports::{Json_ctor_Value_ref_6eaf1, Json_ctor_Value_ref_e9d08, Json_dtor_2e845};
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Module, Local_Object, Local_String_};
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::{Global_Function, Global_Module};
use crate::include::v8_platform::{Platform, TaskPriority};
use crate::include::v8_script::ScriptCompiler_CachedData;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__hash_table::__hash_node_5ff8;
use crate::lib::__memory::allocator::{allocator_9476, allocator_i8};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::pair::{
    pair_const_i8_ptr_const_i8_ptr, pair_const_string_usize, pair_i32_i32, pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__variant::monostate::monostate;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::flags::parse::UnrecognizedFlag;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::{
    absl_AnyInvocable_fn_1c00c, absl_AnyInvocable_fn_ec2af,
};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple, tuple_usize_ref};
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeTicks;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::copies::lib::__memory::allocator::allocator_ef50;
use crate::src::builtins::copies::lib::__tree::__tree_node___value_type_string_i32_void_ptr;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{InlineCacheState, WasmCodePointer};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand, LocationOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__functional::function::__Cr_function_fn_53e4b;
use crate::src::copies::lib::__hash_table::{
    __hash_node_54bb, __hash_node_54df, __hash_node_5591, __hash_node_7495, __hash_node_OpIndex_void_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_const_u16_ptr_b8fd7;
use crate::src::copies::lib::__memory::allocator::{
    allocator_0769, allocator_1217, allocator_5c83, allocator_6c41, allocator_9dfe,
    allocator___tree_node_Node_ptr_void_ptr, allocator___tree_node_i32_void_ptr, allocator___tree_node_u32_void_ptr,
    allocator___tree_node_usize_void_ptr, allocator___tree_node_void_ptr_void_ptr, allocator_ab4d, allocator_dba3,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_JobTask_1a2db, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3,
    unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_u8_array,
};
use crate::src::copies::lib::__tree::{
    __tree_node_InstructionOperand_void_ptr, __tree_node_Node_ptr_void_ptr, __tree_node_OpIndex_void_ptr,
    __tree_node___value_type_i32_i32_void_ptr, __tree_node___value_type_u32_i32_void_ptr, __tree_node_fa79,
    __tree_node_i32_void_ptr, __tree_node_u32_void_ptr, __tree_node_usize_void_ptr, __tree_node_void_ptr_void_ptr,
};
use crate::src::copies::lib::__utility::in_place::{
    in_place_index_t_0, in_place_index_t_1, in_place_index_t_2, in_place_index_t_3,
};
use crate::src::copies::lib::__utility::pair::{
    pair_const_i32_Constant, pair_const_i32_String16, pair_const_i32_i32, pair_const_string_i32,
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u32_i32, pair_const_usize_i32,
    pair_usize_i32,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_Value, vector_i32, vector_u8};
use crate::src::copies::lib::array::array_u8_16;
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{
    __Cr_tuple_i32_ref_2c637, __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_e6c8d,
    __Cr_tuple_usize_ref_70780, tuple_V_Word32, tuple_bool, tuple_i32, tuple_string_view_ref, tuple_u32,
};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    DirectHandleUnchecked_String_, HandleScope, Handle_FixedArray, Handle_HeapNumber, Handle_JSArray,
    Handle_JSFunction, Handle_Map, Handle_Name, Handle_Object, Handle_Script, Handle_String_,
    Handle_WasmExportedFunction, Handle_WasmModuleObject,
};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::libplatform::default_job::DefaultJobState;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::managed::CppGCManaged_NativeModule_Ptr;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_JSFunction, Tagged_Script, Tagged_Smi};
use crate::src::parsing::token::Token_Value;
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge};
use crate::src::regexp::regexp_flags::Flag;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__hash_table::__hash_node_0dda;
use crate::src::torque::copies::lib::__memory::allocator::{allocator_4e6e, allocator_a10f};
use crate::src::torque::copies::lib::__tree::__tree_node_c7d7;
use crate::src::torque::copies::lib::__utility::pair::{pair_const_string_JsonValue, pair_const_string_bool};
use crate::src::torque::source_positions::SourceFileMap;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::code_space_access::CodeSpaceWriteScope;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, GenericKind, IndependentHeapType, ModuleTypeIndex, RefTypeKind, ValueType,
};
use crate::src::wasm::wasm_module::{
    WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmMemory, WasmTable, WasmTag,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator_5546;
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__tree::__tree_node___value_type_i32_u32_void_ptr;
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_u32;
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType_usize;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler_dispatcher::compiler_dispatcher_unittest::{
    MockPlatform, MockPlatform_MockForegroundTaskRunner,
};
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_e4e9,
};
use crate::test_::unittests::copies::include::cppgc::member::BasicMember_GCed_50b4;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_EphemeronKey_9f7d, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_240_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
};
use crate::test_::unittests::copies::include::v8_internal::StrongRootAllocator___tree_node_usize_void_ptr;
use crate::test_::unittests::copies::include::v8_local_handle::LocalUnchecked_FixedArray;
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_12625, __Cr_function_fn_2293d, __Cr_function_fn_3ce79, __Cr_function_fn_44151,
    __Cr_function_fn_44904, __Cr_function_fn_46dd3, __Cr_function_fn_61ee7, __Cr_function_fn_6353b,
    __Cr_function_fn_8ea33, __Cr_function_fn_a9089, __Cr_function_fn_af6cc, __Cr_function_fn_b0ec5,
    __Cr_function_fn_bb03d, __Cr_function_fn_c3274, __Cr_function_fn_cb320, __Cr_function_fn_cff63,
    __Cr_function_fn_d075e, __Cr_function_fn_dd7c2,
};
use crate::test_::unittests::copies::lib::__hash_table::{
    __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d, __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __hash_node_3016, __hash_node_55b8, __hash_node_85c7, __hash_node_CanonicalTypeIndex_void_ptr,
    __hash_node_InlineCacheState_void_ptr, __hash_node_NodeType_void_ptr, __hash_node_const_HeapEntry_ptr_void_ptr,
    __hash_node_const_i8_ptr_void_ptr, __hash_node_e83b,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    allocator_0d14, allocator_0e19, allocator_0e9e, allocator_1011, allocator_154b, allocator_176d, allocator_1c61,
    allocator_29d9, allocator_2c6d, allocator_36cd, allocator_3e41, allocator_3ee4, allocator_5241, allocator_5354,
    allocator_570f, allocator_5891, allocator_6e99, allocator_7a9c, allocator_8295, allocator_8435, allocator_856a,
    allocator_87bb, allocator_88eb, allocator_910e, allocator_94d0, allocator_9b15,
    allocator___hash_node_NodeType_void_ptr, allocator___hash_node_OpIndex_void_ptr,
    allocator___tree_node_OpIndex_void_ptr, allocator___tree_node_RuneRange_void_ptr,
    allocator___tree_node_Tagged_Smi_void_ptr, allocator___tree_node_f32_void_ptr, allocator___tree_node_f64_void_ptr,
    allocator___tree_node_i16_void_ptr, allocator___tree_node_i64_void_ptr, allocator___tree_node_i8_void_ptr,
    allocator___tree_node_isize_void_ptr, allocator___tree_node_u16_void_ptr, allocator___tree_node_u64_void_ptr,
    allocator___tree_node_u8_void_ptr, allocator_ac17, allocator_b59d, allocator_b7cd, allocator_bf54, allocator_c204,
    allocator_c820, allocator_c995, allocator_d23a, allocator_e324, allocator_e69c, allocator_e7c9, allocator_ef4a,
    allocator_f882,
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
    __Cr_unique_ptr_CompactableCustomSpace_b43ea, __Cr_unique_ptr_CompactableCustomSpace_e458b,
    __Cr_unique_ptr_CompactableCustomSpace_f9513, __Cr_unique_ptr_JobTest_05ebb, __Cr_unique_ptr_JobTest_0eb16,
    __Cr_unique_ptr_JobTest_276e7, __Cr_unique_ptr_JobTest_61dc3, __Cr_unique_ptr_JobTest_7f568,
    __Cr_unique_ptr_JobTest_9c28a, __Cr_unique_ptr_JobTest_dd431, unique_ptr_6b6d, unique_ptr_9903,
    unique_ptr_CompactableCustomSpaceForSampler, unique_ptr_ConcurrentAllocationThread, unique_ptr_CustomSpace1,
    unique_ptr_CustomSpace2, unique_ptr_CustomSpaceForTest, unique_ptr_DefaultCompactableCustomSpace,
    unique_ptr_DelegatingTracingController, unique_ptr_DeserializeThread, unique_ptr_IdentityMapOnClientThread,
    unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread, unique_ptr_MergeThread,
    unique_ptr_MutexTestThread, unique_ptr_NotCompactableCustomSpace, unique_ptr_SharedFixedArrayAllocationThread,
    unique_ptr_SharedMapSpaceAllocationThread, unique_ptr_SharedOldSpaceAllocationThread,
    unique_ptr_TestingAssemblerBuffer, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_i32,
    unique_ptr_u32,
};
use crate::test_::unittests::copies::lib::__optional::optional::optional_ASTNode;
use crate::test_::unittests::copies::lib::__tree::{
    __tree_node_0594, __tree_node_1750, __tree_node_1bd3, __tree_node_2327, __tree_node_24d6, __tree_node_3c58,
    __tree_node_40e4, __tree_node_4573, __tree_node_54d3, __tree_node_5996, __tree_node_7ddf, __tree_node_8d84,
    __tree_node_977d, __tree_node_BasePage_ptr_void_ptr, __tree_node_NormalPage_ptr_void_ptr,
    __tree_node_PositionTableEntry_void_ptr, __tree_node_RuneRange_void_ptr, __tree_node_Tagged_Smi_void_ptr,
    __tree_node___value_type_Key_Key_void_ptr, __tree_node___value_type_i32_string_void_ptr,
    __tree_node___value_type_usize_bool_void_ptr, __tree_node_b088, __tree_node_caf4, __tree_node_ce73,
    __tree_node_const_NotAssignable_ptr_void_ptr, __tree_node_d46e, __tree_node_dc66, __tree_node_e372,
    __tree_node_e37d, __tree_node_f32_void_ptr, __tree_node_f348, __tree_node_f64_void_ptr, __tree_node_i16_void_ptr,
    __tree_node_i64_void_ptr, __tree_node_i8_void_ptr, __tree_node_isize_void_ptr, __tree_node_u16_void_ptr,
    __tree_node_u64_void_ptr, __tree_node_u8_void_ptr,
};
use crate::test_::unittests::copies::lib::__utility::in_place::in_place_index_t_4;
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_0841, pair_362a, pair_3bd7, pair_7fba, pair_998d, pair_FastTypeIdType_fn, pair_HeapObjectHeader_ptr_bool,
    pair_LocationOperand_LocationOperand, pair_Regexp_ptr_i32, pair_SnapshotScopeId_18ff, pair_State_ptr_i32,
    pair_ad1f, pair_const_CrashKeyId_string, pair_const_FastTypeIdType_fn, pair_const_Key_Key,
    pair_const_MachineRepresentation_i32, pair_const_Regexp_ptr_i32, pair_const_ShuffleKey_6bb4,
    pair_const_State_ptr_i32, pair_const_Type_i32, pair_const_UseCounterFeature_i32, pair_const_i32_Block_ptr,
    pair_const_i32_MoveOnlyType_i32, pair_const_i32_MutablePage_ptr, pair_const_i32_string,
    pair_const_i32_vector_ASTNode_ptr, pair_const_string_5cdf, pair_const_string_9b1d, pair_const_string_CachedKey,
    pair_const_string_CanonicalTypeIndex, pair_const_string_CapturedOperation, pair_const_string_ExportSnapshot,
    pair_const_string_Global_Module, pair_const_string_Value, pair_const_string_f1fd, pair_const_string_pair_fn_fn,
    pair_const_string_unique_ptr_Entry, pair_const_usize_MoveOnlyType_usize, pair_const_usize_bool,
    pair_const_usize_string, pair_f64_usize, pair_fn_const_void_ptr, pair_i32_Constant, pair_i32_vector_ASTNode_ptr,
    pair_i8_ptr_bool, pair_span_const_u8_9d38, pair_string_ByteSize, pair_string_CanonicalTypeIndex,
    pair_string_Regexp_ptr, pair_string_Value, pair_string_pair_fn_fn, pair_string_unique_ptr_MoveOnlyAny,
    pair_u32_string, pair_unique_ptr_Task_TimeTicks, pair_vector_i32_vector_i32,
};
use crate::test_::unittests::copies::lib::__vector::vector::{
    __Cr_vector_Value_e452e, vector_ASTNode, vector_AllocatedOperand, vector_ConstantOperand, vector_DriverActionSpec,
    vector_Edge, vector_EdgeSpec, vector_FieldType, vector_FuzzBinopOp, vector_IRObject, vector_LastEdgeAndCounter,
    vector_Module, vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec, vector_SubType,
    vector_SyntheticModuleKind, vector_ValType,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_ASTNode, initializer_list_CopyAssignable, initializer_list_MoveAssignable,
    initializer_list_NotAssignable, initializer_list_Trivial,
};
use crate::test_::unittests::copies::lib::list::{
    __list_node_261e, __list_node_3656, __list_node_3af6, __list_node_4eab, __list_node_6b16, __list_node_6e62,
    __list_node_CopyableAny_void_ptr, __list_node_ElementOfImplCorpusType_void_ptr,
    __list_node_JumpTablePatcher_void_ptr, __list_node_JumpTableRunner_void_ptr,
    __list_node_ThreadWithNewIsolate_void_ptr, __list_node_a585, __list_node_ba5d, __list_node_base_091d,
    __list_node_base_2b2d, __list_node_base_33ac, __list_node_base_3414, __list_node_base_3c03, __list_node_base_50e2,
    __list_node_base_7ef9, __list_node_base_9588, __list_node_base_CopyableAny_void_ptr,
    __list_node_base_ElementOfImplCorpusType_void_ptr, __list_node_base_JumpTablePatcher_void_ptr,
    __list_node_base_JumpTableRunner_void_ptr, __list_node_base_ThreadWithNewIsolate_void_ptr, __list_node_base_a542,
    __list_node_base_d25b, __list_node_base_d8c2, __list_node_base_i32_void_ptr, __list_node_base_tuple_i8_void_ptr,
    __list_node_base_usize_void_ptr, __list_node_cdb3, __list_node_df83, __list_node_ff9f, __list_node_i32_void_ptr,
    __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr, list_24c3, list_6dd3, list_98dd, list_CopyableAny,
    list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33, list_i32,
    list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_0456d, __Cr_source_location___impl_value_05672,
    __Cr_source_location___impl_value_0a193, __Cr_source_location___impl_value_11225,
    __Cr_source_location___impl_value_1b787, __Cr_source_location___impl_value_208b6,
    __Cr_source_location___impl_value_2093a, __Cr_source_location___impl_value_3ccb5,
    __Cr_source_location___impl_value_5be0a, __Cr_source_location___impl_value_66d4a,
    __Cr_source_location___impl_value_6ab3e, __Cr_source_location___impl_value_8ab10,
    __Cr_source_location___impl_value_90e04, __Cr_source_location___impl_value_b40e3,
    __Cr_source_location___impl_value_dd15d, __Cr_source_location___impl_value_de52a,
    __Cr_source_location___impl_value_ed3ff,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_016c, tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1,
    tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_Key_ref,
    tuple_MachineRepresentation_ref, tuple_ModuleGraphSpec, tuple_ParameterType_i32, tuple_ShuffleKey_ref,
    tuple_Type_ref, tuple_UseCounterFeature_ref, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag,
    tuple_WasmOpcode_ca5a, tuple_a178, tuple_array_i32_4, tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01,
    tuple_cefd, tuple_const_i8_ptr_i32, tuple_d5eb, tuple_d73d, tuple_e895, tuple_f64, tuple_f893, tuple_fff1,
    tuple_fn_ref_fn_ref, tuple_i32_TestCaseData, tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8,
    tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny, tuple_list_i32_list_i32,
    tuple_list_tuple_string_CopyableAny, tuple_set_i32_set_i32, tuple_string, tuple_string_CopyableAny,
    tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string, tuple_tuple_CopyableAny,
    tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType, tuple_variant_Flag_Flag,
    tuple_vector_Module, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    __union_0_0_47b5, __union_0_0_ElementOfImplCorpusType_i32, __union_0_0_ElementOfImplCorpusType_u32,
    __union_0_0_Flag_Flag, __union_0_0_GenericKind_u32, __union_0_0_d626, __union_0_0_i8_ElementOfImplCorpusType,
    __union_1_0_19a5, __union_1_0_48b1, __union_1_0_88a5, __union_1_0_CopyableAny_6f70, __union_1_0_CopyableAny_8e33,
    __union_1_0_FunctionType_3b3d, __union_1_0_a1c4, __union_1_0_monostate_3ca4, __union_1_0_monostate_959e,
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_FunctionType_a37b, variant_d3fa, variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::src::compiler::persistent_map::PersistentMap_i32_i32;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_01e4, Assembler_GraphVisitor_04bb, Assembler_GraphVisitor_1320, Assembler_GraphVisitor_4f84,
    Assembler_GraphVisitor_79d5, Assembler_GraphVisitor_7f3a, Assembler_GraphVisitor_LoopPeelingReducer,
    Assembler_GraphVisitor_accf, Assembler_GraphVisitor_d259, Assembler_GraphVisitor_d67f, Assembler_GraphVisitor_edd0,
    Assembler_GraphVisitor_f472, Assembler_GraphVisitor_f4d1, Assembler_GraphVisitor_fe30, CatchScopeImpl_36f6,
    CatchScopeImpl_481a, CatchScopeImpl_65c0, CatchScopeImpl_6b64, CatchScopeImpl_86a8, CatchScopeImpl_86d1,
    CatchScopeImpl_88a7, CatchScopeImpl_a56d, CatchScopeImpl_b4a5, CatchScopeImpl_c17a, CatchScopeImpl_c43c,
    CatchScopeImpl_d851, CatchScopeImpl_e4e8, CatchScopeImpl_f83c,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::handles::handles::{
    DirectHandleUnchecked_HeapNumber, DirectHandleUnchecked_JSObject,
};
use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_Iterator__StackEntry;
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator___tree_node_i32_void_ptr, ZoneAllocator_5bdf,
};
use crate::test_::unittests::copies::src::zone::zone_containers::{
    ZoneVector_CopyAssignable, ZoneVector_MoveAssignable, ZoneVector_NotAssignable, ZoneVector_Trivial,
};
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_BasicBlock_ptr_ref_vtable, Matcher_Node_ptr, Matcher_Node_ptr_ref,
    Matcher_Node_ptr_ref_vtable, Matcher_Node_ptr_vtable, Matcher_TryAbortResult_ref,
    Matcher_TryAbortResult_ref_vtable, Matcher_f37d, Matcher_f37d_vtable, Matcher_i32_ref, Matcher_i32_ref_vtable,
    Matcher_u16_ref, Matcher_u16_ref_vtable, Matcher_u32_ref, Matcher_u32_ref_vtable, Matcher_u8_ref,
    Matcher_u8_ref_vtable,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{ParamGenerator_AddOrSub128,
    ParamGenerator_AddressType, ParamGenerator_ArchShuffle, ParamGenerator_BinaryOperation, ParamGenerator_BoundedLoop, ParamGenerator_BoundedPartialLoop,
    ParamGenerator_CompileType, ParamGenerator_ElementAccess, ParamGenerator_FlagAndName, ParamGenerator_FunctionId, ParamGenerator_LoadWithToInt64Extension,
    ParamGenerator_MachInst2, ParamGenerator_MachineType, ParamGenerator_MemoryAccess, ParamGenerator_MicrotaskQueueTestConfig,
    ParamGenerator_OverflowBinopOp, ParamGenerator_PureOperator, ParamGenerator_ShuffleWithZeroInput, ParamGenerator_SwizzleConstants,
    ParamGenerator_TrapHandlerStyle, ParamGenerator_a254, ParamGenerator_e805, ParamGenerator_i32, ParamGenerator_path, ParamGenerator_tuple_ParameterType_i32,
    ParamGenerator_tuple_ValueType_SharedFlag, ParamGenerator_tuple_ValueType_bool_SharedFlag, ParamGenerator_tuple_bool_bool,
    ParamGenerator_tuple_i32_TestCaseData, ParameterizedTestSuiteInfo_03b1_InstantiationInfo, ParameterizedTestSuiteInfo_03b1_TestInfo,
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo, ParameterizedTestSuiteInfo_1ec9_TestInfo, ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    ParameterizedTestSuiteInfo_35d5_TestInfo, ParameterizedTestSuiteInfo_6818_InstantiationInfo, ParameterizedTestSuiteInfo_6818_TestInfo,
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo, ParameterizedTestSuiteInfo_6b70_TestInfo, ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    ParameterizedTestSuiteInfo_86e2_TestInfo, ParameterizedTestSuiteInfo_8d2e_InstantiationInfo, ParameterizedTestSuiteInfo_8d2e_TestInfo,
    ParameterizedTestSuiteInfo_9090_InstantiationInfo, ParameterizedTestSuiteInfo_9090_TestInfo, ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    ParameterizedTestSuiteInfo_9591_TestInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo, ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo, ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo, ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
    ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo, ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo, ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo, ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo, ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo, ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo, ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo, ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
    ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo, ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo, ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo, ParameterizedTestSuiteInfo_a031_InstantiationInfo, ParameterizedTestSuiteInfo_a031_TestInfo,
    ParameterizedTestSuiteInfo_ab71_InstantiationInfo, ParameterizedTestSuiteInfo_ab71_TestInfo, ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    ParameterizedTestSuiteInfo_b4c7_TestInfo, ParameterizedTestSuiteInfo_cc61_InstantiationInfo, ParameterizedTestSuiteInfo_cc61_TestInfo,
    ParameterizedTestSuiteInfo_d072_InstantiationInfo, ParameterizedTestSuiteInfo_d072_TestInfo, ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    ParameterizedTestSuiteInfo_d5b8_TestInfo, ParameterizedTestSuiteInfo_e22d_InstantiationInfo, ParameterizedTestSuiteInfo_e22d_TestInfo,
    ParameterizedTestSuiteInfo_e542_InstantiationInfo, ParameterizedTestSuiteInfo_e542_TestInfo, ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    ParameterizedTestSuiteInfo_ee71_TestInfo, ParameterizedTestSuiteInfo_f291_InstantiationInfo, ParameterizedTestSuiteInfo_f291_TestInfo,
    TestParamInfo_AddOrSub128, TestParamInfo_AddressType, TestParamInfo_ArchShuffle, TestParamInfo_BinaryOperation, TestParamInfo_BoundedLoop,
    TestParamInfo_BoundedPartialLoop, TestParamInfo_CompileType, TestParamInfo_ElementAccess, TestParamInfo_FlagAndName, TestParamInfo_FunctionId,
    TestParamInfo_LoadWithToInt64Extension, TestParamInfo_MachInst2, TestParamInfo_MachineType, TestParamInfo_MemoryAccess, TestParamInfo_MicrotaskQueueTestConfig,
    TestParamInfo_OverflowBinopOp, TestParamInfo_PureOperator, TestParamInfo_ShuffleWithZeroInput, TestParamInfo_SwizzleConstants,
    TestParamInfo_TrapHandlerStyle, TestParamInfo_d5d0, TestParamInfo_d792, TestParamInfo_i32, TestParamInfo_path, TestParamInfo_tuple_ParameterType_i32,
    TestParamInfo_tuple_ValueType_SharedFlag, TestParamInfo_tuple_ValueType_bool_SharedFlag, TestParamInfo_tuple_bool_bool, TestParamInfo_tuple_i32_TestCaseData,
    internal_ParamGenerator_SharedOperator_752f5, internal_ParamGenerator_SharedOperator_b0a6e, testing_TestParamInfo_SharedOperator_358be,
testing_TestParamInfo_SharedOperator_88eff};
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::heap_unittest::DeleteNative;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::memory_measurement_unittest::{MockTaskRunner, MockTaskRunner_vtable};
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::strong_root_allocator_unittest::StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped;
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
use crate::test_::unittests::interpreter::source_positions_unittest::TestCaseData;
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
use crate::test_::unittests::objects::managed_unittest::{DeleteCounter, WithSharedManagedTag};
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
use crate::test_::unittests::parser::scanner_streams_unittest::ChunkSource_Chunk;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{
    SnapshotScopeId, SnapshotSourceScopeData, VariableDefinition,
};
use crate::test_::unittests::snapshot::serialize_unittest::InternalFieldData;
use crate::test_::unittests::strings::shared_strings_unittest::{OneByteResource, TwoByteResource};
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper};
use crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver;
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{
    JumpTablePatcher, JumpTablePatcher_vtable, JumpTableRunner, JumpTableRunner_vtable,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::FuzzBinopOp;
use crate::test_::unittests::wasm::streaming_compilation_unittest::{CompilationState, TestResolver_vtable};
use crate::test_::unittests::wasm::streaming_decoder_unittest::{EmptyResolver, EmptyResolver_vtable};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, RecursionGroup, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_compile_module::{
    WasmCompileHelper_TestResolver, WasmCompileHelper_TestResolver_vtable,
};
use crate::test_::unittests::wasm::wasm_metrics_unittest::{
    CompilationStatus, CompileResolver, CompileResolver_vtable, MetricsRecorder, MetricsRecorder_vtable,
    MockPlatform_MockJobHandle, MockPlatform_MockTaskRunner,
};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    ThreadWithNewIsolate, ThreadWithNewIsolate_vtable, WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::coverage::ThreadStackInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::element_of_impl::ElementOfImplCorpusType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_Edge, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter, RegexpDFA_State,
    RegexpDFA_State_StateTransition,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::FuzzingMockStream;
use crate::third_party::fuzztest::src::fuzztest::internal::io::FilePathAndData;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::fuzztest::src::fuzztest::internal::serialization::IRObject;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ReturnAction_i32_OnceImpl_usize, testing_OnceAction_fn_0502b, testing_OnceAction_fn_4ad44,
    testing_OnceAction_fn_4c147, testing_OnceAction_fn_5842d, testing_OnceAction_fn_9f2f6, testing_OnceAction_fn_a9deb,
    testing_OnceAction_fn_b2a95, testing_OnceAction_fn_b5201,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherDescriberInterface, Matcher_string_ref, Matcher_string_ref_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::onepass::InstCond;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[inline]
pub unsafe fn __Cr_construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_35_2a3f6(
    __location: *mut ChunkSource_Chunk,
    __args: ChunkSource_Chunk,
) -> *mut ChunkSource_Chunk {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_03575(
    __location: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_32bb3(__location: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda{
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_d9810(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_a3fe2(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_50218(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda {
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_f7b59(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335 {
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_c91e1(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_b8c45(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_0828a(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367 {
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_e1ef4(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392 {
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_ebb3e(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_a2933(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_37bb9(
    __location: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_51c75(
    __location: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_35_6acff(
    __location: *mut Value,
    __args: *mut Value,
) -> *mut Value {
    Json_ctor_Value_ref_6eaf1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Value_Value_ref_Value_ptr(__location: *mut Value, __args: *const Value) -> *mut Value {
    Json_ctor_Value_ref_e9d08(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c58c(
    __location: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    rt::new_at(__location, RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter::new())
}

#[inline]
pub unsafe fn construct_at_TestCase_4480(
    __location: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestCase_569b(
    __location: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestCase_17e4(
    __location: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestCase_c6c2(
    __location: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Wrapped_Wrapped_ptr(
    __location: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
) -> *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
    rt::new_at(__location, rt::zeroed!(StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped))
}

#[inline]
pub unsafe fn construct_at_AnyInvocable_fn_180c(
    __location: *mut absl_AnyInvocable_fn_1c00c,
    __args: *mut absl_AnyInvocable_fn_1c00c,
) -> *mut absl_AnyInvocable_fn_1c00c {
    absl_AnyInvocable_fn_1c00c::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_i8_ptr_i8_ptr_ptr(__location: *mut *mut i8) -> *mut *mut i8 {
    rt::new_at(__location, std::ptr::null_mut::<i8>())
}

#[inline]
pub unsafe fn construct_at_i8_u8_ref_i8_ptr(__location: *mut i8, __args: u8) -> *mut i8 {
    rt::new_at(__location, __args as i8)
}

#[inline]
pub unsafe fn construct_at_const_string_ptr_1674(
    __location: *mut *const string,
    __args: *const string,
) -> *mut *const string {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e5d1(
    __location: *mut *const MatcherDescriberInterface,
    __args: *const MatcherDescriberInterface,
) -> *mut *const MatcherDescriberInterface {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b960(__location: *mut *const TestInfo, __args: *const TestInfo) -> *mut *const TestInfo {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_617a(
    __location: *mut *const SnapshotSourceScopeData,
    __args: *const SnapshotSourceScopeData,
) -> *mut *const SnapshotSourceScopeData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_09ff(
    __location: *mut *const CopyAssignable,
    __args: *const CopyAssignable,
) -> *mut *const CopyAssignable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9612(__location: *mut *const HeapEntry, __args: *const HeapEntry) -> *mut *const HeapEntry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_4c09(
    __location: *mut *const HeapGraphEdge,
    __args: *const HeapGraphEdge,
) -> *mut *const HeapGraphEdge {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ba0c(
    __location: *mut *const MoveAssignable,
    __args: *const MoveAssignable,
) -> *mut *const MoveAssignable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_579b(
    __location: *mut *const NotAssignable,
    __args: *const NotAssignable,
) -> *mut *const NotAssignable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ecaf(__location: *mut *const Operator, __args: *const Operator) -> *mut *const Operator {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_0c28(__location: *mut *const SubType, __args: *const SubType) -> *mut *const SubType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_void_ptr_7722(
    __location: *mut *const rt::c_void,
    __args: *const rt::c_void,
) -> *mut *const rt::c_void {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_StackStartMarker_8846(
    __location: *mut StackStartMarker,
    __args: StackStartMarker,
) -> *mut StackStartMarker {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_Block_Block_ptr(__location: *mut Block, __args: *mut Block) -> *mut Block {
    rt::new_at(__location, Block::new_Block_ref(__args))
}

#[inline]
pub unsafe fn construct_at_Block_usize_Block_ptr(__location: *mut Block, __args: usize) -> *mut Block {
    rt::new_at(__location, Block::new(__args))
}

#[inline]
pub unsafe fn construct_at_Allocation_05f5(
    __location: *mut TestAllocationSampler_Allocation,
    __args: TestAllocationSampler_Allocation,
) -> *mut TestAllocationSampler_Allocation {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_2af4(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
    __args: *const BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    BasicCrossThreadPersistent_GCed_69a7::internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_0b816(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1b787.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a420(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    rt::new_at(
        __location,
        BasicCrossThreadPersistent_GCed_69a7::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_2093a.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_4fcb(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
    __args: *mut BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    BasicCrossThreadPersistent_GCed_69a7::internal_ctor_BasicCrossThreadPersistent_GCed_69a7_ref_Source_9968e(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_90e04.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a359(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __args: *const BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    BasicCrossThreadPersistent_GCed_e4e9::internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_c89b4(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_11225.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_78a4(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    rt::new_at(
        __location,
        BasicCrossThreadPersistent_GCed_e4e9::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_ed3ff.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_98f3(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __args: *mut BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    BasicCrossThreadPersistent_GCed_e4e9::internal_ctor_BasicCrossThreadPersistent_GCed_e4e9_ref_Source_0f328(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_05672.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7243(
    __location: *mut BasicMember_GCed_50b4,
    __args: *mut BasicMember_GCed_50b4,
) -> *mut BasicMember_GCed_50b4 {
    BasicMember_GCed_50b4::internal_ctor_BasicMember_GCed_50b4_ref_cb6a9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ce54(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __args: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::internal_ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref_4b25a(__location, __args, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8ab10.p() }));
    __location
}

#[inline]
pub unsafe fn construct_at_9ff3(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    rt::new_at(
        __location,
        internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_66d4a.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_4c46(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __args: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::internal_ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref_e9cfa(__location, __args, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0a193.p() }));
    __location
}

#[inline]
pub unsafe fn construct_at_04db(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __args: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::internal_ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref_S_2a7c0(__location, __args, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b40e3.p() }));
    __location
}

#[inline]
pub unsafe fn construct_at_6458(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    rt::new_at(
        __location,
        internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_de52a.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_3b03(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __args: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::internal_ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref_S_4f675(__location, __args, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0456d.p() }));
    __location
}

#[inline]
pub unsafe fn construct_at_7d95(
    __location: *mut BasicPersistent_GCed_131072_161b,
) -> *mut BasicPersistent_GCed_131072_161b {
    rt::new_at(
        __location,
        BasicPersistent_GCed_131072_161b::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_dd15d.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_fea2(
    __location: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
    BasicPersistent_GCed_240_StrongPersistentPolicy::ctor_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3ccb5.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ae13(
    __location: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
    rt::new_at(
        __location,
        BasicPersistent_GCed_8_StrongPersistentPolicy::new(SourceLocation::Current(source_location {
            __ptr_: __Cr_source_location___impl_value_208b6.p(),
        })),
    )
}

#[inline]
pub unsafe fn construct_at_d957(
    __location: *mut BasicPersistent_EphemeronKey_9f7d,
    __args: *mut BasicPersistent_EphemeronKey_9f7d,
) -> *mut BasicPersistent_EphemeronKey_9f7d {
    BasicPersistent_EphemeronKey_9f7d::ctor_BasicPersistent_EphemeronKey_9f7d_ref(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5be0a.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_39ed(
    __location: *mut BasicPersistent_EphemeronKey_9f7d,
    __args: *mut EphemeronKey,
) -> *mut BasicPersistent_EphemeronKey_9f7d {
    BasicPersistent_EphemeronKey_9f7d::ctor(
        __location,
        __args,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6ab3e.p() }),
    );
    __location
}

#[inline]
pub unsafe fn construct_at_TestPlatform_ab38(
    __location: *mut TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> *mut TestPlatform {
    TestPlatform::ctor(__location, __Cr_unique_ptr_TracingController_f7ec3::new_3861(__args));
    __location
}

#[inline]
pub unsafe fn construct_at_CopyableAny_11b1(
    __location: *mut CopyableAny,
    __args: *const CopyableAny,
) -> *mut CopyableAny {
    rt::new_at(__location, CopyableAny::internal_new_CopyableAny_ref_11b81(__args))
}

#[inline]
pub unsafe fn construct_at_CopyableAny_9459(
    __location: *mut CopyableAny,
    __args: *mut CopyableAny,
) -> *mut CopyableAny {
    rt::new_at(__location, CopyableAny::internal_new_CopyableAny_ref_1c830(__args))
}

#[inline]
pub unsafe fn construct_at_3a8d(
    __location: *mut DictionaryEntry_string,
    __args: *const DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    DictionaryEntry_string::internal_ctor_DictionaryEntry_string_ref_ae5bf(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_496a(
    __location: *mut DictionaryEntry_string,
    __args: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    DictionaryEntry_string::internal_ctor_DictionaryEntry_string_ref_722f1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_52f3(
    __location: *mut DictionaryEntry_vector_i32,
    __args: *const DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    DictionaryEntry_vector_i32::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3b70(
    __location: *mut DictionaryEntry_vector_i32,
    __args: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    rt::new_at(__location, DictionaryEntry_vector_i32::new(__args))
}

#[inline]
pub unsafe fn construct_at_b21c(
    __location: *mut DictionaryEntry_vector_u8,
    __args: *const DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    DictionaryEntry_vector_u8::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_51a7(
    __location: *mut DictionaryEntry_vector_u8,
    __args: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    rt::new_at(__location, DictionaryEntry_vector_u8::new(__args))
}

#[inline]
pub unsafe fn construct_at_c695(
    __location: *mut DictionaryEntry_vector_u16,
    __args: *const DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    DictionaryEntry_vector_u16::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_579f(
    __location: *mut DictionaryEntry_vector_u16,
    __args: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    rt::new_at(__location, DictionaryEntry_vector_u16::new(__args))
}

#[inline]
pub unsafe fn construct_at_125f(
    __location: *mut ElementOfImplCorpusType,
    __args: ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d249(
    __location: *mut ElementOfImplCorpusType,
    __args: ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_FilePathAndData_0e82(
    __location: *mut FilePathAndData,
    __args: *mut FilePathAndData,
) -> *mut FilePathAndData {
    FilePathAndData::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_FuzzTest_ptr_6ab7(
    __location: *mut *mut FuzzTest,
    __args: *mut FuzzTest,
) -> *mut *mut FuzzTest {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_FuzzTest_ptr_3e3e(
    __location: *mut *mut FuzzTest,
    __args: *mut FuzzTest,
) -> *mut *mut FuzzTest {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_FuzzTest_0e2f(
    __location: *mut FuzzTest,
    __args: *mut BasicTestInfo,
    __args_3: *mut absl_AnyInvocable_fn_ec2af,
) -> *mut FuzzTest {
    rt::temp!(t_2, BasicTestInfo);
    rt::temp!(t_3, absl_AnyInvocable_fn_ec2af);
    BasicTestInfo::internal_ctor_BasicTestInfo_ref_c7ff6(t_2.p(), __args);
    FuzzTest::ctor(__location, t_2.live(), {
        absl_AnyInvocable_fn_ec2af::ctor(t_3.p(), __args_3);
        t_3.live()
    });
    __location
}

#[inline]
pub unsafe fn construct_at_Input_ptr_409b(
    __location: *mut *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Input_ptr_1f10(
    __location: *mut *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Input_Input_ref_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *const FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    rt::new_at(__location, FuzzTestFuzzerImpl_Input::internal_new_Input_ref_e3443(__args))
}

#[inline]
pub unsafe fn construct_at_Input_Input_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    rt::new_at(__location, FuzzTestFuzzerImpl_Input::internal_new_Input_ref_b036a(__args))
}

#[inline]
pub unsafe fn __Cr_construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_35_d816e(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_35_9dc87(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Edge_Edge_Edge_ptr(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_State_State_ref_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *const RegexpDFA_State,
) -> *mut RegexpDFA_State {
    RegexpDFA_State::ctor_State_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_State_State_ptr(__location: *mut RegexpDFA_State) -> *mut RegexpDFA_State {
    RegexpDFA_State::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_State_State_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    rt::new_at(__location, RegexpDFA_State::new(__args))
}

#[inline]
pub unsafe fn construct_at_StateTransition_0db3(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *const RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    RegexpDFA_State_StateTransition::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_StateTransition_4390(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    rt::new_at(__location, RegexpDFA_State_StateTransition::new(__args))
}

#[inline]
pub unsafe fn construct_at_ThreadStackInfo_44de(__location: *mut ThreadStackInfo) -> *mut ThreadStackInfo {
    rt::new_at(__location, ThreadStackInfo::new())
}

#[inline]
pub unsafe fn construct_at_ASTNode_ptr_e242(__location: *mut *mut ASTNode, __args: *mut ASTNode) -> *mut *mut ASTNode {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(
    __location: *mut ASTNode,
    __args: *const ASTNode,
) -> *mut ASTNode {
    ASTNode::grammar_ctor_ASTNode_ref_b2e0b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ASTNode_ASTNode_ASTNode_ptr(__location: *mut ASTNode, __args: *mut ASTNode) -> *mut ASTNode {
    ASTNode::grammar_ctor_ASTNode_ref_82944(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_IRObject_ed33(__location: *mut IRObject, __args: *const IRObject) -> *mut IRObject {
    IRObject::no_adl_ctor_IRObject_ref_3de0c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_IRObject_ce52(__location: *mut IRObject, __args: *mut IRObject) -> *mut IRObject {
    IRObject::no_adl_ctor_IRObject_ref_3de0c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_IRObject_IRObject_ptr(__location: *mut IRObject) -> *mut IRObject {
    rt::new_at(__location, IRObject::new())
}

#[inline]
pub unsafe fn construct_at_IRObject_IRObject_IRObject_ptr(
    __location: *mut IRObject,
    __args: *mut IRObject,
) -> *mut IRObject {
    IRObject::no_adl_ctor_IRObject_ref_cf82d(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_i32_u32_ref_i32_ptr(__location: *mut i32, __args: u32) -> *mut i32 {
    rt::new_at(__location, __args as i32)
}

#[inline]
pub unsafe fn construct_at_i32_usize_ref_i32_ptr(__location: *mut i32, __args: usize) -> *mut i32 {
    rt::new_at(__location, __args as i32)
}

#[inline]
pub unsafe fn construct_at_i64_i64_ref_i64_ptr(__location: *mut i64, __args: i64) -> *mut i64 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_State_ptr_ptr_5c7e(
    __location: *mut *mut *mut DFA_State,
    __args: *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_State_ptr_ptr_d410(
    __location: *mut *mut *mut DFA_State,
    __args: *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_State_ptr_e651(
    __location: *mut *mut DFA_State,
    __args: *mut DFA_State,
) -> *mut *mut DFA_State {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_State_ptr_3e3d(
    __location: *mut *mut DFA_State,
    __args: *mut DFA_State,
) -> *mut *mut DFA_State {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Frame_Frame_Frame_ptr(__location: *mut Frame, __args: *mut Frame) -> *mut Frame {
    rt::new_at(__location, Frame::new(__args))
}

#[inline]
pub unsafe fn construct_at_Frame_c3c1(__location: *mut Frame, __args: *mut *mut Regexp, __args_3: i32) -> *mut Frame {
    rt::new_at(__location, Frame::new_Regexp_ptr_ptr(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_InstCond_InstCond_ptr(__location: *mut InstCond) -> *mut InstCond {
    rt::new_at(__location, rt::zeroed!(InstCond))
}

#[inline]
pub unsafe fn construct_at_Thread_ptr_52c3(
    __location: *mut *mut NFA_Thread,
    __args: *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Thread_ptr_b205(
    __location: *mut *mut NFA_Thread,
    __args: *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Thread_Thread_ptr(__location: *mut NFA_Thread) -> *mut NFA_Thread {
    rt::new_at(__location, rt::zeroed!(NFA_Thread))
}

#[inline]
pub unsafe fn construct_at_Prefilter_ptr_1bf4(
    __location: *mut *mut Prefilter,
    __args: *mut Prefilter,
) -> *mut *mut Prefilter {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Prefilter_ptr_Prefilter_ptr_ptr(__location: *mut *mut Prefilter) -> *mut *mut Prefilter {
    rt::new_at(__location, std::ptr::null_mut::<Prefilter>())
}

#[inline]
pub unsafe fn construct_at_Prefilter_ptr_fa34(
    __location: *mut *mut Prefilter,
    __args: *mut Prefilter,
) -> *mut *mut Prefilter {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Entry_Entry_ptr(__location: *mut PrefilterTree_Entry) -> *mut PrefilterTree_Entry {
    rt::new_at(__location, PrefilterTree_Entry::new())
}

#[inline]
pub unsafe fn construct_at_Entry_Entry_Entry_ptr(
    __location: *mut PrefilterTree_Entry,
    __args: *mut PrefilterTree_Entry,
) -> *mut PrefilterTree_Entry {
    rt::new_at(__location, PrefilterTree_Entry::new_Entry_ref(__args))
}

#[inline]
pub unsafe fn construct_at_Inst_Inst_ptr(__location: *mut Prog_Inst) -> *mut Prog_Inst {
    rt::new_at(__location, rt::zeroed!(Prog_Inst))
}

#[inline]
pub unsafe fn construct_at_RE2_ptr_RE2_ptr_ref_RE2_ptr_ptr(
    __location: *mut *mut RE2,
    __args: *mut RE2,
) -> *mut *mut RE2 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Regexp_ptr_Regexp_ptr_ptr(__location: *mut *mut Regexp) -> *mut *mut Regexp {
    rt::new_at(__location, std::ptr::null_mut::<Regexp>())
}

#[inline]
pub unsafe fn construct_at_Regexp_ptr_4074(__location: *mut *mut Regexp, __args: *mut Regexp) -> *mut *mut Regexp {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_RuneRange_63af(__location: *mut RuneRange, __args: RuneRange) -> *mut RuneRange {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_RuneRange_fbf2(__location: *mut RuneRange, __args: RuneRange) -> *mut RuneRange {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Splice_f3cf(
    __location: *mut Splice,
    __args: *mut Regexp,
    __args_3: *mut *mut Regexp,
    __args_4: i32,
) -> *mut Splice {
    rt::new_at(__location, Splice::new(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_db41(
    __location: *mut *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b133(
    __location: *mut *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WalkState_bool_3029(
    __location: *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut WalkState_bool {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_3e2f(
    __location: *mut *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_909d(
    __location: *mut *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WalkState_i32_2183(
    __location: *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut WalkState_i32 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_ba6b(
    __location: *mut *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b44a(
    __location: *mut *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WalkState_Frag_c3fe(
    __location: *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut WalkState_Frag {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_9b73(
    __location: *mut *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_eb19(
    __location: *mut *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_fb00(
    __location: *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut WalkState_Info_ptr {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_6511(
    __location: *mut *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_def8(
    __location: *mut *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3aab(
    __location: *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut WalkState_Regexp_ptr {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_i16_i16_i16_ptr(__location: *mut i16, __args: i16) -> *mut i16 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_i8_i8_ref_i8_ptr(__location: *mut i8, __args: i8) -> *mut i8 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c405(
    __location: *mut __hash_node_const_i8_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_3ee4,
    __args_4: *const i8,
) -> *mut __hash_node_const_i8_ptr_void_ptr {
    __hash_node_const_i8_ptr_void_ptr::ctor_5886(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_935c(
    __location: *mut __hash_node_const_HeapEntry_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_c995,
    __args_4: *const HeapEntry,
) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
    __hash_node_const_HeapEntry_ptr_void_ptr::ctor_8a7f(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_caab(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_ab88(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_a86f(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_i32_i32,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_a9fc(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_5a37(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_7095(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9b64(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_c2ed(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_31b6(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_i32_i32,
) -> *mut __hash_node_54df {
    __hash_node_54df::ctor_b257(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_ecc1(
    __location: *mut __hash_node_5591,
    __args: usize,
    __args_3: allocator_ab4d,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_i32_ref_7cb02,
    __args_6: tuple,
) -> *mut __hash_node_5591 {
    __hash_node_5591::ctor_d317(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_c291(
    __location: *mut __hash_node_0dda,
    __args: i32,
    __args_3: allocator_a10f,
    __args_4: *mut pair_i8_ptr_bool,
) -> *mut __hash_node_0dda {
    __hash_node_0dda::ctor_017e(__location, __args as usize, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_deea(
    __location: *mut __hash_node_7495,
    __args: usize,
    __args_3: allocator_5c83,
    __args_4: *mut pair_const_string_i32,
) -> *mut __hash_node_7495 {
    __hash_node_7495::ctor_5fc8(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_2e11(
    __location: *mut __hash_node_e83b,
    __args: i32,
    __args_3: allocator_5354,
    __args_4: *const i8,
    __args_5: *mut *mut rt::c_void,
) -> *mut __hash_node_e83b {
    __hash_node_e83b::ctor_4619(__location, __args as usize, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_3d8c(
    __location: *mut __hash_node_5ff8,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: *mut string,
    __args_5: *mut usize,
) -> *mut __hash_node_5ff8 {
    __hash_node_5ff8::ctor_86b6(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_b195(
    __location: *mut __hash_node_55b8,
    __args: usize,
    __args_3: allocator_1011,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_55b8 {
    __hash_node_55b8::ctor_f960(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_a5bf(
    __location: *mut __hash_node_54bb,
    __args: usize,
    __args_3: allocator_1217,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_e6c8d,
    __args_6: tuple,
) -> *mut __hash_node_54bb {
    __hash_node_54bb::ctor_f0ee(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_af99(
    __location: *mut __hash_node_3016,
    __args: usize,
    __args_3: allocator_9b15,
    __args_4: *mut pair_const_usize_string,
) -> *mut __hash_node_3016 {
    __hash_node_3016::ctor_f2c6(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8fe0(
    __location: *mut __hash_node_85c7,
    __args: usize,
    __args_3: allocator_ac17,
    __args_4: piecewise_construct_t,
    __args_5: tuple_Type_ref,
    __args_6: tuple,
) -> *mut __hash_node_85c7 {
    __hash_node_85c7::ctor_95f0(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_2ecc(
    __location: *mut __hash_node_InlineCacheState_void_ptr,
    __args: usize,
    __args_3: allocator_5241,
    __args_4: InlineCacheState,
) -> *mut __hash_node_InlineCacheState_void_ptr {
    __hash_node_InlineCacheState_void_ptr::ctor_5ea5(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7979(
    __location: *mut __hash_node_OpIndex_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_OpIndex_void_ptr,
    __args_4: OpIndex,
) -> *mut __hash_node_OpIndex_void_ptr {
    __hash_node_OpIndex_void_ptr::ctor_c760(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_ee6b___hash_node_NodeType_void_ptr_ptr(
    __location: *mut __hash_node_NodeType_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_NodeType_void_ptr,
    __args_4: NodeType,
) -> *mut __hash_node_NodeType_void_ptr {
    __hash_node_NodeType_void_ptr::ctor_0784(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9403(
    __location: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __args: usize,
    __args_3: allocator_e69c,
    __args_4: *mut MockPlatform_MockJobHandle,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294::ctor_5d22(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_fe3a(
    __location: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d,
    __args: usize,
    __args_3: allocator_bf54,
    __args_4: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d::ctor_148d(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_eb57(
    __location: *mut __hash_node_CanonicalTypeIndex_void_ptr,
    __args: usize,
    __args_3: allocator_29d9,
    __args_4: CanonicalTypeIndex,
) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
    __hash_node_CanonicalTypeIndex_void_ptr::ctor_7245(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_4fc7(
    __location: *mut __list_node_CopyableAny_void_ptr,
    __args: *mut __list_node_base_CopyableAny_void_ptr,
    __args_3: *mut __list_node_base_CopyableAny_void_ptr,
) -> *mut __list_node_CopyableAny_void_ptr {
    rt::new_at(__location, __list_node_CopyableAny_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a88e(
    __location: *mut __list_node_ElementOfImplCorpusType_void_ptr,
    __args: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    __args_3: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
    rt::new_at(__location, __list_node_ElementOfImplCorpusType_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3ba3(
    __location: *mut __list_node_i32_void_ptr,
    __args: *mut __list_node_base_i32_void_ptr,
    __args_3: *mut __list_node_base_i32_void_ptr,
) -> *mut __list_node_i32_void_ptr {
    rt::new_at(__location, __list_node_i32_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_53d6(
    __location: *mut __list_node_261e,
    __args: *mut __list_node_base_d8c2,
    __args_3: *mut __list_node_base_d8c2,
) -> *mut __list_node_261e {
    rt::new_at(__location, __list_node_261e::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f05a(
    __location: *mut __list_node_tuple_i8_void_ptr,
    __args: *mut __list_node_base_tuple_i8_void_ptr,
    __args_3: *mut __list_node_base_tuple_i8_void_ptr,
) -> *mut __list_node_tuple_i8_void_ptr {
    rt::new_at(__location, __list_node_tuple_i8_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fc2f(
    __location: *mut __list_node_6b16,
    __args: *mut __list_node_base_091d,
    __args_3: *mut __list_node_base_091d,
) -> *mut __list_node_6b16 {
    rt::new_at(__location, __list_node_6b16::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7243___list_node_ba5d_ptr(
    __location: *mut __list_node_ba5d,
    __args: *mut __list_node_base_d25b,
    __args_3: *mut __list_node_base_d25b,
) -> *mut __list_node_ba5d {
    rt::new_at(__location, __list_node_ba5d::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c6be(
    __location: *mut __list_node_4eab,
    __args: *mut __list_node_base_3c03,
    __args_3: *mut __list_node_base_3c03,
) -> *mut __list_node_4eab {
    rt::new_at(__location, __list_node_4eab::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_adbc(
    __location: *mut __list_node_df83,
    __args: *mut __list_node_base_9588,
    __args_3: *mut __list_node_base_9588,
) -> *mut __list_node_df83 {
    rt::new_at(__location, __list_node_df83::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_2edf(
    __location: *mut __list_node_3af6,
    __args: *mut __list_node_base_2b2d,
    __args_3: *mut __list_node_base_2b2d,
) -> *mut __list_node_3af6 {
    rt::new_at(__location, __list_node_3af6::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_1bad(
    __location: *mut __list_node_3656,
    __args: *mut __list_node_base_33ac,
    __args_3: *mut __list_node_base_33ac,
) -> *mut __list_node_3656 {
    rt::new_at(__location, __list_node_3656::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_bf4e(
    __location: *mut __list_node_ff9f,
    __args: *mut __list_node_base_7ef9,
    __args_3: *mut __list_node_base_7ef9,
) -> *mut __list_node_ff9f {
    rt::new_at(__location, __list_node_ff9f::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_dc01(
    __location: *mut __list_node_6e62,
    __args: *mut __list_node_base_a542,
    __args_3: *mut __list_node_base_a542,
) -> *mut __list_node_6e62 {
    rt::new_at(__location, __list_node_6e62::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5c51(
    __location: *mut __list_node_a585,
    __args: *mut __list_node_base_50e2,
    __args_3: *mut __list_node_base_50e2,
) -> *mut __list_node_a585 {
    rt::new_at(__location, __list_node_a585::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_39b8(
    __location: *mut __list_node_cdb3,
    __args: *mut __list_node_base_3414,
    __args_3: *mut __list_node_base_3414,
) -> *mut __list_node_cdb3 {
    rt::new_at(__location, __list_node_cdb3::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f5ca(
    __location: *mut __list_node_usize_void_ptr,
    __args: *mut __list_node_base_usize_void_ptr,
    __args_3: *mut __list_node_base_usize_void_ptr,
) -> *mut __list_node_usize_void_ptr {
    rt::new_at(__location, __list_node_usize_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_effd(
    __location: *mut __list_node_JumpTablePatcher_void_ptr,
    __args: *mut __list_node_base_JumpTablePatcher_void_ptr,
    __args_3: *mut __list_node_base_JumpTablePatcher_void_ptr,
) -> *mut __list_node_JumpTablePatcher_void_ptr {
    rt::new_at(__location, __list_node_JumpTablePatcher_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fd9e(
    __location: *mut __list_node_JumpTableRunner_void_ptr,
    __args: *mut __list_node_base_JumpTableRunner_void_ptr,
    __args_3: *mut __list_node_base_JumpTableRunner_void_ptr,
) -> *mut __list_node_JumpTableRunner_void_ptr {
    rt::new_at(__location, __list_node_JumpTableRunner_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3a4b(
    __location: *mut __list_node_ThreadWithNewIsolate_void_ptr,
    __args: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    __args_3: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
    rt::new_at(__location, __list_node_ThreadWithNewIsolate_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_9b66(
    __location: *mut __tree_node_e37d,
    __args: allocator_7a9c,
    __args_3: *const CopyAssignable,
) -> *mut __tree_node_e37d {
    __tree_node_e37d::ctor_2023(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_600f(
    __location: *mut __tree_node_2327,
    __args: allocator_154b,
    __args_3: *const MoveAssignable,
) -> *mut __tree_node_2327 {
    __tree_node_2327::ctor_e6bc(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f16c(
    __location: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
    __args: allocator_0d14,
    __args_3: *const NotAssignable,
) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
    __tree_node_const_NotAssignable_ptr_void_ptr::ctor_9329(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_42fa(
    __location: *mut __tree_node_BasePage_ptr_void_ptr,
    __args: allocator_1c61,
    __args_3: *mut BasePage,
) -> *mut __tree_node_BasePage_ptr_void_ptr {
    __tree_node_BasePage_ptr_void_ptr::ctor_f4e1(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_75f2(
    __location: *mut __tree_node_f64_void_ptr,
    __args: allocator___tree_node_f64_void_ptr,
    __args_3: f64,
) -> *mut __tree_node_f64_void_ptr {
    __tree_node_f64_void_ptr::ctor_5629(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_89ab(
    __location: *mut __tree_node_f32_void_ptr,
    __args: allocator___tree_node_f32_void_ptr,
    __args_3: f32,
) -> *mut __tree_node_f32_void_ptr {
    __tree_node_f32_void_ptr::ctor_b890(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2164(
    __location: *mut __tree_node_i32_void_ptr,
    __args: allocator___tree_node_i32_void_ptr,
    __args_3: i32,
) -> *mut __tree_node_i32_void_ptr {
    __tree_node_i32_void_ptr::ctor_3995(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1178(
    __location: *mut __tree_node_i32_void_ptr,
    __args: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
    __args_3: i32,
) -> *mut __tree_node_i32_void_ptr {
    __tree_node_i32_void_ptr::ctor_331e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f0d8(
    __location: *mut __tree_node_i64_void_ptr,
    __args: allocator___tree_node_i64_void_ptr,
    __args_3: i64,
) -> *mut __tree_node_i64_void_ptr {
    __tree_node_i64_void_ptr::ctor_191d(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_05ed(
    __location: *mut __tree_node_isize_void_ptr,
    __args: allocator___tree_node_isize_void_ptr,
    __args_3: isize,
) -> *mut __tree_node_isize_void_ptr {
    __tree_node_isize_void_ptr::ctor_e160(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1ed5(
    __location: *mut __tree_node_isize_void_ptr,
    __args: allocator___tree_node_isize_void_ptr,
    __args_3: isize,
) -> *mut __tree_node_isize_void_ptr {
    __tree_node_isize_void_ptr::ctor_b3c0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_23b5(
    __location: *mut __tree_node_RuneRange_void_ptr,
    __args: allocator___tree_node_RuneRange_void_ptr,
    __args_3: RuneRange,
) -> *mut __tree_node_RuneRange_void_ptr {
    __tree_node_RuneRange_void_ptr::ctor_a9c1(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_13cb(
    __location: *mut __tree_node_RuneRange_void_ptr,
    __args: allocator___tree_node_RuneRange_void_ptr,
    __args_3: RuneRange,
) -> *mut __tree_node_RuneRange_void_ptr {
    __tree_node_RuneRange_void_ptr::ctor_412e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a863___tree_node_i16_void_ptr_ptr(
    __location: *mut __tree_node_i16_void_ptr,
    __args: allocator___tree_node_i16_void_ptr,
    __args_3: i16,
) -> *mut __tree_node_i16_void_ptr {
    __tree_node_i16_void_ptr::ctor_6c59(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_6999(
    __location: *mut __tree_node_i8_void_ptr,
    __args: allocator___tree_node_i8_void_ptr,
    __args_3: i8,
) -> *mut __tree_node_i8_void_ptr {
    __tree_node_i8_void_ptr::ctor_2652(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e57f(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_43ca(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_aeff(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_361b(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a074(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_23da(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_2096(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: __Cr_tuple_i32_ref_2c637,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_9824(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_c05d(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: __Cr_tuple_i32_ref_42602,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_f4c9(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_0dc6(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_a2f0(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_0bf8(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_4fa5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d12c(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: *mut ZoneAllocator_5546,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_b089(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_27e2(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: *mut ZoneAllocator_5546,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    __tree_node___value_type_i32_i32_void_ptr::ctor_eeed(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a0d7(
    __location: *mut __tree_node___value_type_i32_string_void_ptr,
    __args: allocator_d23a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    __tree_node___value_type_i32_string_void_ptr::ctor_a9fb(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_87f1(
    __location: *mut __tree_node___value_type_i32_string_void_ptr,
    __args: allocator_d23a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    __tree_node___value_type_i32_string_void_ptr::ctor_6fbc(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_5f19(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: i32,
    __args_4: u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    __tree_node___value_type_i32_u32_void_ptr::ctor_9b0e(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_4fe9(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: pair_const_i32_u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    __tree_node___value_type_i32_u32_void_ptr::ctor_aca6(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2461(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: i32,
    __args_4: u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    __tree_node___value_type_i32_u32_void_ptr::ctor_24ac(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_e7d6(
    __location: *mut __tree_node_d46e,
    __args: allocator_e7c9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_d46e {
    __tree_node_d46e::ctor_1c6c(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_fedd(
    __location: *mut __tree_node_d46e,
    __args: allocator_e7c9,
    __args_3: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut __tree_node_d46e {
    __tree_node_d46e::ctor_5a41(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_cadd(
    __location: *mut __tree_node_24d6,
    __args: allocator_8295,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_24d6 {
    __tree_node_24d6::ctor_46be(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_32f9(
    __location: *mut __tree_node_caf4,
    __args: allocator_c204,
    __args_3: *mut pair_i32_Constant,
) -> *mut __tree_node_caf4 {
    __tree_node_caf4::ctor_413b(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7ec6(
    __location: *mut __tree_node_54d3,
    __args: allocator_0e9e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_54d3 {
    __tree_node_54d3::ctor_ac7e(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_2954(
    __location: *mut __tree_node_54d3,
    __args: allocator_0e9e,
    __args_3: pair_const_i32_Block_ptr,
) -> *mut __tree_node_54d3 {
    __tree_node_54d3::ctor_b372(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_6d8f(
    __location: *mut __tree_node_40e4,
    __args: allocator_856a,
    __args_3: *mut pair_string_Value,
) -> *mut __tree_node_40e4 {
    __tree_node_40e4::ctor_1372(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d4cd(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    __tree_node___value_type_string_i32_void_ptr::ctor_066d(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_bd0f(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *mut pair_const_string_i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    __tree_node___value_type_string_i32_void_ptr::ctor_ac4a(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c095(
    __location: *mut __tree_node_f348,
    __args: allocator_c820,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_f348 {
    __tree_node_f348::ctor_b98f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_8b1f(
    __location: *mut __tree_node_e372,
    __args: allocator_176d,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_e372 {
    __tree_node_e372::ctor_5d1a(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_b6ce(
    __location: *mut __tree_node_7ddf,
    __args: allocator_3e41,
    __args_3: *const string,
    __args_4: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut __tree_node_7ddf {
    __tree_node_7ddf::ctor_e61b(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_011e(
    __location: *mut __tree_node_8d84,
    __args: allocator_5891,
    __args_3: *mut string,
    __args_4: *mut Global_Module,
) -> *mut __tree_node_8d84 {
    __tree_node_8d84::ctor_e63b(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8301(
    __location: *mut __tree_node_977d,
    __args: allocator_f882,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_977d {
    __tree_node_977d::ctor_32b7(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_b9e7(
    __location: *mut __tree_node_977d,
    __args: allocator_f882,
    __args_3: *mut pair_const_string_CapturedOperation,
) -> *mut __tree_node_977d {
    __tree_node_977d::ctor_5f24(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_9303(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    __tree_node_c7d7::ctor_720f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_4851(
    __location: *mut __tree_node_ce73,
    __args: allocator_36cd,
    __args_3: *mut pair_string_CanonicalTypeIndex,
) -> *mut __tree_node_ce73 {
    __tree_node_ce73::ctor_18f9(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8915(
    __location: *mut __tree_node___value_type_u32_i32_void_ptr,
    __args: allocator_6c41,
    __args_3: pair_const_u32_i32,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    __tree_node___value_type_u32_i32_void_ptr::ctor_e3dc(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8154(
    __location: *mut __tree_node_fa79,
    __args: allocator_0769,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_e6c8d,
    __args_5: tuple,
) -> *mut __tree_node_fa79 {
    __tree_node_fa79::ctor_0f81(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_d335(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator_8435,
    __args_3: piecewise_construct_t,
    __args_4: tuple_usize_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    __tree_node___value_type_usize_bool_void_ptr::ctor_873d(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_e86d(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator_8435,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_usize_ref_70780,
    __args_5: tuple,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    __tree_node___value_type_usize_bool_void_ptr::ctor_89ce(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_a064(
    __location: *mut __tree_node_1750,
    __args: allocator_94d0,
    __args_3: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut __tree_node_1750 {
    __tree_node_1750::ctor_d9e5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_56bc(
    __location: *mut __tree_node_1750,
    __args: allocator_94d0,
    __args_3: usize,
    __args_4: *mut MoveOnlyType_usize,
) -> *mut __tree_node_1750 {
    __tree_node_1750::ctor_6dc5(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_32dc(
    __location: *mut __tree_node_b088,
    __args: allocator_88eb,
    __args_3: *mut pair_const_CrashKeyId_string,
) -> *mut __tree_node_b088 {
    __tree_node_b088::ctor_60db(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_75bc(
    __location: *mut __tree_node_dc66,
    __args: allocator_2c6d,
    __args_3: piecewise_construct_t,
    __args_4: tuple_UseCounterFeature_ref,
    __args_5: tuple,
) -> *mut __tree_node_dc66 {
    __tree_node_dc66::ctor_d5ac(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_9aac(
    __location: *mut __tree_node_1bd3,
    __args: allocator_ef4a,
    __args_3: pair_const_MachineRepresentation_i32,
) -> *mut __tree_node_1bd3 {
    __tree_node_1bd3::ctor_b704(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2f18(
    __location: *mut __tree_node_1bd3,
    __args: allocator_ef4a,
    __args_3: MachineRepresentation,
    __args_4: i32,
) -> *mut __tree_node_1bd3 {
    __tree_node_1bd3::ctor_e054(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_2d88(
    __location: *mut __tree_node_0594,
    __args: allocator_87bb,
    __args_3: piecewise_construct_t,
    __args_4: tuple_MachineRepresentation_ref,
    __args_5: tuple,
) -> *mut __tree_node_0594 {
    __tree_node_0594::ctor_2b08(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_9960(
    __location: *mut __tree_node_0594,
    __args: allocator_87bb,
    __args_3: MachineRepresentation,
    __args_4: *mut vector_AllocatedOperand,
) -> *mut __tree_node_0594 {
    __tree_node_0594::ctor_704d(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_86cb(
    __location: *mut __tree_node_5996,
    __args: allocator_6e99,
    __args_3: piecewise_construct_t,
    __args_4: tuple_MachineRepresentation_ref,
    __args_5: tuple,
) -> *mut __tree_node_5996 {
    __tree_node_5996::ctor_9615(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_7abd(
    __location: *mut __tree_node_5996,
    __args: allocator_6e99,
    __args_3: MachineRepresentation,
    __args_4: *mut vector_ConstantOperand,
) -> *mut __tree_node_5996 {
    __tree_node_5996::ctor_33c8(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_e52c(
    __location: *mut __tree_node_4573,
    __args: allocator_910e,
    __args_3: pair_998d,
) -> *mut __tree_node_4573 {
    __tree_node_4573::ctor_a62d(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_79f2(
    __location: *mut __tree_node___value_type_Key_Key_void_ptr,
    __args: allocator_0e19,
    __args_3: *const pair_const_Key_Key,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    __tree_node___value_type_Key_Key_void_ptr::ctor_ebc4(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_04d3(
    __location: *mut __tree_node___value_type_Key_Key_void_ptr,
    __args: allocator_0e19,
    __args_3: piecewise_construct_t,
    __args_4: tuple_Key_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    __tree_node___value_type_Key_Key_void_ptr::ctor_cf32(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_2f16(
    __location: *mut __tree_node_3c58,
    __args: allocator_e324,
    __args_3: *const pair_const_ShuffleKey_6bb4,
) -> *mut __tree_node_3c58 {
    __tree_node_3c58::ctor_a3e4(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bb83(
    __location: *mut __tree_node_3c58,
    __args: allocator_e324,
    __args_3: piecewise_construct_t,
    __args_4: tuple_ShuffleKey_ref,
    __args_5: tuple,
) -> *mut __tree_node_3c58 {
    __tree_node_3c58::ctor_e11e(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_031d(
    __location: *mut __tree_node_u8_void_ptr,
    __args: allocator___tree_node_u8_void_ptr,
    __args_3: u8,
) -> *mut __tree_node_u8_void_ptr {
    __tree_node_u8_void_ptr::ctor_f452(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1716(
    __location: *mut __tree_node_u32_void_ptr,
    __args: allocator___tree_node_u32_void_ptr,
    __args_3: u32,
) -> *mut __tree_node_u32_void_ptr {
    __tree_node_u32_void_ptr::ctor_caf4(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0962(
    __location: *mut __tree_node_u64_void_ptr,
    __args: allocator___tree_node_u64_void_ptr,
    __args_3: u64,
) -> *mut __tree_node_u64_void_ptr {
    __tree_node_u64_void_ptr::ctor_471e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_aca0(
    __location: *mut __tree_node_usize_void_ptr,
    __args: allocator___tree_node_usize_void_ptr,
    __args_3: usize,
) -> *mut __tree_node_usize_void_ptr {
    __tree_node_usize_void_ptr::ctor_0791(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b796(
    __location: *mut __tree_node_usize_void_ptr,
    __args: StrongRootAllocator___tree_node_usize_void_ptr,
    __args_3: usize,
) -> *mut __tree_node_usize_void_ptr {
    __tree_node_usize_void_ptr::ctor_2d96(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_470c(
    __location: *mut __tree_node_u16_void_ptr,
    __args: allocator___tree_node_u16_void_ptr,
    __args_3: u16,
) -> *mut __tree_node_u16_void_ptr {
    __tree_node_u16_void_ptr::ctor_b4c5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_6ce2(
    __location: *mut __tree_node_NormalPage_ptr_void_ptr,
    __args: allocator_b59d,
    __args_3: *mut NormalPage,
) -> *mut __tree_node_NormalPage_ptr_void_ptr {
    __tree_node_NormalPage_ptr_void_ptr::ctor_1711(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0ff5(
    __location: *mut __tree_node_PositionTableEntry_void_ptr,
    __args: allocator_b7cd,
    __args_3: PositionTableEntry,
) -> *mut __tree_node_PositionTableEntry_void_ptr {
    __tree_node_PositionTableEntry_void_ptr::ctor_b065(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4bb0(
    __location: *mut __tree_node_Tagged_Smi_void_ptr,
    __args: allocator___tree_node_Tagged_Smi_void_ptr,
    __args_3: Tagged_Smi,
) -> *mut __tree_node_Tagged_Smi_void_ptr {
    __tree_node_Tagged_Smi_void_ptr::ctor_45d1(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_da9a(
    __location: *mut __tree_node_InstructionOperand_void_ptr,
    __args: allocator_570f,
    __args_3: InstructionOperand,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    __tree_node_InstructionOperand_void_ptr::ctor_d4c5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_06e6___tree_node_Node_ptr_void_ptr_ptr(
    __location: *mut __tree_node_Node_ptr_void_ptr,
    __args: allocator___tree_node_Node_ptr_void_ptr,
    __args_3: *mut Node,
) -> *mut __tree_node_Node_ptr_void_ptr {
    __tree_node_Node_ptr_void_ptr::ctor_eca9(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7da0(
    __location: *mut __tree_node_OpIndex_void_ptr,
    __args: allocator___tree_node_OpIndex_void_ptr,
    __args_3: OpIndex,
) -> *mut __tree_node_OpIndex_void_ptr {
    __tree_node_OpIndex_void_ptr::ctor_f80c(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_5e15(
    __location: *mut crate::test_::unittests::copies::lib::__tree::__tree_node_Node_ptr_void_ptr,
    __args: crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
    __args_3: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut crate::test_::unittests::copies::lib::__tree::__tree_node_Node_ptr_void_ptr {
    crate::test_::unittests::copies::lib::__tree::__tree_node_Node_ptr_void_ptr::ctor_9562(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0cc8(
    __location: *mut __tree_node_void_ptr_void_ptr,
    __args: allocator___tree_node_void_ptr_void_ptr,
    __args_3: *mut rt::c_void,
) -> *mut __tree_node_void_ptr_void_ptr {
    __tree_node_void_ptr_void_ptr::ctor_c1b5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_5c10(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_0,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_CopyableAny_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_2ca7(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_CopyableAny(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_6fe2(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_1,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_1_CopyableAny_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_29fb(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_1,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_1_CopyableAny(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_b6fd(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_2,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_2_CopyableAny_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5e29(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_2,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_2_CopyableAny(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_9e8a(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_3,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_3_CopyableAny_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_8048(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_3,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    rt::new_at(__location, __union_1_0_CopyableAny_8e33::new_3_CopyableAny(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_01d7(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_0,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    rt::new_at(__location, __union_1_0_CopyableAny_6f70::new_CopyableAny_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_1e6c(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    rt::new_at(__location, __union_1_0_CopyableAny_6f70::new_CopyableAny(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0a82(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_1,
    __args_3: *const tuple_list_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e53a(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_list_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_1_tuple_list_CopyableAny(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_071a(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_2,
    __args_3: *const tuple_list_tuple_string_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_2_ff77(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7a98(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    __union_1_0_CopyableAny_6f70::ctor_2_4ed5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_14ce(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_a1c4 {
    rt::new_at(__location, __union_1_0_a1c4::new_ElementOfImplCorpusType_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_090e(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_a1c4 {
    rt::new_at(__location, __union_1_0_a1c4::new_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0e7f(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_1,
    __args_3: *const list_ff33,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_1_4442(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_559f(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_1_9ecf(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_dd2c(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_2,
    __args_3: *const list_tuple_i8,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_2_list_tuple_i8_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7677(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_2_list_tuple_i8(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_de58(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_3,
    __args_3: *const vector_u8,
) -> *mut __union_1_0_a1c4 {
    __union_1_0_a1c4::ctor_3_vector_u8_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_14c2(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_3,
    __args_3: *mut vector_u8,
) -> *mut __union_1_0_a1c4 {
    rt::new_at(__location, __union_1_0_a1c4::new_3_vector_u8(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_1317(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_19a5 {
    rt::new_at(__location, __union_1_0_19a5::new_ElementOfImplCorpusType_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c063(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_19a5 {
    rt::new_at(__location, __union_1_0_19a5::new_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ddd1(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_1,
    __args_3: *const list_ff33,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_1_9adb(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_5954(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_1_1798(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_138e(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_2,
    __args_3: *const list_tuple_i8,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_2_list_tuple_i8_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_05af(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_2_list_tuple_i8(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d3d5(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_3,
    __args_3: *const __Cr_vector_u16_afb8d,
) -> *mut __union_1_0_19a5 {
    __union_1_0_19a5::ctor_3_vector_u16_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0c61(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_3,
    __args_3: *mut __Cr_vector_u16_afb8d,
) -> *mut __union_1_0_19a5 {
    rt::new_at(__location, __union_1_0_19a5::new_3_vector_u16(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ee6b(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_monostate_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_8c77(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_in_place_index_t_0(__args))
}

#[inline]
pub unsafe fn construct_at_1359(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_monostate(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ad6f(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *const vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_54808(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c13f(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *mut vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_1_vector_Edge_ref_in_place_index_t_1_vector_Edge_ref_726_b5cb7(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ef7c(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *mut vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_1_vector_Edge(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a200(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: *const vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::__variant_detail_ctor_2_vector_ASTNode_ref_in_place_index_t_2_vector_ASTNode_ref_726_eb0db(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b7f2(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_2(__args))
}

#[inline]
pub unsafe fn construct_at_98cd(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: initializer_list_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    __union_1_0_monostate_959e::ctor_2_initializer_list_ASTNode_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_233e(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: *mut vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    rt::new_at(__location, __union_1_0_monostate_959e::new_2_vector_ASTNode(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_684b(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_monostate_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_18a3(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_monostate(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_33fb(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
    __args_3: usize,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_1_usize_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_da16(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_1(__args))
}

#[inline]
pub unsafe fn construct_at_de9d(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
    __args_3: usize,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_1_usize(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a35f(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
    __args_3: f64,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_2_f64_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f932(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
    __args_3: f64,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_2_f64(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a206(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_2(__args))
}

#[inline]
pub unsafe fn construct_at_d8d1(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
    __args_3: *const string,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3_string_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_111e(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_16e4(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
    __args_3: *mut string,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_3_string(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1570(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
    __args_3: *const vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    __union_1_0_monostate_3ca4::ctor_4_vector_IRObject_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_a75c(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_4(__args))
}

#[inline]
pub unsafe fn construct_at_a133(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
    __args_3: *mut vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    rt::new_at(__location, __union_1_0_monostate_3ca4::new_4_vector_IRObject(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f083(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_0,
    __args_3: *const tuple_4b37,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_812e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3045(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_4b37,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_e577(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_02f2(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_1,
    __args_3: *const tuple_a178,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_1_f544(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_c1b5(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_a178,
) -> *mut __union_1_0_88a5 {
    __union_1_0_88a5::ctor_1_e211(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_870a(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_2,
    __args_3: *const tuple_07ea,
) -> *mut __union_1_0_88a5 {
    rt::new_at(__location, __union_1_0_88a5::new_2_3718(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_dc9c(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_07ea,
) -> *mut __union_1_0_88a5 {
    rt::new_at(__location, __union_1_0_88a5::new_2_75f6(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_4f25(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_0,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_d5b5(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7aed(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_4a4f(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_454b(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_1,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_1_62e8(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_648b(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    __union_1_0_48b1::ctor_1_0878(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b26d(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_0,
    __args_3: *const FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __union_1_0_FunctionType_3b3d::ctor_FunctionType_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_d96d(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_0,
    __args_3: *mut FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    rt::new_at(__location, __union_1_0_FunctionType_3b3d::new_FunctionType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f72a(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_1,
    __args_3: *const StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    __union_1_0_FunctionType_3b3d::ctor_1_StructType_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7f04(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_1,
    __args_3: *mut StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    rt::new_at(__location, __union_1_0_FunctionType_3b3d::new_1_StructType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ba37(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_2,
    __args_3: *const ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    rt::new_at(__location, __union_1_0_FunctionType_3b3d::new_2_ArrayType_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c607(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_2,
    __args_3: *mut ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    rt::new_at(__location, __union_1_0_FunctionType_3b3d::new_2_ArrayType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_936a(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_0,
    __args_3: i8,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    rt::new_at(__location, __union_0_0_i8_ElementOfImplCorpusType::new_i8(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fdde(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    rt::new_at(__location, __union_0_0_i8_ElementOfImplCorpusType::new_1_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_2d62___union_0_0_47b5_ptr(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    rt::new_at(__location, __union_0_0_47b5::new_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7f38(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    rt::new_at(__location, __union_0_0_47b5::new_1_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3c1a(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_cefd,
) -> *mut __union_0_0_47b5 {
    rt::new_at(__location, __union_0_0_47b5::new_2_2194(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_9fa6(
    __location: *mut __union_0_0_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_ElementOfImplCorpusType_i32 {
    rt::new_at(__location, __union_0_0_ElementOfImplCorpusType_i32::new_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_abde(
    __location: *mut __union_0_0_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_1,
    __args_3: i32,
) -> *mut __union_0_0_ElementOfImplCorpusType_i32 {
    rt::new_at(__location, __union_0_0_ElementOfImplCorpusType_i32::new_1_i32(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_edc1(
    __location: *mut __union_0_0_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_ElementOfImplCorpusType_u32 {
    rt::new_at(__location, __union_0_0_ElementOfImplCorpusType_u32::new_ElementOfImplCorpusType(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_87c1(
    __location: *mut __union_0_0_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_1,
    __args_3: u32,
) -> *mut __union_0_0_ElementOfImplCorpusType_u32 {
    rt::new_at(__location, __union_0_0_ElementOfImplCorpusType_u32::new_1_u32(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_bb2e(
    __location: *mut __union_0_0_d626,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_8365,
) -> *mut __union_0_0_d626 {
    rt::new_at(__location, __union_0_0_d626::new_e434(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_68cc(
    __location: *mut __union_0_0_d626,
    __args: in_place_index_t_1,
    __args_3: tuple_tuple_ElementOfImplCorpusType,
) -> *mut __union_0_0_d626 {
    rt::new_at(__location, __union_0_0_d626::new_1_1b6e(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_eba2(
    __location: *mut __union_0_0_Flag_Flag,
    __args: in_place_index_t_0,
    __args_3: Flag,
) -> *mut __union_0_0_Flag_Flag {
    rt::new_at(__location, __union_0_0_Flag_Flag::new_Flag(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f654(
    __location: *mut __union_0_0_Flag_Flag,
    __args: in_place_index_t_1,
    __args_3: Flag,
) -> *mut __union_0_0_Flag_Flag {
    rt::new_at(__location, __union_0_0_Flag_Flag::new_1_Flag(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_538f(
    __location: *mut __union_0_0_GenericKind_u32,
    __args: in_place_index_t_0,
    __args_3: GenericKind,
) -> *mut __union_0_0_GenericKind_u32 {
    rt::new_at(__location, __union_0_0_GenericKind_u32::new_GenericKind_ref(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_array_i32_4_79e1(__location: *mut array_i32_4, __args: array_i32_4) -> *mut array_i32_4 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_array_u8_16_a590(__location: *mut array_u8_16, __args: array_u8_16) -> *mut array_u8_16 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_function_fn_b9de(
    __location: *mut __Cr_function_fn_61ee7,
    __args: *const __Cr_function_fn_61ee7,
) -> *mut __Cr_function_fn_61ee7 {
    rt::new_at(__location, __Cr_function_fn_61ee7::__Cr_new_function_fn_ref_c7ee5(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_af32(
    __location: *mut __Cr_function_fn_61ee7,
    __args: *mut __Cr_function_fn_61ee7,
) -> *mut __Cr_function_fn_61ee7 {
    rt::new_at(__location, __Cr_function_fn_61ee7::__Cr_new_function_fn_ref_f847d(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_8b32(
    __location: *mut __Cr_function_fn_cb320,
    __args: *const __Cr_function_fn_cb320,
) -> *mut __Cr_function_fn_cb320 {
    rt::new_at(__location, __Cr_function_fn_cb320::__Cr_new_function_fn_ref_ef8c2(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_8eb9(
    __location: *mut __Cr_function_fn_cb320,
    __args: *mut __Cr_function_fn_cb320,
) -> *mut __Cr_function_fn_cb320 {
    rt::new_at(__location, __Cr_function_fn_cb320::__Cr_new_function_fn_ref_9929d(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_f35b(
    __location: *mut __Cr_function_fn_53e4b,
    __args: *const __Cr_function_fn_53e4b,
) -> *mut __Cr_function_fn_53e4b {
    rt::new_at(__location, __Cr_function_fn_53e4b::__Cr_new_function_fn_ref_591e5(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_4852(
    __location: *mut __Cr_function_fn_53e4b,
    __args: *mut __Cr_function_fn_53e4b,
) -> *mut __Cr_function_fn_53e4b {
    rt::new_at(__location, __Cr_function_fn_53e4b::__Cr_new_function_fn_ref_2f61b(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_5c9a(
    __location: *mut __Cr_function_fn_c3274,
    __args: *const __Cr_function_fn_c3274,
) -> *mut __Cr_function_fn_c3274 {
    rt::new_at(__location, __Cr_function_fn_c3274::__Cr_new_function_fn_ref_8c59b(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_84a3(
    __location: *mut __Cr_function_fn_c3274,
    __args: *mut __Cr_function_fn_c3274,
) -> *mut __Cr_function_fn_c3274 {
    rt::new_at(__location, __Cr_function_fn_c3274::__Cr_new_function_fn_ref_27c9e(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_c5e8(
    __location: *mut __Cr_function_fn_d075e,
    __args: *const __Cr_function_fn_d075e,
) -> *mut __Cr_function_fn_d075e {
    rt::new_at(__location, __Cr_function_fn_d075e::__Cr_new_function_fn_ref_43fd7(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_6cf5(
    __location: *mut __Cr_function_fn_d075e,
    __args: *mut __Cr_function_fn_d075e,
) -> *mut __Cr_function_fn_d075e {
    rt::new_at(__location, __Cr_function_fn_d075e::__Cr_new_function_fn_ref_9eb40(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_93a3(
    __location: *mut __Cr_function_fn_44151,
    __args: *const __Cr_function_fn_44151,
) -> *mut __Cr_function_fn_44151 {
    rt::new_at(__location, __Cr_function_fn_44151::__Cr_new_function_fn_ref_467a4(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_db19(
    __location: *mut __Cr_function_fn_44151,
    __args: *mut __Cr_function_fn_44151,
) -> *mut __Cr_function_fn_44151 {
    rt::new_at(__location, __Cr_function_fn_44151::__Cr_new_function_fn_ref_e344b(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_5b76(
    __location: *mut __Cr_function_fn_2293d,
    __args: *const __Cr_function_fn_2293d,
) -> *mut __Cr_function_fn_2293d {
    rt::new_at(__location, __Cr_function_fn_2293d::__Cr_new_function_fn_ref_197c4(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_dd70(
    __location: *mut __Cr_function_fn_2293d,
    __args: *mut __Cr_function_fn_2293d,
) -> *mut __Cr_function_fn_2293d {
    rt::new_at(__location, __Cr_function_fn_2293d::__Cr_new_function_fn_ref_09c0d(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_5463(
    __location: *mut __Cr_function_fn_44904,
    __args: *const __Cr_function_fn_44904,
) -> *mut __Cr_function_fn_44904 {
    rt::new_at(__location, __Cr_function_fn_44904::__Cr_new_function_fn_ref_e5e46(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_1f93(
    __location: *mut __Cr_function_fn_44904,
    __args: *mut __Cr_function_fn_44904,
) -> *mut __Cr_function_fn_44904 {
    rt::new_at(__location, __Cr_function_fn_44904::__Cr_new_function_fn_ref_8e922(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_2221(
    __location: *mut __Cr_function_fn_8ea33,
    __args: *const __Cr_function_fn_8ea33,
) -> *mut __Cr_function_fn_8ea33 {
    rt::new_at(__location, __Cr_function_fn_8ea33::__Cr_new_function_fn_ref_583f0(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_3998(
    __location: *mut __Cr_function_fn_8ea33,
    __args: *mut __Cr_function_fn_8ea33,
) -> *mut __Cr_function_fn_8ea33 {
    rt::new_at(__location, __Cr_function_fn_8ea33::__Cr_new_function_fn_ref_fd365(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_7396(
    __location: *mut __Cr_function_fn_b0ec5,
    __args: *const __Cr_function_fn_b0ec5,
) -> *mut __Cr_function_fn_b0ec5 {
    rt::new_at(__location, __Cr_function_fn_b0ec5::__Cr_new_function_fn_ref_82ddd(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_e09d(
    __location: *mut __Cr_function_fn_b0ec5,
    __args: *mut __Cr_function_fn_b0ec5,
) -> *mut __Cr_function_fn_b0ec5 {
    rt::new_at(__location, __Cr_function_fn_b0ec5::__Cr_new_function_fn_ref_eb673(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_8b4a(
    __location: *mut __Cr_function_fn_6353b,
    __args: *const __Cr_function_fn_6353b,
) -> *mut __Cr_function_fn_6353b {
    rt::new_at(__location, __Cr_function_fn_6353b::__Cr_new_function_fn_ref_ce16b(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_5b50(
    __location: *mut __Cr_function_fn_6353b,
    __args: *mut __Cr_function_fn_6353b,
) -> *mut __Cr_function_fn_6353b {
    rt::new_at(__location, __Cr_function_fn_6353b::__Cr_new_function_fn_ref_710d2(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_b56b(
    __location: *mut __Cr_function_fn_3ce79,
    __args: *const __Cr_function_fn_3ce79,
) -> *mut __Cr_function_fn_3ce79 {
    rt::new_at(__location, __Cr_function_fn_3ce79::__Cr_new_function_fn_ref_3938f(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_e901(
    __location: *mut __Cr_function_fn_3ce79,
    __args: *mut __Cr_function_fn_3ce79,
) -> *mut __Cr_function_fn_3ce79 {
    rt::new_at(__location, __Cr_function_fn_3ce79::__Cr_new_function_fn_ref_d9832(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_f601(
    __location: *mut __Cr_function_fn_46dd3,
    __args: *const __Cr_function_fn_46dd3,
) -> *mut __Cr_function_fn_46dd3 {
    rt::new_at(__location, __Cr_function_fn_46dd3::__Cr_new_function_fn_ref_4b04b(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_eee4(
    __location: *mut __Cr_function_fn_46dd3,
    __args: *mut __Cr_function_fn_46dd3,
) -> *mut __Cr_function_fn_46dd3 {
    rt::new_at(__location, __Cr_function_fn_46dd3::__Cr_new_function_fn_ref_f63a8(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_1740(
    __location: *mut __Cr_function_fn_cff63,
    __args: *const __Cr_function_fn_cff63,
) -> *mut __Cr_function_fn_cff63 {
    rt::new_at(__location, __Cr_function_fn_cff63::__Cr_new_function_fn_ref_e6c7c(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_6838(
    __location: *mut __Cr_function_fn_cff63,
    __args: *mut __Cr_function_fn_cff63,
) -> *mut __Cr_function_fn_cff63 {
    rt::new_at(__location, __Cr_function_fn_cff63::__Cr_new_function_fn_ref_362ad(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_0080(
    __location: *mut __Cr_function_fn_af6cc,
    __args: *const __Cr_function_fn_af6cc,
) -> *mut __Cr_function_fn_af6cc {
    rt::new_at(__location, __Cr_function_fn_af6cc::__Cr_new_function_fn_ref_428ee(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_b423(
    __location: *mut __Cr_function_fn_af6cc,
    __args: *mut __Cr_function_fn_af6cc,
) -> *mut __Cr_function_fn_af6cc {
    rt::new_at(__location, __Cr_function_fn_af6cc::__Cr_new_function_fn_ref_93265(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_9602(
    __location: *mut __Cr_function_fn_12625,
    __args: *const __Cr_function_fn_12625,
) -> *mut __Cr_function_fn_12625 {
    rt::new_at(__location, __Cr_function_fn_12625::__Cr_new_function_fn_ref_7fd05(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_c1d4(
    __location: *mut __Cr_function_fn_12625,
    __args: *mut __Cr_function_fn_12625,
) -> *mut __Cr_function_fn_12625 {
    rt::new_at(__location, __Cr_function_fn_12625::__Cr_new_function_fn_ref_06fe5(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_fd00(
    __location: *mut __Cr_function_fn_bb03d,
    __args: *const __Cr_function_fn_bb03d,
) -> *mut __Cr_function_fn_bb03d {
    rt::new_at(__location, __Cr_function_fn_bb03d::__Cr_new_function_fn_ref_535c6(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_bba6(
    __location: *mut __Cr_function_fn_bb03d,
    __args: *mut __Cr_function_fn_bb03d,
) -> *mut __Cr_function_fn_bb03d {
    rt::new_at(__location, __Cr_function_fn_bb03d::__Cr_new_function_fn_ref_cdc12(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_a607(
    __location: *mut __Cr_function_fn_a9089,
    __args: *const __Cr_function_fn_a9089,
) -> *mut __Cr_function_fn_a9089 {
    rt::new_at(__location, __Cr_function_fn_a9089::__Cr_new_function_fn_ref_3f55d(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_0441(
    __location: *mut __Cr_function_fn_a9089,
    __args: *mut __Cr_function_fn_a9089,
) -> *mut __Cr_function_fn_a9089 {
    rt::new_at(__location, __Cr_function_fn_a9089::__Cr_new_function_fn_ref_c8e3b(__args))
}

#[inline]
pub unsafe fn construct_at_list_CopyableAny_f857(
    __location: *mut list_CopyableAny,
    __args: *const list_CopyableAny,
) -> *mut list_CopyableAny {
    list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_33a0b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_CopyableAny_cb15(
    __location: *mut list_CopyableAny,
    __args: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    list_CopyableAny::__Cr_ctor_list_CopyableAny_ref_fe780(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_87d9(
    __location: *mut list_ElementOfImplCorpusType,
    __args: *const list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    list_ElementOfImplCorpusType::__Cr_ctor_list_ElementOfImplCorpusType_ref_cfc24(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ecec(
    __location: *mut list_ElementOfImplCorpusType,
    __args: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    list_ElementOfImplCorpusType::__Cr_ctor_list_ElementOfImplCorpusType_ref_2beb8(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_i32_5440(__location: *mut list_i32, __args: *const list_i32) -> *mut list_i32 {
    list_i32::__Cr_ctor_list_i32_ref_4abde(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_i32_list_i32_list_i32_ptr(
    __location: *mut list_i32,
    __args: *mut list_i32,
) -> *mut list_i32 {
    list_i32::__Cr_ctor_list_i32_ref_22e27(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_tuple_i8_92f2(
    __location: *mut list_tuple_i8,
    __args: *const list_tuple_i8,
) -> *mut list_tuple_i8 {
    list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_58866(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_list_tuple_i8_68b0(
    __location: *mut list_tuple_i8,
    __args: *mut list_tuple_i8,
) -> *mut list_tuple_i8 {
    list_tuple_i8::__Cr_ctor_list_tuple_i8_ref_54be9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_12bb(__location: *mut list_db77, __args: *const list_db77) -> *mut list_db77 {
    list_db77::__Cr_ctor_list_db77_ref_e0488(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e81a(__location: *mut list_db77, __args: *mut list_db77) -> *mut list_db77 {
    list_db77::__Cr_ctor_list_db77_ref_c4255(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7b36(
    __location: *mut list_tuple_ElementOfImplCorpusType_u8,
    __args: *const list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_bb26b(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_fa35(
    __location: *mut list_tuple_ElementOfImplCorpusType_u8,
    __args: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    list_tuple_ElementOfImplCorpusType_u8::__Cr_ctor_list_tuple_ElementOfImplCorpusType_u8_ref_82c25(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1cd2(__location: *mut list_6dd3, __args: *const list_6dd3) -> *mut list_6dd3 {
    list_6dd3::__Cr_ctor_list_6dd3_ref_800f4(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_cc91(__location: *mut list_6dd3, __args: *mut list_6dd3) -> *mut list_6dd3 {
    list_6dd3::__Cr_ctor_list_6dd3_ref_861d8(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b76d(
    __location: *mut list_tuple_string_CopyableAny,
    __args: *const list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    list_tuple_string_CopyableAny::__Cr_ctor_list_tuple_string_CopyableAny_ref_782c7(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1803(
    __location: *mut list_tuple_string_CopyableAny,
    __args: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    list_tuple_string_CopyableAny::__Cr_ctor_list_tuple_string_CopyableAny_ref_fa7bd(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5749(__location: *mut list_ff33, __args: *const list_ff33) -> *mut list_ff33 {
    list_ff33::__Cr_ctor_list_ff33_ref_fee77(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_491d(__location: *mut list_ff33, __args: *mut list_ff33) -> *mut list_ff33 {
    list_ff33::__Cr_ctor_list_ff33_ref_f9551(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3c85(__location: *mut list_98dd, __args: *const list_98dd) -> *mut list_98dd {
    list_98dd::__Cr_ctor_list_98dd_ref_7b8ef(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_250e(__location: *mut list_98dd, __args: *mut list_98dd) -> *mut list_98dd {
    list_98dd::__Cr_ctor_list_98dd_ref_4934a(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ddac(__location: *mut list_c7b7, __args: *const list_c7b7) -> *mut list_c7b7 {
    list_c7b7::__Cr_ctor_list_c7b7_ref_a92b5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f40a(__location: *mut list_c7b7, __args: *mut list_c7b7) -> *mut list_c7b7 {
    list_c7b7::__Cr_ctor_list_c7b7_ref_1a2f9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_435b(__location: *mut list_c801, __args: *const list_c801) -> *mut list_c801 {
    list_c801::__Cr_ctor_list_c801_ref_da124(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_13fe(__location: *mut list_c801, __args: *mut list_c801) -> *mut list_c801 {
    list_c801::__Cr_ctor_list_c801_ref_cb34c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_88c3(
    __location: *mut list_tuple_u8_ElementOfImplCorpusType,
    __args: *const list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_fd1b6(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_953e(
    __location: *mut list_tuple_u8_ElementOfImplCorpusType,
    __args: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    list_tuple_u8_ElementOfImplCorpusType::__Cr_ctor_list_tuple_u8_ElementOfImplCorpusType_ref_9d864(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0d2f(__location: *mut list_24c3, __args: *const list_24c3) -> *mut list_24c3 {
    list_24c3::__Cr_ctor_list_24c3_ref_889f8(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c3b1(__location: *mut list_24c3, __args: *mut list_24c3) -> *mut list_24c3 {
    list_24c3::__Cr_ctor_list_24c3_ref_6e85b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_map_i32_i32_map_i32_i32_ptr(__location: *mut map_i32_i32) -> *mut map_i32_i32 {
    map_i32_i32::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_map_i32_i32_9a97(
    __location: *mut map_i32_i32,
    __args: *mut map_i32_i32,
) -> *mut map_i32_i32 {
    map_i32_i32::ctor_map_i32_i32_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_optional_ASTNode_dd0f(
    __location: *mut optional_ASTNode,
    __args: *mut optional_ASTNode,
) -> *mut optional_ASTNode {
    optional_ASTNode::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_optional_i32_optional_i32_ptr(__location: *mut optional_i32) -> *mut optional_i32 {
    rt::new_at(__location, optional_i32::__Cr_new_c1160())
}

#[inline]
pub unsafe fn construct_at_c13d(
    __location: *mut pair_FastTypeIdType_fn,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) -> *mut pair_FastTypeIdType_fn {
    rt::new_at(__location, pair_FastTypeIdType_fn::new_FastTypeIdType_ref_fn_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_92bd(
    __location: *mut pair_FastTypeIdType_fn,
    __args: pair_FastTypeIdType_fn,
) -> *mut pair_FastTypeIdType_fn {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_64da(
    __location: *mut pair_const_FastTypeIdType_fn,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) -> *mut pair_const_FastTypeIdType_fn {
    rt::new_at(__location, pair_const_FastTypeIdType_fn::new_FastTypeIdType_ref_fn_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_361b(
    __location: *mut pair_const_FastTypeIdType_fn,
    __args: pair_const_FastTypeIdType_fn,
) -> *mut pair_const_FastTypeIdType_fn {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_782c(
    __location: *mut pair_const_i8_ptr_const_i8_ptr,
    __args: pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_32e7(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, pair_const_i32_i32::new_e8ba(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_6c26(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_6aac(
    __location: *mut pair_const_i32_i32,
    __args: pair_const_i32_i32,
) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3529(__location: *mut pair_const_i32_i32, __args: pair_i32_i32) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, pair_const_i32_i32::new_i32_i32_0(__args))
}

#[inline]
pub unsafe fn construct_at_5c67(
    __location: *mut pair_const_i32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: __Cr_tuple_i32_ref_2c637,
) -> *mut pair_const_i32_i32 {
    rt::new_at(
        __location,
        pair_const_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_03ee2(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_1040(
    __location: *mut pair_const_i32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: __Cr_tuple_i32_ref_42602,
) -> *mut pair_const_i32_i32 {
    rt::new_at(
        __location,
        pair_const_i32_i32::__Cr_new_i32_ref_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_i32_r_1a495(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_7d35(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_2ad31(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7f21(
    __location: *mut pair_const_i32_i32,
    __args: pair_const_i32_i32,
) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_4766(__location: *mut pair_const_i32_i32, __args: pair_i32_i32) -> *mut pair_const_i32_i32 {
    rt::new_at(__location, pair_const_i32_i32::new_i32_i32_0_185(__args))
}

#[inline]
pub unsafe fn construct_at_5917(
    __location: *mut pair_const_i32_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_string {
    pair_const_i32_string::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_77d69(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_acd7(
    __location: *mut pair_const_i32_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_string {
    pair_const_i32_string::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_05256(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d123(
    __location: *mut pair_const_i32_vector_ASTNode_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_vector_ASTNode_ptr {
    rt::new_at(__location, pair_const_i32_vector_ASTNode_ptr::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_8275(
    __location: *mut pair_const_i32_vector_ASTNode_ptr,
    __args: *mut pair_const_i32_vector_ASTNode_ptr,
) -> *mut pair_const_i32_vector_ASTNode_ptr {
    rt::new_at(__location, pair_const_i32_vector_ASTNode_ptr::new(__args))
}

#[inline]
pub unsafe fn construct_at_0efa(
    __location: *mut pair_const_i32_u32,
    __args: i32,
    __args_3: u32,
) -> *mut pair_const_i32_u32 {
    rt::new_at(__location, pair_const_i32_u32::new_967c(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0ea4(
    __location: *mut pair_const_i32_u32,
    __args: pair_const_i32_u32,
) -> *mut pair_const_i32_u32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_4aa4(
    __location: *mut pair_const_i32_u32,
    __args: i32,
    __args_3: u32,
) -> *mut pair_const_i32_u32 {
    rt::new_at(__location, pair_const_i32_u32::new_i32_ref_u32_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f3c9(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    rt::new_at(__location, pair_const_i32_MoveOnlyType_i32::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_5e20(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    pair_const_i32_MoveOnlyType_i32::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_85c6(
    __location: *mut pair_const_i32_MutablePage_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_MutablePage_ptr {
    rt::new_at(__location, pair_const_i32_MutablePage_ptr::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_2903(
    __location: *mut pair_const_i32_Constant,
    __args: *mut pair_i32_Constant,
) -> *mut pair_const_i32_Constant {
    rt::new_at(__location, pair_const_i32_Constant::new_i32_Constant_0(__args))
}

#[inline]
pub unsafe fn construct_at_da95(
    __location: *mut pair_const_i32_Block_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_Block_ptr {
    rt::new_at(__location, pair_const_i32_Block_ptr::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_0787(
    __location: *mut pair_const_i32_Block_ptr,
    __args: pair_const_i32_Block_ptr,
) -> *mut pair_const_i32_Block_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b974(
    __location: *mut pair_const_i32_String16,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_String16 {
    pair_const_i32_String16::__Cr_ctor_i32_ref_piecewise_construct_t_tuple_i32_ref_tuple_213_0e203(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6161(
    __location: *mut pair_const_string_Value,
    __args: *mut pair_string_Value,
) -> *mut pair_const_string_Value {
    pair_const_string_Value::ctor_string_Value_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4f63(
    __location: *mut pair_const_string_bool,
    __args: *mut pair_i8_ptr_bool,
) -> *mut pair_const_string_bool {
    pair_const_string_bool::ctor_i8_ptr_bool_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_03a9(
    __location: *mut pair_const_string_i32,
    __args: *mut pair_const_string_i32,
) -> *mut pair_const_string_i32 {
    pair_const_string_i32::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0dcb(
    __location: *mut pair_const_string_pair_fn_fn,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple_fn_ref_fn_ref,
) -> *mut pair_const_string_pair_fn_fn {
    pair_const_string_pair_fn_fn::ctor_string_ref_fn_ref_fn_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_06e6(
    __location: *mut pair_const_string_pair_fn_fn,
    __args: *mut pair_const_string_pair_fn_fn,
) -> *mut pair_const_string_pair_fn_fn {
    pair_const_string_pair_fn_fn::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1365(
    __location: *mut pair_const_string_f1fd,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_const_string_f1fd {
    pair_const_string_f1fd::ctor_string_view_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9225(
    __location: *mut pair_const_string_f1fd,
    __args: *mut pair_const_string_f1fd,
) -> *mut pair_const_string_f1fd {
    pair_const_string_f1fd::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_924d(
    __location: *mut pair_const_string_9b1d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_9b1d {
    pair_const_string_9b1d::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_0262(
    __location: *mut pair_const_string_unique_ptr_Entry,
    __args: *const i8,
    __args_3: *mut *mut rt::c_void,
) -> *mut pair_const_string_unique_ptr_Entry {
    pair_const_string_unique_ptr_Entry::ctor_i8_ptr_ref_mutrtcvoid_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_068c(
    __location: *mut pair_const_string_5cdf,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_5cdf {
    pair_const_string_5cdf::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_4a30(
    __location: *mut pair_const_string_usize,
    __args: *mut string,
    __args_3: *mut usize,
) -> *mut pair_const_string_usize {
    pair_const_string_usize::ctor_string_usize_0_string_ref(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_0a0d(
    __location: *mut pair_const_string_ExportSnapshot,
    __args: *const string,
    __args_3: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut pair_const_string_ExportSnapshot {
    pair_const_string_ExportSnapshot::ctor_string_ref_ExportSnapshot_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8b0c(
    __location: *mut pair_const_string_Global_Module,
    __args: *mut string,
    __args_3: *mut Global_Module,
) -> *mut pair_const_string_Global_Module {
    pair_const_string_Global_Module::ctor_string_ref_Global_Module_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2ef2(
    __location: *mut pair_const_string_CapturedOperation,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CapturedOperation {
    pair_const_string_CapturedOperation::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_cd26(
    __location: *mut pair_const_string_CapturedOperation,
    __args: *mut pair_const_string_CapturedOperation,
) -> *mut pair_const_string_CapturedOperation {
    pair_const_string_CapturedOperation::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_41d1(
    __location: *mut pair_const_string_CachedKey,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CachedKey {
    pair_const_string_CachedKey::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_05a7_pair_const_string_JsonValue_ptr(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7e249(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c894(
    __location: *mut pair_const_string_CanonicalTypeIndex,
    __args: *mut pair_string_CanonicalTypeIndex,
) -> *mut pair_const_string_CanonicalTypeIndex {
    pair_const_string_CanonicalTypeIndex::ctor_string_CanonicalTypeIndex_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d353(
    __location: *mut pair_const_u32_i32,
    __args: pair_const_u32_i32,
) -> *mut pair_const_u32_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5289(
    __location: *mut pair_const_u32_BranchHintMap,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_e6c8d,
    __args_4: tuple,
) -> *mut pair_const_u32_BranchHintMap {
    rt::new_at(__location, pair_const_u32_BranchHintMap::new_u32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_dd63(
    __location: *mut pair_const_u32_CompilationPriority,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_e6c8d,
    __args_4: tuple,
) -> *mut pair_const_u32_CompilationPriority {
    rt::new_at(__location, pair_const_u32_CompilationPriority::new_u32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_91fb(
    __location: *mut pair_const_usize_bool,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_bool {
    rt::new_at(
        __location,
        pair_const_usize_bool::__Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_b57f1(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_5929(
    __location: *mut pair_const_usize_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_bool {
    rt::new_at(
        __location,
        pair_const_usize_bool::__Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_961d8(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_b7db(
    __location: *mut pair_const_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_const_usize_i32 {
    rt::new_at(__location, pair_const_usize_i32::new_usize_ref_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ce16(
    __location: *mut pair_const_usize_i32,
    __args: pair_const_usize_i32,
) -> *mut pair_const_usize_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_fd91(
    __location: *mut pair_const_usize_string,
    __args: *mut pair_const_usize_string,
) -> *mut pair_const_usize_string {
    pair_const_usize_string::__Cr_ctor_pair_const_usize_string_ref_7b46f(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ff44(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    pair_const_usize_MoveOnlyType_usize::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_91ca(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: usize,
    __args_3: *mut MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    pair_const_usize_MoveOnlyType_usize::ctor_usize_ref_MoveOnlyType_usize_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4cbc(
    __location: *mut pair_const_CrashKeyId_string,
    __args: *mut pair_const_CrashKeyId_string,
) -> *mut pair_const_CrashKeyId_string {
    pair_const_CrashKeyId_string::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ea46(
    __location: *mut pair_const_UseCounterFeature_i32,
    __args: pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8343(
    __location: *mut pair_const_UseCounterFeature_i32,
    __args: piecewise_construct_t,
    __args_3: tuple_UseCounterFeature_ref,
    __args_4: tuple,
) -> *mut pair_const_UseCounterFeature_i32 {
    rt::new_at(__location, pair_const_UseCounterFeature_i32::new_UseCounterFeature_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_d5f3(
    __location: *mut pair_7fba,
    __args: SnapshotScopeId,
    __args_3: *mut SnapshotSourceScopeData,
) -> *mut pair_7fba {
    rt::new_at(__location, pair_7fba::new_9605(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c74c(__location: *mut pair_7fba, __args: pair_7fba) -> *mut pair_7fba {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_aaf4(
    __location: *mut pair_const_MachineRepresentation_i32,
    __args: pair_const_MachineRepresentation_i32,
) -> *mut pair_const_MachineRepresentation_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9d5e(
    __location: *mut pair_const_MachineRepresentation_i32,
    __args: MachineRepresentation,
    __args_3: i32,
) -> *mut pair_const_MachineRepresentation_i32 {
    rt::new_at(__location, pair_const_MachineRepresentation_i32::new_MachineRepresentation_i32_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_e7d8(
    __location: *mut pair_362a,
    __args: piecewise_construct_t,
    __args_3: tuple_MachineRepresentation_ref,
    __args_4: tuple,
) -> *mut pair_362a {
    rt::new_at(__location, pair_362a::new_MachineRepresentation_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_307e(
    __location: *mut pair_362a,
    __args: MachineRepresentation,
    __args_3: *mut vector_AllocatedOperand,
) -> *mut pair_362a {
    rt::new_at(__location, pair_362a::new_26e5(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3b39(
    __location: *mut pair_0841,
    __args: piecewise_construct_t,
    __args_3: tuple_MachineRepresentation_ref,
    __args_4: tuple,
) -> *mut pair_0841 {
    rt::new_at(__location, pair_0841::new_MachineRepresentation_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_79fc(
    __location: *mut pair_0841,
    __args: MachineRepresentation,
    __args_3: *mut vector_ConstantOperand,
) -> *mut pair_0841 {
    rt::new_at(__location, pair_0841::new_6253(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f1d1(
    __location: *mut pair_const_Type_i32,
    __args: piecewise_construct_t,
    __args_3: tuple_Type_ref,
    __args_4: tuple,
) -> *mut pair_const_Type_i32 {
    rt::new_at(__location, pair_const_Type_i32::new_Type_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_df98(__location: *mut pair_ad1f, __args: pair_998d) -> *mut pair_ad1f {
    rt::new_at(__location, pair_ad1f::new_1083(__args))
}

#[inline]
pub unsafe fn construct_at_718f(
    __location: *mut pair_const_Key_Key,
    __args: *const pair_const_Key_Key,
) -> *mut pair_const_Key_Key {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_6e48(
    __location: *mut pair_const_Key_Key,
    __args: piecewise_construct_t,
    __args_3: tuple_Key_ref,
    __args_4: tuple,
) -> *mut pair_const_Key_Key {
    rt::new_at(__location, pair_const_Key_Key::new_Key_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_93f3(
    __location: *mut pair_const_ShuffleKey_6bb4,
    __args: *const pair_const_ShuffleKey_6bb4,
) -> *mut pair_const_ShuffleKey_6bb4 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_3f85(
    __location: *mut pair_const_ShuffleKey_6bb4,
    __args: piecewise_construct_t,
    __args_3: tuple_ShuffleKey_ref,
    __args_4: tuple,
) -> *mut pair_const_ShuffleKey_6bb4 {
    rt::new_at(__location, pair_const_ShuffleKey_6bb4::new_ShuffleKey_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_5db3(
    __location: *mut pair_HeapObjectHeader_ptr_bool,
    __args: *mut HeapObjectHeader,
    __args_3: bool,
) -> *mut pair_HeapObjectHeader_ptr_bool {
    rt::new_at(__location, pair_HeapObjectHeader_ptr_bool::new_HeapObjectHeader_ptr_ref_bool_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_pair_f64_usize_5f0c(
    __location: *mut pair_f64_usize,
    __args: pair_f64_usize,
) -> *mut pair_f64_usize {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_pair_f64_usize_1fa9(
    __location: *mut pair_f64_usize,
    __args: f64,
    __args_3: i32,
) -> *mut pair_f64_usize {
    rt::new_at(__location, pair_f64_usize::new_f64_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_pair_i32_i32_27ef(
    __location: *mut pair_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_i32_i32 {
    rt::new_at(__location, pair_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_90839(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a7a8(
    __location: *mut pair_i32_vector_ASTNode_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_i32_vector_ASTNode_ptr {
    rt::new_at(__location, pair_i32_vector_ASTNode_ptr::new_i32_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_175c(
    __location: *mut pair_i32_vector_ASTNode_ptr,
    __args: *mut pair_i32_vector_ASTNode_ptr,
) -> *mut pair_i32_vector_ASTNode_ptr {
    rt::new_at(__location, pair_i32_vector_ASTNode_ptr::new(__args))
}

#[inline]
pub unsafe fn construct_at_b51a(
    __location: *mut pair_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_State_ptr_i32 {
    rt::new_at(
        __location,
        pair_State_ptr_i32::__Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_f0720(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_5878(
    __location: *mut pair_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_State_ptr_i32 {
    rt::new_at(
        __location,
        pair_State_ptr_i32::__Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_63770(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_67be(
    __location: *mut pair_State_ptr_i32,
    __args: pair_State_ptr_i32,
) -> *mut pair_State_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8cb5(
    __location: *mut pair_const_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_const_State_ptr_i32 {
    rt::new_at(
        __location,
        pair_const_State_ptr_i32::__Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_96d8d(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_a25c(
    __location: *mut pair_const_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_const_State_ptr_i32 {
    rt::new_at(
        __location,
        pair_const_State_ptr_i32::__Cr_new_State_ptr_ref_i32_0_State_ptr_ref_i32_ref_155_c12bd(__args, __args_3),
    )
}

#[inline]
pub unsafe fn construct_at_c59b(
    __location: *mut pair_const_State_ptr_i32,
    __args: pair_const_State_ptr_i32,
) -> *mut pair_const_State_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_00ee(
    __location: *mut pair_Regexp_ptr_i32,
    __args: *mut Regexp,
    __args_3: i32,
) -> *mut pair_Regexp_ptr_i32 {
    rt::new_at(__location, pair_Regexp_ptr_i32::new_Regexp_ptr_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_6ee8(
    __location: *mut pair_Regexp_ptr_i32,
    __args: pair_Regexp_ptr_i32,
) -> *mut pair_Regexp_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_20f4(
    __location: *mut pair_const_Regexp_ptr_i32,
    __args: *mut Regexp,
    __args_3: i32,
) -> *mut pair_const_Regexp_ptr_i32 {
    rt::new_at(__location, pair_const_Regexp_ptr_i32::new_Regexp_ptr_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_475e(
    __location: *mut pair_const_Regexp_ptr_i32,
    __args: pair_const_Regexp_ptr_i32,
) -> *mut pair_const_Regexp_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f180(
    __location: *mut pair_span_const_u8_9d38,
    __args: *mut pair_span_const_u8_9d38,
) -> *mut pair_span_const_u8_9d38 {
    rt::new_at(__location, pair_span_const_u8_9d38::new(__args))
}

#[inline]
pub unsafe fn construct_at_7802(
    __location: *mut pair_string_Regexp_ptr,
    __args: *mut string,
    __args_3: *mut *mut Regexp,
) -> *mut pair_string_Regexp_ptr {
    pair_string_Regexp_ptr::ctor_string_Regexp_ptr_ref_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3df8(
    __location: *mut pair_string_pair_fn_fn,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple_fn_ref_fn_ref,
) -> *mut pair_string_pair_fn_fn {
    pair_string_pair_fn_fn::ctor_string_ref_fn_ref_fn_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6bb5(
    __location: *mut pair_string_pair_fn_fn,
    __args: *mut pair_string_pair_fn_fn,
) -> *mut pair_string_pair_fn_fn {
    pair_string_pair_fn_fn::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5c81(
    __location: *mut pair_string_string,
    __args: *const [i8; 5],
    __args_3: *const [i8; 5],
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_65eaf(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_63ba(
    __location: *mut pair_string_unique_ptr_MoveOnlyAny,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_string_unique_ptr_MoveOnlyAny {
    pair_string_unique_ptr_MoveOnlyAny::ctor_string_view_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_75e1(
    __location: *mut pair_string_unique_ptr_MoveOnlyAny,
    __args: *mut pair_string_unique_ptr_MoveOnlyAny,
) -> *mut pair_string_unique_ptr_MoveOnlyAny {
    pair_string_unique_ptr_MoveOnlyAny::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_55f3(
    __location: *mut pair_string_usize,
    __args: *const pair_string_usize,
) -> *mut pair_string_usize {
    pair_string_usize::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e23c(
    __location: *mut pair_string_ByteSize,
    __args: *const pair_string_ByteSize,
) -> *mut pair_string_ByteSize {
    pair_string_ByteSize::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5347(
    __location: *mut pair_unique_ptr_Task_TimeTicks,
    __args: *mut __Cr_unique_ptr_Task_abff1,
    __args_3: *mut TimeTicks,
) -> *mut pair_unique_ptr_Task_TimeTicks {
    rt::new_at(__location, pair_unique_ptr_Task_TimeTicks::new_unique_ptr_Task_TimeTicks_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0f6a(
    __location: *mut pair_vector_i32_vector_i32,
    __args: *const pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    pair_vector_i32_vector_i32::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c1af(__location: *mut pair_3bd7, __args: *const pair_3bd7) -> *mut pair_3bd7 {
    pair_3bd7::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_u32_string_f6f4(
    __location: *mut pair_u32_string,
    __args: u32,
    __args_3: *mut string,
) -> *mut pair_u32_string {
    pair_u32_string::ctor_u32_ref_string_ref_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_pair_usize_i32_f2db(
    __location: *mut pair_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_usize_i32 {
    rt::new_at(__location, pair_usize_i32::__Cr_new_usize_ref_i32_0_usize_ref_i32_ref_155_20c6d(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_pair_usize_i32_d0ed(
    __location: *mut pair_usize_i32,
    __args: pair_usize_i32,
) -> *mut pair_usize_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_pair_usize_i32_2628(
    __location: *mut pair_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_usize_i32 {
    rt::new_at(__location, pair_usize_i32::new_usize_i32_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_c5ce(
    __location: *mut pair_SnapshotScopeId_18ff,
    __args: SnapshotScopeId,
    __args_3: *mut SnapshotSourceScopeData,
) -> *mut pair_SnapshotScopeId_18ff {
    rt::new_at(__location, pair_SnapshotScopeId_18ff::new_58b6(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_fc2d(
    __location: *mut pair_SnapshotScopeId_18ff,
    __args: pair_SnapshotScopeId_18ff,
) -> *mut pair_SnapshotScopeId_18ff {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_96ee(
    __location: *mut pair_LocationOperand_LocationOperand,
    __args: LocationOperand,
    __args_3: LocationOperand,
) -> *mut pair_LocationOperand_LocationOperand {
    rt::new_at(__location, pair_LocationOperand_LocationOperand::new_00a6(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_47ff(
    __location: *mut pair_fn_const_void_ptr,
    __args: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    __args_3: *const rt::c_void,
) -> *mut pair_fn_const_void_ptr {
    rt::new_at(__location, pair_fn_const_void_ptr::new_fn_ref_void_ptr_ref_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_535f(
    __location: *mut shared_ptr_ExpectationBase,
    __args: shared_ptr_ExpectationBase,
) -> *mut shared_ptr_ExpectationBase {
    rt::new_at(__location, shared_ptr_ExpectationBase::new_shared_ptr_ExpectationBase_ref(__args))
}

#[inline]
pub unsafe fn construct_at_1a8d(
    __location: *mut __Cr_shared_ptr_TestInfo_32115,
    __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_32115 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_32115::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_0757(
    __location: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __args: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_48e9b::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_c4b7(
    __location: *mut __Cr_shared_ptr_TestInfo_a4087,
    __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_a4087::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_6f67(
    __location: *mut __Cr_shared_ptr_TestInfo_ace03,
    __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_ace03::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_9ea2(
    __location: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_e1c50::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_f054(
    __location: *mut __Cr_shared_ptr_TestInfo_e090a,
    __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e090a {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_e090a::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_644d(
    __location: *mut __Cr_shared_ptr_TestInfo_70141,
    __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_70141 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_70141::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_b0c7(
    __location: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_d1edd::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_e925(
    __location: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_dd7a5::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_da20(
    __location: *mut __Cr_shared_ptr_TestInfo_292c7,
    __args: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_292c7::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_6247(
    __location: *mut __Cr_shared_ptr_TestInfo_b1149,
    __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_b1149::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_7e42(
    __location: *mut __Cr_shared_ptr_TestInfo_58c94,
    __args: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_58c94::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_ece2(
    __location: *mut __Cr_shared_ptr_TestInfo_47978,
    __args: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_47978 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_47978::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_a5c9(
    __location: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __args: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_a4fb9::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_2953(
    __location: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __args: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_8fbc1::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_05a7(
    __location: *mut __Cr_shared_ptr_TestInfo_acf37,
    __args: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_acf37::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_eb1b(
    __location: *mut __Cr_shared_ptr_TestInfo_e733f,
    __args: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e733f {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_e733f::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_ee55(
    __location: *mut __Cr_shared_ptr_TestInfo_906d9,
    __args: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_906d9::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_cde7(
    __location: *mut __Cr_shared_ptr_TestInfo_36875,
    __args: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_36875 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_36875::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_9326(
    __location: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __args: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_ac99e::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_b024(
    __location: *mut __Cr_shared_ptr_TestInfo_d00de,
    __args: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_d00de {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_d00de::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_79bd(
    __location: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __args: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_03b8b::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_6f10(
    __location: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __args: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_f29e3::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_66dd(
    __location: *mut __Cr_shared_ptr_TestInfo_01db1,
    __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_01db1::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_e5c4(
    __location: *mut __Cr_shared_ptr_TestInfo_26190,
    __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_26190 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_26190::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_67b4(
    __location: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __args: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_99cfa::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_6c4e(
    __location: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __args: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_9a36f::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_9f52(
    __location: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __args: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_89a4d::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_7d79(
    __location: *mut __Cr_shared_ptr_TestInfo_22a01,
    __args: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_22a01::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_c537(
    __location: *mut __Cr_shared_ptr_TestInfo_b693c,
    __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_b693c {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_b693c::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_f916(
    __location: *mut __Cr_shared_ptr_TestInfo_42626,
    __args: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_42626 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_42626::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_8cc5(
    __location: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_4a05c::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_9210(
    __location: *mut __Cr_shared_ptr_TestInfo_012c5,
    __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
    rt::new_at(__location, __Cr_shared_ptr_TestInfo_012c5::new_TestInfo_0(__args))
}

#[inline]
pub unsafe fn construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *mut i8) -> *mut string {
    string::ctor_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_i8_array_ref_string_ptr(
    __location: *mut string,
    __args: *const [i8; 12],
) -> *mut string {
    string::ctor_0(__location, __args as *const i8, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_string_view_517b(__location: *mut string_view, __args: *const string) -> *mut string_view {
    rt::new_at(__location, string::to_string_view(__args))
}

#[inline]
pub unsafe fn construct_at_string_view_ae7d(
    __location: *mut string_view,
    __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
) -> *mut string_view {
    rt::new_at(__location, __args.to_string_view())
}

#[inline]
pub unsafe fn construct_at_string_view_string_view_ptr(__location: *mut string_view) -> *mut string_view {
    rt::new_at(__location, string_view::__Cr_new_41bb1())
}

#[inline]
pub unsafe fn construct_at_tuple_bool_bool_d85f(
    __location: *mut tuple_bool_bool,
    __args: bool,
    __args_3: bool,
) -> *mut tuple_bool_bool {
    rt::new_at(__location, tuple_bool_bool::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_tuple_bool_0034(__location: *mut tuple_bool, __args: tuple_bool) -> *mut tuple_bool {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_bool_3bdc(__location: *mut tuple_bool, __args: tuple_bool) -> *mut tuple_bool {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_i8_6b81(__location: *mut tuple_i8, __args: tuple_i8) -> *mut tuple_i8 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_i8_tuple_i8_tuple_i8_ptr(
    __location: *mut tuple_i8,
    __args: tuple_i8,
) -> *mut tuple_i8 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_dc5b(
    __location: *mut tuple_const_i8_ptr_i32,
    __args: tuple_const_i8_ptr_i32,
) -> *mut tuple_const_i8_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_f64_a197(__location: *mut tuple_f64, __args: tuple_f64) -> *mut tuple_f64 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_f64_9172(__location: *mut tuple_f64, __args: tuple_f64) -> *mut tuple_f64 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e5bc(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *const tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    rt::new_at(__location, tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_f57c7(__args))
}

#[inline]
pub unsafe fn construct_at_99bb(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    rt::new_at(__location, tuple_CopyableAny_7dda::__Cr_new_tuple_CopyableAny_7dda_ref_2e1f2(__args))
}

#[inline]
pub unsafe fn construct_at_c90a(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *const tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    rt::new_at(__location, tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_00fcb(__args))
}

#[inline]
pub unsafe fn construct_at_06fd(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    rt::new_at(__location, tuple_CopyableAny_aefe::__Cr_new_tuple_CopyableAny_aefe_ref_adc4c(__args))
}

#[inline]
pub unsafe fn construct_at_4b6b(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *const tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    rt::new_at(__location, tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_02ceb(__args))
}

#[inline]
pub unsafe fn construct_at_a821(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    rt::new_at(__location, tuple_CopyableAny_CopyableAny::__Cr_new_tuple_CopyableAny_CopyableAny_ref_93e4a(__args))
}

#[inline]
pub unsafe fn construct_at_fcdd(
    __location: *mut tuple_CopyableAny,
    __args: *const tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    rt::new_at(__location, tuple_CopyableAny::__Cr_new_tuple_CopyableAny_ref_f755c(__args))
}

#[inline]
pub unsafe fn construct_at_c44a(
    __location: *mut tuple_CopyableAny,
    __args: *mut tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    rt::new_at(__location, tuple_CopyableAny::__Cr_new_tuple_CopyableAny_ref_a8ca5(__args))
}

#[inline]
pub unsafe fn construct_at_3990(__location: *mut tuple_b38f, __args: *const tuple_b38f) -> *mut tuple_b38f {
    rt::new_at(__location, tuple_b38f::__Cr_new_tuple_b38f_ref_f6742(__args))
}

#[inline]
pub unsafe fn construct_at_7576(__location: *mut tuple_b38f, __args: *mut tuple_b38f) -> *mut tuple_b38f {
    rt::new_at(__location, tuple_b38f::__Cr_new_tuple_b38f_ref_cb8f9(__args))
}

#[inline]
pub unsafe fn construct_at_b6c8(__location: *mut tuple_1705, __args: *const tuple_1705) -> *mut tuple_1705 {
    rt::new_at(__location, tuple_1705::__Cr_new_tuple_1705_ref_6dc64(__args))
}

#[inline]
pub unsafe fn construct_at_acd3(__location: *mut tuple_1705, __args: *mut tuple_1705) -> *mut tuple_1705 {
    rt::new_at(__location, tuple_1705::__Cr_new_tuple_1705_ref_89fd7(__args))
}

#[inline]
pub unsafe fn construct_at_2a31(__location: *mut tuple_c20e, __args: *const tuple_c20e) -> *mut tuple_c20e {
    rt::new_at(__location, tuple_c20e::__Cr_new_tuple_c20e_ref_b4dfc(__args))
}

#[inline]
pub unsafe fn construct_at_f438(__location: *mut tuple_c20e, __args: *mut tuple_c20e) -> *mut tuple_c20e {
    rt::new_at(__location, tuple_c20e::__Cr_new_tuple_c20e_ref_03fe5(__args))
}

#[inline]
pub unsafe fn construct_at_a863(__location: *mut tuple_5abf, __args: *const tuple_5abf) -> *mut tuple_5abf {
    rt::new_at(__location, tuple_5abf::__Cr_new_tuple_5abf_ref_c892a(__args))
}

#[inline]
pub unsafe fn construct_at_4e61(__location: *mut tuple_5abf, __args: *mut tuple_5abf) -> *mut tuple_5abf {
    rt::new_at(__location, tuple_5abf::__Cr_new_tuple_5abf_ref_f77d4(__args))
}

#[inline]
pub unsafe fn construct_at_50e8(__location: *mut tuple_8723, __args: *const tuple_8723) -> *mut tuple_8723 {
    tuple_8723::__Cr_ctor_tuple_8723_ref_5f181(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5e53(__location: *mut tuple_8723, __args: *mut tuple_8723) -> *mut tuple_8723 {
    tuple_8723::__Cr_ctor_tuple_8723_ref_0bd1f(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7dad(__location: *mut tuple_59c5, __args: *const tuple_59c5) -> *mut tuple_59c5 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_2ceb(__location: *mut tuple_59c5, __args: *mut tuple_59c5) -> *mut tuple_59c5 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_ca9a(__location: *mut tuple_cefd, __args: *const tuple_cefd) -> *mut tuple_cefd {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_912d(__location: *mut tuple_cefd, __args: *mut tuple_cefd) -> *mut tuple_cefd {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_957b(__location: *mut tuple_225c, __args: *const tuple_225c) -> *mut tuple_225c {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_d11a(__location: *mut tuple_225c, __args: *mut tuple_225c) -> *mut tuple_225c {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_77c0(__location: *mut tuple_292b, __args: *const tuple_292b) -> *mut tuple_292b {
    rt::new_at(__location, tuple_292b::__Cr_new_tuple_292b_ref_0da78(__args))
}

#[inline]
pub unsafe fn construct_at_5857(__location: *mut tuple_292b, __args: *mut tuple_292b) -> *mut tuple_292b {
    rt::new_at(__location, tuple_292b::__Cr_new_tuple_292b_ref_3a25d(__args))
}

#[inline]
pub unsafe fn construct_at_2d62(
    __location: *mut tuple_ElementOfImplCorpusType_u8,
    __args: tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d3ff(
    __location: *mut tuple_ElementOfImplCorpusType_u8,
    __args: tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ba04(
    __location: *mut tuple_ElementOfImplCorpusType,
    __args: tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3a97(
    __location: *mut tuple_ElementOfImplCorpusType,
    __args: tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c3fc(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_113fd(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3324(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    tuple_ASTNode_CopyableAny_CopyableAny::__Cr_ctor_tuple_ASTNode_CopyableAny_CopyableAny_ref_3ee67(
        __location, __args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_79cd(
    __location: *mut tuple_i32_i32_tuple_i32,
    __args: tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_6e96(
    __location: *mut tuple_i32_i32_tuple_i32,
    __args: tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8c9b(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *const tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    tuple_i32_i32_vector_u8_bool::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e9d7(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    rt::new_at(__location, tuple_i32_i32_vector_u8_bool::new(__args))
}

#[inline]
pub unsafe fn construct_at_37d3(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *const tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    tuple_i32_i32_vector_u8::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_aea2(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    rt::new_at(__location, tuple_i32_i32_vector_u8::new(__args))
}

#[inline]
pub unsafe fn construct_at_ca93(
    __location: *mut tuple_i32_TestCaseData,
    __args: i32,
    __args_3: *const TestCaseData,
) -> *mut tuple_i32_TestCaseData {
    rt::new_at(__location, tuple_i32_TestCaseData::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_tuple_i32_2b91(__location: *mut tuple_i32, __args: tuple_i32) -> *mut tuple_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_i32_5f8a(__location: *mut tuple_i32, __args: tuple_i32) -> *mut tuple_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_58bd(
    __location: *mut tuple_array_i32_4,
    __args: tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_76e4(
    __location: *mut tuple_array_i32_4,
    __args: tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_615b(
    __location: *mut tuple_list_CopyableAny,
    __args: *const tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_26b79(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a124(
    __location: *mut tuple_list_CopyableAny,
    __args: *mut tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    tuple_list_CopyableAny::__Cr_ctor_tuple_list_CopyableAny_ref_748b0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d909(
    __location: *mut tuple_list_i32_list_i32,
    __args: *const tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_f1df1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6248(
    __location: *mut tuple_list_i32_list_i32,
    __args: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    tuple_list_i32_list_i32::__Cr_ctor_tuple_list_i32_list_i32_ref_50bfa(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ffad(__location: *mut tuple_fff1, __args: *const tuple_fff1) -> *mut tuple_fff1 {
    tuple_fff1::__Cr_ctor_tuple_fff1_ref_617e5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6829(__location: *mut tuple_fff1, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
    tuple_fff1::__Cr_ctor_tuple_fff1_ref_50875(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3102(
    __location: *mut tuple_list_tuple_string_CopyableAny,
    __args: *const tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_bbce9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8baf(
    __location: *mut tuple_list_tuple_string_CopyableAny,
    __args: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    tuple_list_tuple_string_CopyableAny::__Cr_ctor_tuple_list_tuple_string_CopyableAny_ref_6e30d(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3b9f(__location: *mut tuple_4b37, __args: *const tuple_4b37) -> *mut tuple_4b37 {
    tuple_4b37::__Cr_ctor_tuple_4b37_ref_5ff42(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6690(__location: *mut tuple_4b37, __args: *mut tuple_4b37) -> *mut tuple_4b37 {
    tuple_4b37::__Cr_ctor_tuple_4b37_ref_9744f(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_9e99(__location: *mut tuple_7018, __args: *const tuple_7018) -> *mut tuple_7018 {
    tuple_7018::__Cr_ctor_tuple_7018_ref_376aa(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e309(__location: *mut tuple_7018, __args: *mut tuple_7018) -> *mut tuple_7018 {
    tuple_7018::__Cr_ctor_tuple_7018_ref_8c52f(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_382c(__location: *mut tuple_a178, __args: *const tuple_a178) -> *mut tuple_a178 {
    tuple_a178::__Cr_ctor_tuple_a178_ref_624ba(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5191(__location: *mut tuple_a178, __args: *mut tuple_a178) -> *mut tuple_a178 {
    tuple_a178::__Cr_ctor_tuple_a178_ref_1edab(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1179(__location: *mut tuple_5bd2, __args: *const tuple_5bd2) -> *mut tuple_5bd2 {
    tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_8f14c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1be7(__location: *mut tuple_5bd2, __args: *mut tuple_5bd2) -> *mut tuple_5bd2 {
    tuple_5bd2::__Cr_ctor_tuple_5bd2_ref_16550(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d068(__location: *mut tuple_44cc, __args: *const tuple_44cc) -> *mut tuple_44cc {
    tuple_44cc::__Cr_ctor_tuple_44cc_ref_05ed5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_cff2(__location: *mut tuple_44cc, __args: *mut tuple_44cc) -> *mut tuple_44cc {
    tuple_44cc::__Cr_ctor_tuple_44cc_ref_da1a7(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b626(
    __location: *mut tuple_string_CopyableAny,
    __args: *const tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_71026(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2c36(
    __location: *mut tuple_string_CopyableAny,
    __args: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    tuple_string_CopyableAny::__Cr_ctor_tuple_string_CopyableAny_ref_1373a(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2103(
    __location: *mut tuple_string_string,
    __args: *const tuple_string_string,
) -> *mut tuple_string_string {
    tuple_string_string::__Cr_ctor_tuple_string_string_ref_f5f54(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3493(
    __location: *mut tuple_string_string,
    __args: *mut tuple_string_string,
) -> *mut tuple_string_string {
    tuple_string_string::__Cr_ctor_tuple_string_string_ref_a0b05(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_tuple_string_dda3(
    __location: *mut tuple_string,
    __args: *const tuple_string,
) -> *mut tuple_string {
    tuple_string::__Cr_ctor_tuple_string_ref_07300(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_tuple_string_5195(__location: *mut tuple_string, __args: *mut string) -> *mut tuple_string {
    tuple_string::ctor_string_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_tuple_string_62fd(
    __location: *mut tuple_string,
    __args: *mut tuple_string,
) -> *mut tuple_string {
    tuple_string::__Cr_ctor_tuple_string_ref_0aaaf(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_67a9(__location: *mut tuple_8356, __args: *const tuple_8356) -> *mut tuple_8356 {
    rt::new_at(__location, tuple_8356::__Cr_new_tuple_8356_ref_601f6(__args))
}

#[inline]
pub unsafe fn construct_at_8478(__location: *mut tuple_8356, __args: *mut tuple_8356) -> *mut tuple_8356 {
    rt::new_at(__location, tuple_8356::__Cr_new_tuple_8356_ref_70492(__args))
}

#[inline]
pub unsafe fn construct_at_ce51(
    __location: *mut tuple_tuple_CopyableAny,
    __args: *const tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    rt::new_at(__location, tuple_tuple_CopyableAny::__Cr_new_tuple_tuple_CopyableAny_ref_3e027(__args))
}

#[inline]
pub unsafe fn construct_at_deb1(
    __location: *mut tuple_tuple_CopyableAny,
    __args: *mut tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    rt::new_at(__location, tuple_tuple_CopyableAny::__Cr_new_tuple_tuple_CopyableAny_ref_7e915(__args))
}

#[inline]
pub unsafe fn construct_at_fd34(
    __location: *mut tuple_tuple_ElementOfImplCorpusType,
    __args: tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c5a4(
    __location: *mut tuple_tuple_ElementOfImplCorpusType,
    __args: tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ef34(__location: *mut tuple_59d1, __args: *const tuple_59d1) -> *mut tuple_59d1 {
    tuple_59d1::__Cr_ctor_tuple_59d1_ref_3f4db(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_14e3(__location: *mut tuple_59d1, __args: *mut tuple_59d1) -> *mut tuple_59d1 {
    tuple_59d1::__Cr_ctor_tuple_59d1_ref_9f9d3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_63a8(__location: *mut tuple_07ea, __args: *const tuple_07ea) -> *mut tuple_07ea {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_b3a9(__location: *mut tuple_07ea, __args: *mut tuple_07ea) -> *mut tuple_07ea {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_84ed(__location: *mut tuple_e895, __args: tuple_e895) -> *mut tuple_e895 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_7d88(__location: *mut tuple_e895, __args: tuple_e895) -> *mut tuple_e895 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c44d(__location: *mut tuple_7caf, __args: *const tuple_7caf) -> *mut tuple_7caf {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_5ba7(__location: *mut tuple_7caf, __args: *mut tuple_7caf) -> *mut tuple_7caf {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_fe0c(__location: *mut tuple_8365, __args: *const tuple_8365) -> *mut tuple_8365 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_566e(__location: *mut tuple_8365, __args: *mut tuple_8365) -> *mut tuple_8365 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_7462(__location: *mut tuple_d73d, __args: *const tuple_d73d) -> *mut tuple_d73d {
    tuple_d73d::__Cr_ctor_tuple_d73d_ref_8c89c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f1f6(__location: *mut tuple_d73d, __args: *mut tuple_d73d) -> *mut tuple_d73d {
    tuple_d73d::__Cr_ctor_tuple_d73d_ref_b9fff(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_28bb(__location: *mut tuple_f893, __args: *const tuple_f893) -> *mut tuple_f893 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_cbdd(__location: *mut tuple_f893, __args: *mut tuple_f893) -> *mut tuple_f893 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_dffe(
    __location: *mut tuple_variant_Flag_Flag,
    __args: tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ef5f(
    __location: *mut tuple_variant_Flag_Flag,
    __args: tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ff9c(
    __location: *mut tuple_vector_i32_i32,
    __args: *const tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    tuple_vector_i32_i32::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_baaf(
    __location: *mut tuple_vector_i32_i32,
    __args: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    rt::new_at(__location, tuple_vector_i32_i32::new(__args))
}

#[inline]
pub unsafe fn construct_at_faaf(
    __location: *mut tuple_u8_ElementOfImplCorpusType,
    __args: tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_eca7(
    __location: *mut tuple_u8_ElementOfImplCorpusType,
    __args: tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_u32_8501(__location: *mut tuple_u32, __args: tuple_u32) -> *mut tuple_u32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_tuple_u32_d32f(__location: *mut tuple_u32, __args: tuple_u32) -> *mut tuple_u32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_da4e(
    __location: *mut tuple_d5eb,
    __args: MachineRepresentation,
    __args_3: tuple_016c,
) -> *mut tuple_d5eb {
    rt::new_at(__location, tuple_d5eb::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5439(
    __location: *mut tuple_ce01,
    __args: MachineRepresentation,
    __args_3: MachineType,
) -> *mut tuple_ce01 {
    rt::new_at(__location, tuple_ce01::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_334d(
    __location: *mut tuple_016c,
    __args: MachineRepresentation,
    __args_3: WriteBarrierKind,
) -> *mut tuple_016c {
    rt::new_at(__location, tuple_016c::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_13ac(
    __location: *mut tuple_ParameterType_i32,
    __args: ParameterType,
    __args_3: i32,
) -> *mut tuple_ParameterType_i32 {
    rt::new_at(__location, tuple_ParameterType_i32::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_tuple_V_Word32_2368(
    __location: *mut tuple_V_Word32,
    __args: tuple_V_Word32,
) -> *mut tuple_V_Word32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8ba2(
    __location: *mut tuple_ValueType_bool_SharedFlag,
    __args: ValueType,
    __args_3: bool,
    __args_4: SharedFlag,
) -> *mut tuple_ValueType_bool_SharedFlag {
    rt::new_at(__location, tuple_ValueType_bool_SharedFlag::new__And_0(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_6a3e(
    __location: *mut tuple_ValueType_SharedFlag,
    __args: ValueType,
    __args_3: SharedFlag,
) -> *mut tuple_ValueType_SharedFlag {
    rt::new_at(__location, tuple_ValueType_SharedFlag::new__And_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_088d(__location: *mut unique_ptr_MutexTestThread) -> *mut unique_ptr_MutexTestThread {
    rt::new_at(__location, unique_ptr_MutexTestThread::new_default_delete_MutexTestThread_0())
}

#[inline]
pub unsafe fn construct_at_ff17(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_cf64(__args))
}

#[inline]
pub unsafe fn construct_at_dddc(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_1d24(__args))
}

#[inline]
pub unsafe fn construct_at_99b3(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_ac0f(__args))
}

#[inline]
pub unsafe fn construct_at_96b5(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_7db4(__args))
}

#[inline]
pub unsafe fn construct_at_2ca5(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace1,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_CustomSpace1_3df0(__args))
}

#[inline]
pub unsafe fn construct_at_d5b1(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace2,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_CustomSpace2_75ea(__args))
}

#[inline]
pub unsafe fn construct_at_8b7c(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpaceForTest,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_4799(__args))
}

#[inline]
pub unsafe fn construct_at_0f93(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_DefaultCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_26b7(__args))
}

#[inline]
pub unsafe fn construct_at_b552(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_NotCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    rt::new_at(__location, unique_ptr_CustomSpaceBase::new_686e(__args))
}

#[inline]
pub unsafe fn construct_at_unique_ptr_i32_f448(
    __location: *mut unique_ptr_i32,
    __args: *mut unique_ptr_i32,
) -> *mut unique_ptr_i32 {
    rt::new_at(__location, unique_ptr_i32::new(__args))
}

#[inline]
pub unsafe fn construct_at_393f(
    __location: *mut unique_ptr_u8_array,
    __args: *mut unique_ptr_u8_array,
) -> *mut unique_ptr_u8_array {
    rt::new_at(__location, unique_ptr_u8_array::new(__args))
}

#[inline]
pub unsafe fn construct_at_unique_ptr_u32_535f(
    __location: *mut unique_ptr_u32,
    __args: *mut unique_ptr_u32,
) -> *mut unique_ptr_u32 {
    rt::new_at(__location, unique_ptr_u32::new(__args))
}

#[inline]
pub unsafe fn construct_at_d0c0(
    __location: *mut unique_ptr_DeserializeThread,
    __args: *mut unique_ptr_DeserializeThread,
) -> *mut unique_ptr_DeserializeThread {
    rt::new_at(__location, unique_ptr_DeserializeThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_2cc7_unique_ptr_MergeThread_ptr(
    __location: *mut unique_ptr_MergeThread,
    __args: *mut unique_ptr_MergeThread,
) -> *mut unique_ptr_MergeThread {
    rt::new_at(__location, unique_ptr_MergeThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_b129(
    __location: *mut unique_ptr_CachedData,
    __args: *mut ScriptCompiler_CachedData,
) -> *mut unique_ptr_CachedData {
    rt::new_at(__location, unique_ptr_CachedData::new_default_delete_CachedData_0_CachedData_ptr(__args))
}

#[inline]
pub unsafe fn construct_at_3023(
    __location: *mut unique_ptr_ConsumeCodeCacheTask,
    __args: *mut unique_ptr_ConsumeCodeCacheTask,
) -> *mut unique_ptr_ConsumeCodeCacheTask {
    rt::new_at(__location, unique_ptr_ConsumeCodeCacheTask::new(__args))
}

#[inline]
pub unsafe fn construct_at_3523(
    __location: *mut unique_ptr_ConcurrentAllocationThread,
    __args: *mut unique_ptr_ConcurrentAllocationThread,
) -> *mut unique_ptr_ConcurrentAllocationThread {
    rt::new_at(__location, unique_ptr_ConcurrentAllocationThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_a2a6(
    __location: *mut unique_ptr_IdentityMapOnClientThread,
    __args: *mut unique_ptr_IdentityMapOnClientThread,
) -> *mut unique_ptr_IdentityMapOnClientThread {
    rt::new_at(__location, unique_ptr_IdentityMapOnClientThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_9622(
    __location: *mut unique_ptr_InfiniteLooperThread,
    __args: *mut unique_ptr_InfiniteLooperThread,
) -> *mut unique_ptr_InfiniteLooperThread {
    rt::new_at(__location, unique_ptr_InfiniteLooperThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_87e1(
    __location: *mut unique_ptr_9903,
    __args: *mut unique_ptr_9903,
) -> *mut unique_ptr_9903 {
    rt::new_at(__location, unique_ptr_9903::new(__args))
}

#[inline]
pub unsafe fn construct_at_f2fc(
    __location: *mut unique_ptr_SharedFixedArrayAllocationThread,
    __args: *mut unique_ptr_SharedFixedArrayAllocationThread,
) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
    rt::new_at(__location, unique_ptr_SharedFixedArrayAllocationThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_45c1(
    __location: *mut unique_ptr_c5fa,
    __args: *mut unique_ptr_c5fa,
) -> *mut unique_ptr_c5fa {
    rt::new_at(__location, unique_ptr_c5fa::new(__args))
}

#[inline]
pub unsafe fn construct_at_f21b(
    __location: *mut unique_ptr_SharedMapSpaceAllocationThread,
    __args: *mut unique_ptr_SharedMapSpaceAllocationThread,
) -> *mut unique_ptr_SharedMapSpaceAllocationThread {
    rt::new_at(__location, unique_ptr_SharedMapSpaceAllocationThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_f237(
    __location: *mut unique_ptr_SharedOldSpaceAllocationThread,
    __args: *mut unique_ptr_SharedOldSpaceAllocationThread,
) -> *mut unique_ptr_SharedOldSpaceAllocationThread {
    rt::new_at(__location, unique_ptr_SharedOldSpaceAllocationThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_dbe4(
    __location: *mut unique_ptr_6b6d,
    __args: *mut unique_ptr_6b6d,
) -> *mut unique_ptr_6b6d {
    rt::new_at(__location, unique_ptr_6b6d::new(__args))
}

#[inline]
pub unsafe fn construct_at_b91a(
    __location: *mut unique_ptr_c1d7,
    __args: *mut unique_ptr_c1d7,
) -> *mut unique_ptr_c1d7 {
    rt::new_at(__location, unique_ptr_c1d7::new(__args))
}

#[inline]
pub unsafe fn construct_at_7bc7(
    __location: *mut unique_ptr_b3bc,
    __args: *mut unique_ptr_b3bc,
) -> *mut unique_ptr_b3bc {
    rt::new_at(__location, unique_ptr_b3bc::new(__args))
}

#[inline]
pub unsafe fn construct_at_5c5b(
    __location: *mut unique_ptr_IsolateAllocatingThread,
    __args: *mut unique_ptr_IsolateAllocatingThread,
) -> *mut unique_ptr_IsolateAllocatingThread {
    rt::new_at(__location, unique_ptr_IsolateAllocatingThread::new(__args))
}

#[inline]
pub unsafe fn construct_at_2f10(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_0,
    __args_3: i8,
) -> *mut variant_i8_ElementOfImplCorpusType {
    rt::new_at(__location, variant_i8_ElementOfImplCorpusType::new_0_i8_i32_i8_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_aa65(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    rt::new_at(__location, variant_i8_ElementOfImplCorpusType::new_1_3622(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3310(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_615c(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    rt::new_at(__location, variant_CopyableAny_dc04::new_0_CopyableAny_i32_CopyableAny_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_972d(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_1,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    rt::new_at(__location, variant_CopyableAny_dc04::new_1_CopyableAny_i32_CopyableAny_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_ac28(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_2,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    rt::new_at(__location, variant_CopyableAny_dc04::new_2_CopyableAny_i32_CopyableAny_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_4c3a(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_3,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    rt::new_at(__location, variant_CopyableAny_dc04::new_3_CopyableAny_i32_CopyableAny_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7e8d(
    __location: *mut variant_CopyableAny_dc04,
    __args: *const variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_1c58e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_dd36(
    __location: *mut variant_CopyableAny_dc04,
    __args: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    variant_CopyableAny_dc04::__Cr_ctor_variant_CopyableAny_dc04_ref_29f64(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ab2a(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    rt::new_at(__location, variant_CopyableAny_f486::new_0_CopyableAny_i32_CopyableAny_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_12cf(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_list_CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::ctor_1_a546(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_acdb(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::ctor_2_88f0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8b00(
    __location: *mut variant_CopyableAny_f486,
    __args: *const variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_ec8df(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0aeb(
    __location: *mut variant_CopyableAny_f486,
    __args: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    variant_CopyableAny_f486::__Cr_ctor_variant_CopyableAny_f486_ref_4af43(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6263(
    __location: *mut variant_ede0,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    rt::new_at(__location, variant_ede0::new_0_6369(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_f93a(
    __location: *mut variant_ede0,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    rt::new_at(__location, variant_ede0::new_1_7d6d(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_80e5(
    __location: *mut variant_ede0,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_cefd,
) -> *mut variant_ede0 {
    rt::new_at(__location, variant_ede0::new_2_c53b(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_efb7(__location: *mut variant_ede0, __args: *const variant_ede0) -> *mut variant_ede0 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_31a6(__location: *mut variant_ede0, __args: *mut variant_ede0) -> *mut variant_ede0 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_32ed(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    rt::new_at(__location, variant_ElementOfImplCorpusType_i32::new_0_2c05(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5514(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_1,
    __args_3: i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    rt::new_at(__location, variant_ElementOfImplCorpusType_i32::new_1_i32_i32_i32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5f23(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e2f2(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_d3fa {
    rt::new_at(__location, variant_d3fa::new_0_e1ed(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_b5a0(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut variant_d3fa {
    variant_d3fa::ctor_1_5ce8(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e61a(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut variant_d3fa {
    variant_d3fa::ctor_2_list_tuple_i8_98f7(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_666e(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_3,
    __args_3: *mut vector_u8,
) -> *mut variant_d3fa {
    rt::new_at(__location, variant_d3fa::new_3_vector_u8_i32_vector_u8_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_14a4(__location: *mut variant_d3fa, __args: *const variant_d3fa) -> *mut variant_d3fa {
    variant_d3fa::__Cr_ctor_variant_d3fa_ref_ed424(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1066(__location: *mut variant_d3fa, __args: *mut variant_d3fa) -> *mut variant_d3fa {
    variant_d3fa::__Cr_ctor_variant_d3fa_ref_a55b2(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1080(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_e1d0 {
    rt::new_at(__location, variant_e1d0::new_0_c4e1(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_679f(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut variant_e1d0 {
    variant_e1d0::ctor_1_798f(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_da61(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut variant_e1d0 {
    variant_e1d0::ctor_2_list_tuple_i8_51ac(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2179(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_3,
    __args_3: *mut __Cr_vector_u16_afb8d,
) -> *mut variant_e1d0 {
    rt::new_at(__location, variant_e1d0::new_3_vector_u16_i32_vector_u16_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_2c3f(__location: *mut variant_e1d0, __args: *const variant_e1d0) -> *mut variant_e1d0 {
    variant_e1d0::__Cr_ctor_variant_e1d0_ref_36fee(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_65af(__location: *mut variant_e1d0, __args: *mut variant_e1d0) -> *mut variant_e1d0 {
    variant_e1d0::__Cr_ctor_variant_e1d0_ref_67dd9(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_acc0(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    rt::new_at(__location, variant_ElementOfImplCorpusType_u32::new_0_22aa(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_dcf1(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_1,
    __args_3: u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    rt::new_at(__location, variant_ElementOfImplCorpusType_u32::new_1_u32_i32_u32_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0339(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c1a7(__location: *mut variant_09ab, __args: *const variant_09ab) -> *mut variant_09ab {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_b48b(__location: *mut variant_09ab, __args: *mut variant_09ab) -> *mut variant_09ab {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_f494(__location: *mut variant_00fe, __args: *const variant_00fe) -> *mut variant_00fe {
    variant_00fe::__Cr_ctor_variant_00fe_ref_b09a4(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a2f3(__location: *mut variant_00fe, __args: *mut variant_00fe) -> *mut variant_00fe {
    variant_00fe::__Cr_ctor_variant_00fe_ref_5fe48(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7aa3(
    __location: *mut variant_37e9,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    variant_37e9::ctor_0_a8bc(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_9fbc(
    __location: *mut variant_37e9,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    variant_37e9::ctor_1_74df(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_af75(__location: *mut variant_37e9, __args: *const variant_37e9) -> *mut variant_37e9 {
    variant_37e9::__Cr_ctor_variant_37e9_ref_5773c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6578(__location: *mut variant_37e9, __args: *mut variant_37e9) -> *mut variant_37e9 {
    variant_37e9::__Cr_ctor_variant_37e9_ref_4c451(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ffd4(
    __location: *mut variant_1f78,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_8365,
) -> *mut variant_1f78 {
    rt::new_at(__location, variant_1f78::new_0_fdf6(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_84a4(
    __location: *mut variant_1f78,
    __args: in_place_index_t_1,
    __args_3: tuple_tuple_ElementOfImplCorpusType,
) -> *mut variant_1f78 {
    rt::new_at(__location, variant_1f78::new_1_cd70(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_47d3(__location: *mut variant_1f78, __args: *const variant_1f78) -> *mut variant_1f78 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_631b(__location: *mut variant_1f78, __args: *mut variant_1f78) -> *mut variant_1f78 {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_69ed(
    __location: *mut variant_Flag_Flag,
    __args: in_place_index_t_0,
    __args_3: Flag,
) -> *mut variant_Flag_Flag {
    rt::new_at(__location, variant_Flag_Flag::new_0_Flag_i32_Flag_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_936e(
    __location: *mut variant_Flag_Flag,
    __args: in_place_index_t_1,
    __args_3: Flag,
) -> *mut variant_Flag_Flag {
    rt::new_at(__location, variant_Flag_Flag::new_1_Flag_i32_Flag_0(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_bd79(
    __location: *mut variant_Flag_Flag,
    __args: variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_6fb6(
    __location: *mut vector_LastEdgeAndCounter,
    __args: *const vector_LastEdgeAndCounter,
) -> *mut vector_LastEdgeAndCounter {
    vector_LastEdgeAndCounter::ctor_vector_LastEdgeAndCounter_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_bool_4ed0(
    __location: *mut vector_bool,
    __args: *const vector_bool,
) -> *mut vector_bool {
    vector_bool::ctor_vector_bool_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_Edge_368d(
    __location: *mut vector_Edge,
    __args: *const vector_Edge,
) -> *mut vector_Edge {
    vector_Edge::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_Edge_975c(
    __location: *mut vector_Edge,
    __args: *mut vector_Edge,
) -> *mut vector_Edge {
    rt::new_at(__location, vector_Edge::new_vector_Edge_ref(__args))
}

#[inline]
pub unsafe fn construct_at_vector_i32_8497(
    __location: *mut vector_i32,
    __args: *const i32,
    __args_3: *const i32,
) -> *mut vector_i32 {
    vector_i32::ctor_const_i32_ptr_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_i32_f598(__location: *mut vector_i32, __args: *const vector_i32) -> *mut vector_i32 {
    vector_i32::ctor_vector_i32_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_i32_vector_i32_ptr(__location: *mut vector_i32) -> *mut vector_i32 {
    rt::new_at(__location, vector_i32::new())
}

#[inline]
pub unsafe fn construct_at_vector_string_3d4d(
    __location: *mut vector_string,
    __args: *const vector_string,
) -> *mut vector_string {
    vector_string::__Cr_ctor_vector_string_ref_80f08(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_vector_u16_5035(
    __location: *mut __Cr_vector_u16_afb8d,
    __args: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __args_3: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> *mut __Cr_vector_u16_afb8d {
    __Cr_vector_u16_afb8d::ctor___wrap_iter_const_u16_ptr_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_Matcher_i32_ref_03c1(
    __location: *mut Matcher_i32_ref,
    __args: *mut Matcher_i32_ref,
) -> *mut Matcher_i32_ref {
    rt::new_at(__location, Matcher_i32_ref::testing_new_Matcher_i32_ref_ref_29131(__args))
}

#[inline]
pub unsafe fn construct_at_8185(__location: *mut Matcher_f37d, __args: *mut Matcher_f37d) -> *mut Matcher_f37d {
    rt::new_at(__location, Matcher_f37d::new(__args))
}

#[inline]
pub unsafe fn construct_at_6b77(
    __location: *mut Matcher_string_ref,
    __args: *mut Matcher_string_ref,
) -> *mut Matcher_string_ref {
    rt::new_at(__location, Matcher_string_ref::testing_new_Matcher_string_ref_ref_f8801(__args))
}

#[inline]
pub unsafe fn construct_at_Matcher_u8_ref_341b(
    __location: *mut Matcher_u8_ref,
    __args: *mut Matcher_u8_ref,
) -> *mut Matcher_u8_ref {
    rt::new_at(__location, Matcher_u8_ref::testing_new_Matcher_u8_ref_ref_72801(__args))
}

#[inline]
pub unsafe fn construct_at_Matcher_u32_ref_777a(
    __location: *mut Matcher_u32_ref,
    __args: *mut Matcher_u32_ref,
) -> *mut Matcher_u32_ref {
    rt::new_at(__location, Matcher_u32_ref::testing_new_Matcher_u32_ref_ref_fc181(__args))
}

#[inline]
pub unsafe fn construct_at_Matcher_u16_ref_5aa2(
    __location: *mut Matcher_u16_ref,
    __args: *mut Matcher_u16_ref,
) -> *mut Matcher_u16_ref {
    rt::new_at(__location, Matcher_u16_ref::new(__args))
}

#[inline]
pub unsafe fn construct_at_f6d2(
    __location: *mut Matcher_TryAbortResult_ref,
    __args: *mut Matcher_TryAbortResult_ref,
) -> *mut Matcher_TryAbortResult_ref {
    rt::new_at(__location, Matcher_TryAbortResult_ref::new(__args))
}

#[inline]
pub unsafe fn construct_at_e953(
    __location: *mut Matcher_BasicBlock_ptr_ref,
    __args: *mut Matcher_BasicBlock_ptr_ref,
) -> *mut Matcher_BasicBlock_ptr_ref {
    rt::new_at(__location, Matcher_BasicBlock_ptr_ref::testing_new_Matcher_BasicBlock_ptr_ref_ref_fcf76(__args))
}

#[inline]
pub unsafe fn construct_at_Matcher_Node_ptr_342a(
    __location: *mut Matcher_Node_ptr,
    __args: *const Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    rt::new_at(__location, Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_ed5f4(__args))
}

#[inline]
pub unsafe fn construct_at_Matcher_Node_ptr_fbfa(
    __location: *mut Matcher_Node_ptr,
    __args: *mut Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    rt::new_at(__location, Matcher_Node_ptr::testing_new_Matcher_Node_ptr_ref_171d8(__args))
}

#[inline]
pub unsafe fn construct_at_7895(
    __location: *mut Matcher_Node_ptr_ref,
    __args: *mut Matcher_Node_ptr_ref,
) -> *mut Matcher_Node_ptr_ref {
    rt::new_at(__location, Matcher_Node_ptr_ref::testing_new_Matcher_Node_ptr_ref_ref_f0465(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_931f(
    __location: *mut testing_OnceAction_fn_b5201,
    __args: *mut testing_OnceAction_fn_b5201,
) -> *mut testing_OnceAction_fn_b5201 {
    rt::new_at(__location, testing_OnceAction_fn_b5201::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_2283(
    __location: *mut testing_OnceAction_fn_5842d,
    __args: *mut testing_OnceAction_fn_5842d,
) -> *mut testing_OnceAction_fn_5842d {
    rt::new_at(__location, testing_OnceAction_fn_5842d::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_a79e(
    __location: *mut testing_OnceAction_fn_9f2f6,
    __args: *mut testing_OnceAction_fn_9f2f6,
) -> *mut testing_OnceAction_fn_9f2f6 {
    rt::new_at(__location, testing_OnceAction_fn_9f2f6::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_4230(
    __location: *mut testing_OnceAction_fn_0502b,
    __args: *mut testing_OnceAction_fn_0502b,
) -> *mut testing_OnceAction_fn_0502b {
    rt::new_at(__location, testing_OnceAction_fn_0502b::new(__args))
}

#[inline]
pub unsafe fn construct_at_a092(
    __location: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    rt::new_at(__location, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_e6cc(
    __location: *mut testing_OnceAction_fn_4c147,
    __args: *mut testing_OnceAction_fn_4c147,
) -> *mut testing_OnceAction_fn_4c147 {
    rt::new_at(__location, testing_OnceAction_fn_4c147::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_a5e4(
    __location: *mut testing_OnceAction_fn_4ad44,
    __args: *mut testing_OnceAction_fn_4ad44,
) -> *mut testing_OnceAction_fn_4ad44 {
    rt::new_at(__location, testing_OnceAction_fn_4ad44::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_14b7(
    __location: *mut testing_OnceAction_fn_a9deb,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> *mut testing_OnceAction_fn_a9deb {
    rt::new_at(__location, testing_OnceAction_fn_a9deb::new(__args))
}

#[inline]
pub unsafe fn construct_at_c663(
    __location: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    rt::new_at(__location, OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction::new(__args))
}

#[inline]
pub unsafe fn construct_at_OnceAction_fn_95f4(
    __location: *mut testing_OnceAction_fn_b2a95,
    __args: *mut testing_OnceAction_fn_b2a95,
) -> *mut testing_OnceAction_fn_b2a95 {
    rt::new_at(__location, testing_OnceAction_fn_b2a95::new(__args))
}

#[inline]
pub unsafe fn construct_at_acb7(
    __location: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_i32)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_i32)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ba4c(
    __location: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2de7(
    __location: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_FunctionId)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FunctionId)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_d072_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_b3a5(
    __location: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    ParameterizedTestSuiteInfo_d072_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a92e(
    __location: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_FlagAndName)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FlagAndName)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7ae1(
    __location: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ebd6(
    __location: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MicrotaskQueueTestConfig)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MicrotaskQueueTestConfig)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_41ea(
    __location: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_cb05(
    __location: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ParameterType_i32)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ParameterType_i32)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e96c(
    __location: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4ffe(
    __location: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_b0a6e)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_88eff)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_234b(
    __location: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_971e(
    __location: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_752f5)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_358be)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_23e1(
    __location: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_705a(
    __location: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_a254)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d792)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_33c7(
    __location: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_39b9(
    __location: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_e805)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d5d0)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_58ff(
    __location: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c740(
    __location: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ElementAccess)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ElementAccess)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_9591_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_722a(
    __location: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    ParameterizedTestSuiteInfo_9591_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_cbbb(
    __location: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_PureOperator)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_PureOperator)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_052f(
    __location: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2779(
    __location: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BoundedLoop)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedLoop)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_cc61_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e053(
    __location: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    ParameterizedTestSuiteInfo_cc61_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_041b(
    __location: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BoundedPartialLoop)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedPartialLoop)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8bec(
    __location: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d7f1(
    __location: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MachineType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachineType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_f291_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ac9d(
    __location: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    ParameterizedTestSuiteInfo_f291_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7059(
    __location: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BinaryOperation)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BinaryOperation)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c771(
    __location: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6ced(
    __location: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_LoadWithToInt64Extension)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_LoadWithToInt64Extension)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_e542_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_4968(
    __location: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    ParameterizedTestSuiteInfo_e542_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_debb(
    __location: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MachInst2)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachInst2)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a284(
    __location: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3dbf(
    __location: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MemoryAccess)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MemoryAccess)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_a031_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_2cc7(
    __location: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    ParameterizedTestSuiteInfo_a031_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2a15(
    __location: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddOrSub128)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddOrSub128)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_35d5_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7c4b(
    __location: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    ParameterizedTestSuiteInfo_35d5_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e99d(
    __location: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ArchShuffle)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ArchShuffle)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_86e2_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6bf1(
    __location: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    ParameterizedTestSuiteInfo_86e2_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2ffd(
    __location: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_OverflowBinopOp)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_OverflowBinopOp)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_ab71_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9a8c(
    __location: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    ParameterizedTestSuiteInfo_ab71_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_55f8(
    __location: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ShuffleWithZeroInput)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ShuffleWithZeroInput)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_6818_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0157(
    __location: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    ParameterizedTestSuiteInfo_6818_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2573(
    __location: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_SwizzleConstants)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_SwizzleConstants)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_ee71_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_61c1(
    __location: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    ParameterizedTestSuiteInfo_ee71_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_21e8(
    __location: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_path)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_path)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_245d(
    __location: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b807(
    __location: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_i32_TestCaseData)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_i32_TestCaseData)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8ac9(
    __location: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_6998(
    __location: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_9090_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_5cc3(
    __location: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    ParameterizedTestSuiteInfo_9090_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_58bb(
    __location: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_e22d_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_405d(
    __location: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    ParameterizedTestSuiteInfo_e22d_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8c95(
    __location: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_8d2e_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_84b6(
    __location: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    ParameterizedTestSuiteInfo_8d2e_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_3492(
    __location: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_03b1_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6bb4(
    __location: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    ParameterizedTestSuiteInfo_03b1_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7351(
    __location: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0719(
    __location: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_5137(
    __location: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_bool_bool)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_bool_bool)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c697(
    __location: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1c7a(
    __location: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_TrapHandlerStyle)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_TrapHandlerStyle)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_c8a1(
    __location: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_165f(
    __location: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_CompileType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_CompileType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    rt::temp!(t_2, string);
    string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo::ctor_string(
        __location,
        t_2.live(),
        *__args_3,
        *__args_4,
        *__args_5,
        *__args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f753(
    __location: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0fb1(
    __location: *mut *mut ParameterizedTestSuiteInfoBase,
    __args: *mut ParameterizedTestSuiteInfoBase,
) -> *mut *mut ParameterizedTestSuiteInfoBase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_OnceImpl_usize_a89a(
    __location: *mut ReturnAction_i32_OnceImpl_usize,
    __args: ReturnAction_i32_OnceImpl_usize,
) -> *mut ReturnAction_i32_OnceImpl_usize {
    rt::new_at(__location, ReturnAction_i32_OnceImpl_usize::new_OnceImpl_usize_ref(__args))
}

#[inline]
pub unsafe fn construct_at_u32_i32_ref_u32_ptr(__location: *mut u32, __args: i32) -> *mut u32 {
    rt::new_at(__location, __args as u32)
}

#[inline]
pub unsafe fn construct_at_u64_u64_ref_u64_ptr(__location: *mut u64, __args: u64) -> *mut u64 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_DriverActionSpec_2dff(
    __location: *mut DriverActionSpec,
    __args: DriverActionSpec,
) -> *mut DriverActionSpec {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_EdgeSpec_EdgeSpec_EdgeSpec_ptr(
    __location: *mut EdgeSpec,
    __args: EdgeSpec,
) -> *mut EdgeSpec {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SourceModuleSpec_7db6(
    __location: *mut SourceModuleSpec,
    __args: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    rt::new_at(__location, SourceModuleSpec::new(__args))
}

#[inline]
pub unsafe fn construct_at_StmtSpec_StmtSpec_StmtSpec_ptr(
    __location: *mut StmtSpec,
    __args: StmtSpec,
) -> *mut StmtSpec {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_cf44(
    __location: *mut SyntheticModuleKind,
    __args: SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Global_Function_d640(__location: *mut Global_Function) -> *mut Global_Function {
    rt::new_at(__location, Global_Function::new())
}

#[inline]
pub unsafe fn construct_at_Global_Module_57da(
    __location: *mut Global_Module,
    __args: *mut Global_Module,
) -> *mut Global_Module {
    Global_Module::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Global_Module_6ae1(
    __location: *mut Global_Module,
    __args: *mut Isolate,
    __args_3: Local_Module,
) -> *mut Global_Module {
    rt::new_at(__location, Global_Module::new_Module(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Isolate_ptr_0983(__location: *mut *mut Isolate, __args: *mut Isolate) -> *mut *mut Isolate {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_IsolateWrapper_0bec(
    __location: *mut IsolateWrapper,
    __args: CountersMode,
) -> *mut IsolateWrapper {
    IsolateWrapper::ctor(__location, __args, true);
    __location
}

#[inline]
pub unsafe fn construct_at_Local_String__d893(
    __location: *mut Local_String_,
    __args: Local_String_,
) -> *mut Local_String_ {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_958e(
    __location: *mut TracedReference_Object,
    __args: *mut Isolate,
    __args_3: Local_Object,
) -> *mut TracedReference_Object {
    TracedReference_Object::ctor_Object(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_b325(__location: *mut TracedReference_Object) -> *mut TracedReference_Object {
    rt::new_at(__location, TracedReference_Object::new())
}

#[inline]
pub unsafe fn construct_at_f7c5(
    __location: *mut TracedReference_Object,
    __args: *mut TracedReference_Object,
) -> *mut TracedReference_Object {
    TracedReference_Object::v8_ctor_TracedReference_Object_ref_266b2(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ThreadId_002a(__location: *mut ThreadId, __args: ThreadId) -> *mut ThreadId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestClass1_TestClass1_ptr(__location: *mut TestClass1) -> *mut TestClass1 { __location }

#[inline]
pub unsafe fn construct_at_Location_Location_Location_ptr(
    __location: *mut Location,
    __args: Location,
) -> *mut Location {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ScopeType_f2fe(
    __location: *mut ScopeIterator_ScopeType,
    __args: ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_DeleteNative_DeleteNative_ptr(__location: *mut DeleteNative) -> *mut DeleteNative {
    __location
}

#[inline]
pub unsafe fn construct_at_ObjectRequest_e464(
    __location: *mut InnerPointerResolutionTest_ObjectRequest,
    __args: *const InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_6732(
    __location: *mut MockPlatform_MockForegroundTaskRunner,
    __args: *mut MockPlatform,
) -> *mut MockPlatform_MockForegroundTaskRunner {
    rt::new_at(__location, MockPlatform_MockForegroundTaskRunner::new(__args))
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_d97c(__location: *mut MockTaskRunner) -> *mut MockTaskRunner {
    rt::new_at(__location, MockTaskRunner::new())
}

#[inline]
pub unsafe fn construct_at_SnapshotScopeId_679e(
    __location: *mut SnapshotScopeId,
    __args: SnapshotScopeId,
) -> *mut SnapshotScopeId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_aa46(
    __location: *mut *mut SnapshotSourceScopeData,
    __args: *mut SnapshotSourceScopeData,
) -> *mut *mut SnapshotSourceScopeData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3497(
    __location: *mut SnapshotSourceScopeData,
    __args: *mut SnapshotSourceScopeData,
) -> *mut SnapshotSourceScopeData {
    rt::new_at(__location, SnapshotSourceScopeData::new_SnapshotSourceScopeData_ref(__args))
}

#[inline]
pub unsafe fn construct_at_7cbb(
    __location: *mut *mut TracedReferenceWrapper,
    __args: *mut TracedReferenceWrapper,
) -> *mut *mut TracedReferenceWrapper {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_39ca(
    __location: *mut VariableDefinition,
    __args: *mut VariableDefinition,
) -> *mut VariableDefinition {
    VariableDefinition::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_35_5137a(
    __location: *mut Collector_i32_Chunk,
    __args: *mut Collector_i32_Chunk,
) -> *mut Collector_i32_Chunk {
    Collector_i32_Chunk::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Ptr_Ptr_Ptr_ptr(
    __location: *mut CppGCManaged_NativeModule_Ptr,
    __args: *mut CppGCManaged_NativeModule_Ptr,
) -> *mut CppGCManaged_NativeModule_Ptr {
    rt::new_at(__location, CppGCManaged_NativeModule_Ptr::new_Ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_DeleteCounter_5bbb(__location: *mut DeleteCounter, __args: *mut i32) -> *mut DeleteCounter {
    rt::new_at(__location, DeleteCounter::new(__args))
}

#[inline]
pub unsafe fn construct_at_2206(
    __location: *mut DirectHandleUnchecked_HeapNumber,
    __args: DirectHandleUnchecked_HeapNumber,
) -> *mut DirectHandleUnchecked_HeapNumber {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_fe96(
    __location: *mut DirectHandleUnchecked_JSObject,
    __args: DirectHandleUnchecked_JSObject,
) -> *mut DirectHandleUnchecked_JSObject {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_dd0e(__location: *mut DirectHandleUnchecked_String_) -> *mut DirectHandleUnchecked_String_ {
    rt::new_at(__location, DirectHandleUnchecked_String_::new())
}

#[inline]
pub unsafe fn construct_at_FeedbackSlot_2459(__location: *mut FeedbackSlot, __args: FeedbackSlot) -> *mut FeedbackSlot {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d2ea(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_642c(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_df1b(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_121a(
    __location: *mut Handle_HeapNumber,
    __args: Handle_HeapNumber,
) -> *mut Handle_HeapNumber {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b5d9(
    __location: *mut Handle_HeapNumber,
    __args: Handle_HeapNumber,
) -> *mut Handle_HeapNumber {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_JSArray_a5a1(
    __location: *mut Handle_JSArray,
    __args: Handle_JSArray,
) -> *mut Handle_JSArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_JSArray_7331(
    __location: *mut Handle_JSArray,
    __args: Handle_JSArray,
) -> *mut Handle_JSArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5382(
    __location: *mut Handle_JSFunction,
    __args: Tagged_JSFunction,
    __args_3: *mut crate::src::execution::isolate::Isolate,
) -> *mut Handle_JSFunction {
    rt::new_at(__location, Handle_JSFunction::new_Tagged_JSFunction(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Handle_Map_5cc5(__location: *mut Handle_Map, __args: Handle_Map) -> *mut Handle_Map {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_Name_25f3(__location: *mut Handle_Name, __args: Handle_Name) -> *mut Handle_Name {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Handle_Object_fd88(
    __location: *mut Handle_Object,
    __args: Handle_String_,
) -> *mut Handle_Object {
    rt::new_at(__location, Handle_Object::new_String_(__args))
}

#[inline]
pub unsafe fn construct_at_Handle_Script_4148(
    __location: *mut Handle_Script,
    __args: Tagged_Script,
    __args_3: *mut crate::src::execution::isolate::Isolate,
) -> *mut Handle_Script {
    rt::new_at(__location, Handle_Script::new_Tagged_Script_Isolate_ptr(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_Handle_String__7860(
    __location: *mut Handle_String_,
    __args: Handle_String_,
) -> *mut Handle_String_ {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c1b1(
    __location: *mut Handle_WasmExportedFunction,
    __args: Handle_WasmExportedFunction,
) -> *mut Handle_WasmExportedFunction {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_HandleScope_9c4c(
    __location: *mut HandleScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut HandleScope {
    rt::new_at(__location, HandleScope::new(__args))
}

#[inline]
pub unsafe fn construct_at_InlineCacheState_9325(
    __location: *mut InlineCacheState,
    __args: InlineCacheState,
) -> *mut InlineCacheState {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5ba6(__location: *mut LocalUnchecked_FixedArray) -> *mut LocalUnchecked_FixedArray {
    rt::new_at(__location, LocalUnchecked_FixedArray::new())
}

#[inline]
pub unsafe fn construct_at_ParkedThread_ptr_cfef(
    __location: *mut *mut ParkedThread,
    __args: *mut ParkedThread,
) -> *mut *mut ParkedThread {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_2a2c(
    __location: *mut PersistentHandlesScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    PersistentHandlesScope::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_d8a5(
    __location: *mut PersistentHandlesScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    PersistentHandlesScope::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ea6c(
    __location: *mut PositionTableEntry,
    __args: PositionTableEntry,
) -> *mut PositionTableEntry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_066c(__location: *mut PositionTableEntry) -> *mut PositionTableEntry {
    rt::new_at(__location, PositionTableEntry::new())
}

#[inline]
pub unsafe fn construct_at_bcff(
    __location: *mut PositionTableEntry,
    __args: PositionTableEntry,
) -> *mut PositionTableEntry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_PropertyDetails_1728(
    __location: *mut PropertyDetails,
    __args: PropertyDetails,
) -> *mut PropertyDetails {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_PropertyDetails_01c9(
    __location: *mut PropertyDetails,
    __args: PropertyDetails,
) -> *mut PropertyDetails {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Register_Register_Register_ptr(
    __location: *mut Register,
    __args: Register,
) -> *mut Register {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_fb34(
    __location: *mut *mut RunningThread,
    __args: *mut RunningThread,
) -> *mut *mut RunningThread {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Segment_ptr_2b9c(__location: *mut *mut Segment, __args: *mut Segment) -> *mut *mut Segment {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SegmentBase_67c4(
    __location: *mut SegmentedTableBase_SegmentBase,
    __args: SegmentedTableBase_SegmentBase,
) -> *mut SegmentedTableBase_SegmentBase {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_96ed(
    __location: *mut Tagged_FixedArray,
    __args: Tagged_FixedArray,
) -> *mut Tagged_FixedArray {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Tagged_Smi_50f1(__location: *mut Tagged_Smi, __args: Tagged_Smi) -> *mut Tagged_Smi {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_35_8d3fa(
    __location: *mut Token_Value,
    __args: Token_Value,
) -> *mut Token_Value {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_WasmCodePointer_5480(
    __location: *mut WasmCodePointer,
    __args: WasmCodePointer,
) -> *mut WasmCodePointer {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_0b30(__location: *mut WithSharedManagedTag, __args: i32) -> *mut WithSharedManagedTag {
    rt::new_at(__location, WithSharedManagedTag::new(__args))
}

#[inline]
pub unsafe fn construct_at_XMMRegister_5aac(__location: *mut XMMRegister, __args: XMMRegister) -> *mut XMMRegister {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a7c2(
    __location: *mut ZoneVector_CopyAssignable,
    __args: initializer_list_CopyAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_CopyAssignable {
    rt::new_at(__location, ZoneVector_CopyAssignable::new_initializer_list_CopyAssignable(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_17c0(
    __location: *mut ZoneVector_MoveAssignable,
    __args: initializer_list_MoveAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_MoveAssignable {
    rt::new_at(__location, ZoneVector_MoveAssignable::new_initializer_list_MoveAssignable(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0ce3(
    __location: *mut ZoneVector_NotAssignable,
    __args: initializer_list_NotAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_NotAssignable {
    rt::new_at(__location, ZoneVector_NotAssignable::new_initializer_list_NotAssignable(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_82df(
    __location: *mut ZoneVector_Trivial,
    __args: initializer_list_Trivial,
    __args_3: *mut Zone,
) -> *mut ZoneVector_Trivial {
    rt::new_at(__location, ZoneVector_Trivial::new_initializer_list_Trivial(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_AllocatedOperand_eae6(
    __location: *mut AllocatedOperand,
    __args: AllocatedOperand,
) -> *mut AllocatedOperand {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ConstantOperand_6019(__location: *mut ConstantOperand, __args: i32) -> *mut ConstantOperand {
    rt::new_at(__location, ConstantOperand::new(__args))
}

#[inline]
pub unsafe fn construct_at_FeedbackSource_bc80(
    __location: *mut FeedbackSource,
    __args: FeedbackSource,
) -> *mut FeedbackSource {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_140a(
    __location: *mut *mut *mut FrameStateDescriptor,
    __args: *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8427(
    __location: *mut *mut *mut FrameStateDescriptor,
    __args: *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_15a4(
    __location: *mut *mut FrameStateDescriptor,
    __args: *mut FrameStateDescriptor,
) -> *mut *mut FrameStateDescriptor {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9004(
    __location: *mut *mut *mut Instruction,
    __args: *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9781(
    __location: *mut *mut *mut Instruction,
    __args: *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Instruction_ptr_9e28(
    __location: *mut *mut Instruction,
    __args: *mut Instruction,
) -> *mut *mut Instruction {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_7273(
    __location: *mut InstructionOperand,
    __args: InstructionOperand,
) -> *mut InstructionOperand {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_BlockCompletion_c439(
    __location: *mut InstructionSequenceTest_BlockCompletion,
    __args: *const InstructionSequenceTest_BlockCompletion,
) -> *mut InstructionSequenceTest_BlockCompletion {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_LoopData_ab7d(
    __location: *mut InstructionSequenceTest_LoopData,
    __args: InstructionSequenceTest_LoopData,
) -> *mut InstructionSequenceTest_LoopData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e502(
    __location: *mut PersistentMap_i32_i32,
    __args: *mut Zone,
) -> *mut PersistentMap_i32_i32 {
    rt::new_at(__location, PersistentMap_i32_i32::new(__args, 0))
}

#[inline]
pub unsafe fn construct_at_Type_Type_Type_ptr(__location: *mut Type, __args: Type) -> *mut Type {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_ptr_f9d4(
    __location: *mut *mut crate::src::compiler::turboshaft::graph::Block,
    __args: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut *mut crate::src::compiler::turboshaft::graph::Block {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f86b(
    __location: *mut CatchScopeImpl_c43c,
    __args: *mut Assembler_GraphVisitor_edd0,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_c43c {
    rt::new_at(__location, CatchScopeImpl_c43c::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_8748(
    __location: *mut CatchScopeImpl_e4e8,
    __args: *mut Assembler_GraphVisitor_d67f,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_e4e8 {
    rt::new_at(__location, CatchScopeImpl_e4e8::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_cd85(
    __location: *mut CatchScopeImpl_f83c,
    __args: *mut Assembler_GraphVisitor_1320,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_f83c {
    rt::new_at(__location, CatchScopeImpl_f83c::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_0ab5(
    __location: *mut CatchScopeImpl_481a,
    __args: *mut Assembler_GraphVisitor_7f3a,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_481a {
    rt::new_at(__location, CatchScopeImpl_481a::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_83e3(
    __location: *mut CatchScopeImpl_86d1,
    __args: *mut Assembler_GraphVisitor_f472,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_86d1 {
    rt::new_at(__location, CatchScopeImpl_86d1::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_5d5e(
    __location: *mut CatchScopeImpl_88a7,
    __args: *mut Assembler_GraphVisitor_accf,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_88a7 {
    rt::new_at(__location, CatchScopeImpl_88a7::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_b243(
    __location: *mut CatchScopeImpl_65c0,
    __args: *mut Assembler_GraphVisitor_fe30,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_65c0 {
    rt::new_at(__location, CatchScopeImpl_65c0::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_4e68(
    __location: *mut CatchScopeImpl_c17a,
    __args: *mut Assembler_GraphVisitor_LoopPeelingReducer,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_c17a {
    rt::new_at(__location, CatchScopeImpl_c17a::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_645a(
    __location: *mut CatchScopeImpl_86a8,
    __args: *mut Assembler_GraphVisitor_04bb,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_86a8 {
    rt::new_at(__location, CatchScopeImpl_86a8::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_9ad3(
    __location: *mut CatchScopeImpl_6b64,
    __args: *mut Assembler_GraphVisitor_01e4,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_6b64 {
    rt::new_at(__location, CatchScopeImpl_6b64::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a9fa(
    __location: *mut CatchScopeImpl_d851,
    __args: *mut Assembler_GraphVisitor_4f84,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_d851 {
    rt::new_at(__location, CatchScopeImpl_d851::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_574a(
    __location: *mut CatchScopeImpl_a56d,
    __args: *mut Assembler_GraphVisitor_79d5,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_a56d {
    rt::new_at(__location, CatchScopeImpl_a56d::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_a3bf(
    __location: *mut CatchScopeImpl_b4a5,
    __args: *mut Assembler_GraphVisitor_f4d1,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_b4a5 {
    rt::new_at(__location, CatchScopeImpl_b4a5::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_b8eb(
    __location: *mut CatchScopeImpl_36f6,
    __args: *mut Assembler_GraphVisitor_d259,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_36f6 {
    rt::new_at(__location, CatchScopeImpl_36f6::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_0dfd(
    __location: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_df75(
    __location: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_94a1(
    __location: *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
    rt::new_at(__location, SnapshotTable_bool_KeyData_SnapshotData::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_3274(
    __location: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_5558(
    __location: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_2df2(
    __location: *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_i32_Data_SnapshotData {
    rt::new_at(__location, SnapshotTable_i32_Data_SnapshotData::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_767b(
    __location: *mut *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_ptr_5221(
    __location: *mut *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SnapshotData_8f1d(
    __location: *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_i32_SnapshotData {
    rt::new_at(__location, SnapshotTable_i32_SnapshotData::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_3cb6(
    __location: *mut *mut SnapshotTableEntry_bool_KeyData,
    __args: *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_8977(
    __location: *mut *mut SnapshotTableEntry_bool_KeyData,
    __args: *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_69bf(
    __location: *mut SnapshotTableEntry_bool_KeyData,
    __args: SnapshotTableEntry_bool_KeyData,
) -> *mut SnapshotTableEntry_bool_KeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e2f8(
    __location: *mut *mut SnapshotTableEntry_i32_Data,
    __args: *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5550(
    __location: *mut *mut SnapshotTableEntry_i32_Data,
    __args: *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5a9a(
    __location: *mut SnapshotTableEntry_i32_Data,
    __args: SnapshotTableEntry_i32_Data,
) -> *mut SnapshotTableEntry_i32_Data {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_7df7(
    __location: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __args: *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b24d(
    __location: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __args: *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_26a0(
    __location: *mut SnapshotTableEntry_i32_NoKeyData,
    __args: SnapshotTableEntry_i32_NoKeyData,
) -> *mut SnapshotTableEntry_i32_NoKeyData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_RegisterTransfer_8aa2(
    __location: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __args: BytecodeRegisterOptimizerTest_RegisterTransfer,
) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_GoldenCase_5c26(
    __location: *mut GoldenCase,
    __args: *mut string,
    __args_3: *mut string,
    __args_4: *mut i32,
) -> *mut GoldenCase {
    string::__Cr_ctor_string_ref_366d5(&raw mut (*__location).snippet, __args);
    string::__Cr_ctor_string_ref_366d5(&raw mut (*__location).expectation, __args_3);
    (*__location).line = *__args_4;
    __location
}

#[inline]
pub unsafe fn construct_at_GoldenCase_4264(__location: *mut GoldenCase, __args: *mut GoldenCase) -> *mut GoldenCase {
    GoldenCase::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TestCaseData_4a36(
    __location: *mut TestCaseData,
    __args: *const TestCaseData,
) -> *mut TestCaseData {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_StackEntry_b822(
    __location: *mut HAMT_i32_i32_Iterator__StackEntry,
    __args: HAMT_i32_i32_Iterator__StackEntry,
) -> *mut HAMT_i32_i32_Iterator__StackEntry {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_NodeType_95ec(__location: *mut NodeType, __args: NodeType) -> *mut NodeType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_19d2(
    __location: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
) -> *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner {
    rt::new_at(__location, crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner::new())
}

#[inline]
pub unsafe fn construct_at_Flag_Flag_Flag_ptr(__location: *mut Flag, __args: Flag) -> *mut Flag {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(
    __location: *mut *mut crate::src::regexp::regexp_nodes::Node,
    __args: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut *mut crate::src::regexp::regexp_nodes::Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Node_ptr_9030(
    __location: *mut *mut crate::src::regexp::regexp_nodes::Node,
    __args: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut *mut crate::src::regexp::regexp_nodes::Node {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d7fa(
    __location: *mut *mut InternalFieldData,
    __args: *mut InternalFieldData,
) -> *mut *mut InternalFieldData {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_aa13(
    __location: *mut *mut OneByteResource,
    __args: *mut OneByteResource,
) -> *mut *mut OneByteResource {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_285e(
    __location: *mut *mut TwoByteResource,
    __args: *mut TwoByteResource,
) -> *mut *mut TwoByteResource {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SourceFileMap_c510(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    SourceFileMap::torque_ctor_SourceFileMap_ref_aadbc(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BreakPoint_560b(
    __location: *mut BreakHandler_BreakPoint,
    __args: *const BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    rt::new_at(__location, BreakHandler_BreakPoint::new(__args))
}

#[inline]
pub unsafe fn construct_at_BreakpointValues_62f8(
    __location: *mut CollectValuesBreakHandler_BreakpointValues,
    __args: *const CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    CollectValuesBreakHandler_BreakpointValues::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_CompileResolver_1017(
    __location: *mut CompileResolver,
    __args: *mut CompilationStatus,
    __args_3: *mut string,
    __args_4: *mut crate::src::execution::isolate::Isolate,
    __args_5: *mut CppGCManaged_NativeModule_Ptr,
) -> *mut CompileResolver {
    rt::new_at(__location, CompileResolver::new(__args, __args_3, __args_4, __args_5))
}

#[inline]
pub unsafe fn construct_at_6ab0(
    __location: *mut DebugSideTableEntry,
    __args: *const DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    DebugSideTableEntry::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_edce(
    __location: *mut DebugSideTableEntry,
    __args: i32,
    __args_3: *mut vector_Value,
) -> *mut DebugSideTableEntry {
    rt::new_at(
        __location,
        DebugSideTableEntry::new_i32(__args, &mut rt::scoped(vector_Value::new_vector_Value_ref(__args_3)).0),
    )
}

#[inline]
pub unsafe fn construct_at_274a(
    __location: *mut DebugSideTableEntry,
    __args: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    rt::new_at(__location, DebugSideTableEntry::new(__args))
}

#[inline]
pub unsafe fn construct_at_JumpTablePatcher_f802(
    __location: *mut JumpTablePatcher,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
    __args_5: usize,
    __args_6: usize,
    __args_7: *mut Mutex,
) -> *mut JumpTablePatcher {
    JumpTablePatcher::ctor(__location, __args, __args_3, __args_4 as u32, __args_5, __args_6, __args_7);
    __location
}

#[inline]
pub unsafe fn construct_at_JumpTableRunner_4c51(
    __location: *mut JumpTableRunner,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
) -> *mut JumpTableRunner {
    JumpTableRunner::ctor(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1c37(
    __location: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    __args: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_2618(
    __location: *mut *mut MockPlatform_MockJobHandle,
    __args: *mut MockPlatform_MockJobHandle,
) -> *mut *mut MockPlatform_MockJobHandle {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_52ab(
    __location: *mut MockPlatform_MockTaskRunner,
) -> *mut MockPlatform_MockTaskRunner {
    *__location = rt::zeroed!(MockPlatform_MockTaskRunner);
    MockPlatform_MockTaskRunner::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_MockTaskRunner_81e6(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner {
    *__location =
        rt::zeroed!(crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner);
    crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_TestResolver_1461(
    __location: *mut TestResolver,
    __args: *mut atomic_i32,
) -> *mut TestResolver {
    rt::new_at(__location, TestResolver::new(__args))
}

#[inline]
pub unsafe fn construct_at_TestResolver_1bf8(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut CompilationState,
    __args_4: *mut string,
    __args_5: *mut Handle_WasmModuleObject,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver {
    rt::new_at(
        __location,
        crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver::new(
            __args, __args_3, __args_4, __args_5,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_9aaf(__location: *mut CodeSpaceWriteScope) -> *mut CodeSpaceWriteScope {
    CodeSpaceWriteScope::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_EmptyResolver_EmptyResolver_ptr(__location: *mut EmptyResolver) -> *mut EmptyResolver {
    rt::new_at(__location, EmptyResolver::new())
}

#[inline]
pub unsafe fn construct_at_FuzzBinopOp_9b7b(__location: *mut FuzzBinopOp, __args: FuzzBinopOp) -> *mut FuzzBinopOp {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MetricsRecorder_d11d(__location: *mut MetricsRecorder) -> *mut MetricsRecorder {
    rt::new_at(__location, MetricsRecorder::new())
}

#[inline]
pub unsafe fn construct_at_RefTypeKind_93f1(__location: *mut RefTypeKind, __args: RefTypeKind) -> *mut RefTypeKind {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TestResolver_TestResolver_ptr(
    __location: *mut WasmCompileHelper_TestResolver,
) -> *mut WasmCompileHelper_TestResolver {
    rt::new_at(__location, WasmCompileHelper_TestResolver::new())
}

#[inline]
pub unsafe fn construct_at_WasmElemSegment_ad59(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: SharedFlag,
    __args_4: IndependentHeapType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    rt::new_at(
        __location,
        WasmElemSegment::new_Status(
            __args,
            __args_3,
            __args_4.base.to_ValueType(),
            __args_5,
            __args_6 as u32,
            __args_7 as u32,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_WasmElemSegment_7a0e(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: SharedFlag,
    __args_4: ValueType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    rt::new_at(
        __location,
        WasmElemSegment::new_Status(__args, __args_3, __args_4, __args_5, __args_6 as u32, __args_7 as u32),
    )
}

#[inline]
pub unsafe fn construct_at_WasmMemory_ba68(__location: *mut WasmMemory, __args: *mut WasmMemory) -> *mut WasmMemory {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_WasmTable_43dc(__location: *mut WasmTable, __args: *mut WasmTable) -> *mut WasmTable {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_WasmTag_10ab(
    __location: *mut WasmTag,
    __args: *mut FunctionSig,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    rt::new_at(__location, WasmTag::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_FieldType_a21e(__location: *mut FieldType, __args: *const FieldType) -> *mut FieldType {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_FieldType_6ada(__location: *mut FieldType, __args: *mut FieldType) -> *mut FieldType {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Module_Module_Module_ptr(__location: *mut Module, __args: *mut Module) -> *mut Module {
    rt::new_at(__location, Module::new(__args))
}

#[inline]
pub unsafe fn construct_at_RecursionGroup_da8f(
    __location: *mut RecursionGroup,
    __args: *const RecursionGroup,
) -> *mut RecursionGroup {
    RecursionGroup::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_RecursionGroup_60ce(
    __location: *mut RecursionGroup,
    __args: *mut RecursionGroup,
) -> *mut RecursionGroup {
    rt::new_at(__location, RecursionGroup::new(__args))
}

#[inline]
pub unsafe fn construct_at_SubType_SubType_ref_SubType_ptr(
    __location: *mut SubType,
    __args: *const SubType,
) -> *mut SubType {
    SubType::test_ctor_SubType_ref_aeda5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_SubType_SubType_SubType_ptr(__location: *mut SubType, __args: *mut SubType) -> *mut SubType {
    SubType::test_ctor_SubType_ref_499f6(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_ValType_ValType_ref_ValType_ptr(
    __location: *mut ValType,
    __args: *const ValType,
) -> *mut ValType {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_ValType_ValType_ValType_ptr(__location: *mut ValType, __args: *mut ValType) -> *mut ValType {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_93ab(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
) -> *mut ThreadWithNewIsolate {
    rt::large_temp!(t_2, __Cr_function_fn_dd7c2);
    __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_eff64(
        t_2.p(),
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298::test_wasm_shared_engine_new_Lambda_ref_7a592(
            __args,
        ),
    );
    ThreadWithNewIsolate::ctor(__location, t_2.live());
    __location
}

#[inline]
pub unsafe fn construct_at_9f04(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
) -> *mut ThreadWithNewIsolate {
    rt::large_temp!(t_2, __Cr_function_fn_dd7c2);
    __Cr_function_fn_dd7c2::__Cr_ctor_Lambda_void_Lambda_647_03a71(
        t_2.p(),
        WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308::test_wasm_shared_engine_new_Lambda_ref_5723b(
            __args,
        ),
    );
    ThreadWithNewIsolate::ctor(__location, t_2.live());
    __location
}

#[inline]
pub unsafe fn construct_at_f936(
    __location: *mut WasmModuleCompiled,
    __args: *const WasmModuleCompiled,
) -> *mut WasmModuleCompiled {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_125e(
    __location: *mut WasmModuleDecoded,
    __args: *const WasmModuleDecoded,
) -> *mut WasmModuleDecoded {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_8631(
    __location: *mut WasmModuleInstantiated,
    __args: *const WasmModuleInstantiated,
) -> *mut WasmModuleInstantiated {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_a9a3(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_9c28a,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_9540(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_11a1(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_0eb16,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_c41a(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_49a3(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_61dc3,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_fdc1(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_5e82(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_dd431,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_7ed1(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_b152(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_276e7,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_23bf(__args_3),
        *__args_4,
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_f321(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_7f568,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_147f(__args_3),
        *__args_4,
        *__args_5 as usize,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_DefaultJobState_48b2(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_05ebb,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    DefaultJobState::ctor(
        __location,
        __args as *mut Platform,
        __Cr_unique_ptr_JobTask_1a2db::new_JobTest_dba0(__args_3),
        *__args_4,
        *__args_5 as usize,
    );
    __location
}

#[inline]
pub unsafe fn __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_1647a(
    __location: *mut ChunkSource_Chunk,
    __args: ChunkSource_Chunk,
) -> *mut ChunkSource_Chunk {
    __Cr_construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_35_2a3f6(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_3e758(
    __location: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
) -> *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_03575(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_8c229(__location: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda, __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda{
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_32bb3(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ef608(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_d9810(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c81e1(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
) -> *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_a3fe2(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad254(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_50218(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c51a9(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_f7b59(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_4dbb7(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_c91e1(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad1e6(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_b8c45(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_17822(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
) -> *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_0828a(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_201ad(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_e1ef4(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_48b81(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_ebb3e(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_46c18(
    __location: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
) -> *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_a2933(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_7b663(
    __location: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_37bb9(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c6965(
    __location: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
) -> *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445 {
    __Cr_construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_35_51c75(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_66b1b(
    __location: *mut Value,
    __args: *mut Value,
) -> *mut Value {
    __Cr_construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_35_6acff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Value_Value_ref_Value_ptr(__location: *mut Value, __args: *const Value) -> *mut Value {
    construct_at_Value_Value_ref_Value_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7322(
    __location: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
) -> *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter {
    construct_at_c58c(__location)
}

#[inline]
pub unsafe fn __construct_at_TestCase_96ad(
    __location: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase {
    construct_at_TestCase_4480(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_b07d(
    __location: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase {
    construct_at_TestCase_569b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_87c3(
    __location: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase {
    construct_at_TestCase_17e4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCase_caad(
    __location: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    __args: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) -> *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase {
    construct_at_TestCase_c6c2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Wrapped_Wrapped_ptr(
    __location: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
) -> *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped {
    construct_at_Wrapped_Wrapped_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_AnyInvocable_fn_d2d6(
    __location: *mut absl_AnyInvocable_fn_1c00c,
    __args: *mut absl_AnyInvocable_fn_1c00c,
) -> *mut absl_AnyInvocable_fn_1c00c {
    construct_at_AnyInvocable_fn_180c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i8_ptr_i8_ptr_ptr(__location: *mut *mut i8) -> *mut *mut i8 {
    construct_at_i8_ptr_i8_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_i8_u8_ref_i8_ptr(__location: *mut i8, __args: u8) -> *mut i8 {
    construct_at_i8_u8_ref_i8_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_string_ptr_fec5(
    __location: *mut *const string,
    __args: *const string,
) -> *mut *const string {
    construct_at_const_string_ptr_1674(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_58d6(
    __location: *mut *const MatcherDescriberInterface,
    __args: *const MatcherDescriberInterface,
) -> *mut *const MatcherDescriberInterface {
    construct_at_e5d1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4e06(__location: *mut *const TestInfo, __args: *const TestInfo) -> *mut *const TestInfo {
    construct_at_b960(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c0e5(
    __location: *mut *const SnapshotSourceScopeData,
    __args: *const SnapshotSourceScopeData,
) -> *mut *const SnapshotSourceScopeData {
    construct_at_617a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d4e4(
    __location: *mut *const CopyAssignable,
    __args: *const CopyAssignable,
) -> *mut *const CopyAssignable {
    construct_at_09ff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c756(
    __location: *mut *const HeapEntry,
    __args: *const HeapEntry,
) -> *mut *const HeapEntry {
    construct_at_9612(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a298(
    __location: *mut *const HeapGraphEdge,
    __args: *const HeapGraphEdge,
) -> *mut *const HeapGraphEdge {
    construct_at_4c09(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4f46(
    __location: *mut *const MoveAssignable,
    __args: *const MoveAssignable,
) -> *mut *const MoveAssignable {
    construct_at_ba0c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c8f6(
    __location: *mut *const NotAssignable,
    __args: *const NotAssignable,
) -> *mut *const NotAssignable {
    construct_at_579b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_64e1(__location: *mut *const Operator, __args: *const Operator) -> *mut *const Operator {
    construct_at_ecaf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0d4c(__location: *mut *const SubType, __args: *const SubType) -> *mut *const SubType {
    construct_at_0c28(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_void_ptr_4902(
    __location: *mut *const rt::c_void,
    __args: *const rt::c_void,
) -> *mut *const rt::c_void {
    construct_at_const_void_ptr_7722(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StackStartMarker_9d20(
    __location: *mut StackStartMarker,
    __args: StackStartMarker,
) -> *mut StackStartMarker {
    construct_at_StackStartMarker_8846(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_Block_Block_ptr(__location: *mut Block, __args: *mut Block) -> *mut Block {
    construct_at_Block_Block_Block_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_usize_Block_ptr(__location: *mut Block, __args: usize) -> *mut Block {
    construct_at_Block_usize_Block_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Allocation_7a06(
    __location: *mut TestAllocationSampler_Allocation,
    __args: TestAllocationSampler_Allocation,
) -> *mut TestAllocationSampler_Allocation {
    construct_at_Allocation_05f5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2f12(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
    __args: *const BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    construct_at_2af4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bf46(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    construct_at_a420(__location)
}

#[inline]
pub unsafe fn __construct_at_4397(
    __location: *mut BasicCrossThreadPersistent_GCed_69a7,
    __args: *mut BasicCrossThreadPersistent_GCed_69a7,
) -> *mut BasicCrossThreadPersistent_GCed_69a7 {
    construct_at_4fcb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3ecc(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __args: *const BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    construct_at_a359(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_43e2(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    construct_at_78a4(__location)
}

#[inline]
pub unsafe fn __construct_at_3955(
    __location: *mut BasicCrossThreadPersistent_GCed_e4e9,
    __args: *mut BasicCrossThreadPersistent_GCed_e4e9,
) -> *mut BasicCrossThreadPersistent_GCed_e4e9 {
    construct_at_98f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4683(
    __location: *mut BasicMember_GCed_50b4,
    __args: *mut BasicMember_GCed_50b4,
) -> *mut BasicMember_GCed_50b4 {
    construct_at_7243(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_21bf(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __args: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    construct_at_ce54(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9150(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    construct_at_9ff3(__location)
}

#[inline]
pub unsafe fn __construct_at_7931(
    __location: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    __args: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    construct_at_4c46(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cae4(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __args: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    construct_at_04db(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e73a(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    construct_at_6458(__location)
}

#[inline]
pub unsafe fn __construct_at_b07e(
    __location: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    __args: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    construct_at_3b03(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1cd6(
    __location: *mut BasicPersistent_GCed_131072_161b,
) -> *mut BasicPersistent_GCed_131072_161b {
    construct_at_7d95(__location)
}

#[inline]
pub unsafe fn __construct_at_8ca2(
    __location: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_240_StrongPersistentPolicy {
    construct_at_fea2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_71a5(
    __location: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
) -> *mut BasicPersistent_GCed_8_StrongPersistentPolicy {
    construct_at_ae13(__location)
}

#[inline]
pub unsafe fn __construct_at_b0d0(
    __location: *mut BasicPersistent_EphemeronKey_9f7d,
    __args: *mut BasicPersistent_EphemeronKey_9f7d,
) -> *mut BasicPersistent_EphemeronKey_9f7d {
    construct_at_d957(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f5a0(
    __location: *mut BasicPersistent_EphemeronKey_9f7d,
    __args: *mut EphemeronKey,
) -> *mut BasicPersistent_EphemeronKey_9f7d {
    construct_at_39ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestPlatform_3ba7(
    __location: *mut TestPlatform,
    __args: *mut unique_ptr_DelegatingTracingController,
) -> *mut TestPlatform {
    construct_at_TestPlatform_ab38(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CopyableAny_714f(
    __location: *mut CopyableAny,
    __args: *const CopyableAny,
) -> *mut CopyableAny {
    construct_at_CopyableAny_11b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CopyableAny_5543(
    __location: *mut CopyableAny,
    __args: *mut CopyableAny,
) -> *mut CopyableAny {
    construct_at_CopyableAny_9459(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_75fe(
    __location: *mut DictionaryEntry_string,
    __args: *const DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    construct_at_3a8d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_468a(
    __location: *mut DictionaryEntry_string,
    __args: *mut DictionaryEntry_string,
) -> *mut DictionaryEntry_string {
    construct_at_496a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c5ab(
    __location: *mut DictionaryEntry_vector_i32,
    __args: *const DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    construct_at_52f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_22b6(
    __location: *mut DictionaryEntry_vector_i32,
    __args: *mut DictionaryEntry_vector_i32,
) -> *mut DictionaryEntry_vector_i32 {
    construct_at_3b70(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b1fe(
    __location: *mut DictionaryEntry_vector_u8,
    __args: *const DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    construct_at_b21c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6e8d(
    __location: *mut DictionaryEntry_vector_u8,
    __args: *mut DictionaryEntry_vector_u8,
) -> *mut DictionaryEntry_vector_u8 {
    construct_at_51a7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_db42(
    __location: *mut DictionaryEntry_vector_u16,
    __args: *const DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    construct_at_c695(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_be2e(
    __location: *mut DictionaryEntry_vector_u16,
    __args: *mut DictionaryEntry_vector_u16,
) -> *mut DictionaryEntry_vector_u16 {
    construct_at_579f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_25eb(
    __location: *mut ElementOfImplCorpusType,
    __args: ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    construct_at_125f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ce0a(
    __location: *mut ElementOfImplCorpusType,
    __args: ElementOfImplCorpusType,
) -> *mut ElementOfImplCorpusType {
    construct_at_d249(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FilePathAndData_6868(
    __location: *mut FilePathAndData,
    __args: *mut FilePathAndData,
) -> *mut FilePathAndData {
    construct_at_FilePathAndData_0e82(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FuzzTest_ptr_5ac3(
    __location: *mut *mut FuzzTest,
    __args: *mut FuzzTest,
) -> *mut *mut FuzzTest {
    construct_at_FuzzTest_ptr_6ab7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FuzzTest_ptr_8915(
    __location: *mut *mut FuzzTest,
    __args: *mut FuzzTest,
) -> *mut *mut FuzzTest {
    construct_at_FuzzTest_ptr_3e3e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FuzzTest_48ef(
    __location: *mut FuzzTest,
    __args: *mut BasicTestInfo,
    __args_3: *mut absl_AnyInvocable_fn_ec2af,
) -> *mut FuzzTest {
    construct_at_FuzzTest_0e2f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Input_ptr_eee6(
    __location: *mut *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    construct_at_Input_ptr_409b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Input_ptr_7ed6(
    __location: *mut *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut *mut FuzzTestFuzzerImpl_Input {
    construct_at_Input_ptr_1f10(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Input_Input_ref_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *const FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    construct_at_Input_Input_ref_Input_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Input_Input_Input_ptr(
    __location: *mut FuzzTestFuzzerImpl_Input,
    __args: *mut FuzzTestFuzzerImpl_Input,
) -> *mut FuzzTestFuzzerImpl_Input {
    construct_at_Input_Input_Input_ptr(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_8b48c(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __Cr_construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_35_d816e(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_c2df3(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    __Cr_construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_35_9dc87(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Edge_Edge_Edge_ptr(
    __location: *mut RegexpDFA_Edge,
    __args: RegexpDFA_Edge,
) -> *mut RegexpDFA_Edge {
    construct_at_Edge_Edge_Edge_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_State_ref_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *const RegexpDFA_State,
) -> *mut RegexpDFA_State {
    construct_at_State_State_ref_State_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_State_ptr(__location: *mut RegexpDFA_State) -> *mut RegexpDFA_State {
    construct_at_State_State_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_State_State_State_ptr(
    __location: *mut RegexpDFA_State,
    __args: *mut RegexpDFA_State,
) -> *mut RegexpDFA_State {
    construct_at_State_State_State_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StateTransition_610e(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *const RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    construct_at_StateTransition_0db3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StateTransition_b91a(
    __location: *mut RegexpDFA_State_StateTransition,
    __args: *mut RegexpDFA_State_StateTransition,
) -> *mut RegexpDFA_State_StateTransition {
    construct_at_StateTransition_4390(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ThreadStackInfo_24dd(__location: *mut ThreadStackInfo) -> *mut ThreadStackInfo {
    construct_at_ThreadStackInfo_44de(__location)
}

#[inline]
pub unsafe fn __construct_at_ASTNode_ptr_b4dd(
    __location: *mut *mut ASTNode,
    __args: *mut ASTNode,
) -> *mut *mut ASTNode {
    construct_at_ASTNode_ptr_e242(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(
    __location: *mut ASTNode,
    __args: *const ASTNode,
) -> *mut ASTNode {
    construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ASTNode_ASTNode_ASTNode_ptr(
    __location: *mut ASTNode,
    __args: *mut ASTNode,
) -> *mut ASTNode {
    construct_at_ASTNode_ASTNode_ASTNode_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_3719(__location: *mut IRObject, __args: *const IRObject) -> *mut IRObject {
    construct_at_IRObject_ed33(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_cad2(__location: *mut IRObject, __args: *mut IRObject) -> *mut IRObject {
    construct_at_IRObject_ce52(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IRObject_IRObject_ptr(__location: *mut IRObject) -> *mut IRObject {
    construct_at_IRObject_IRObject_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_IRObject_IRObject_IRObject_ptr(
    __location: *mut IRObject,
    __args: *mut IRObject,
) -> *mut IRObject {
    construct_at_IRObject_IRObject_IRObject_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_u32_ref_i32_ptr(__location: *mut i32, __args: u32) -> *mut i32 {
    construct_at_i32_u32_ref_i32_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i32_usize_ref_i32_ptr(__location: *mut i32, __args: usize) -> *mut i32 {
    construct_at_i32_usize_ref_i32_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i64_i64_ref_i64_ptr(__location: *mut i64, __args: i64) -> *mut i64 {
    construct_at_i64_i64_ref_i64_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_ptr_ptr_da43(
    __location: *mut *mut *mut DFA_State,
    __args: *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    construct_at_State_ptr_ptr_5c7e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_ptr_ptr_e584(
    __location: *mut *mut *mut DFA_State,
    __args: *mut *mut DFA_State,
) -> *mut *mut *mut DFA_State {
    construct_at_State_ptr_ptr_d410(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_ptr_fe8a(
    __location: *mut *mut DFA_State,
    __args: *mut DFA_State,
) -> *mut *mut DFA_State {
    construct_at_State_ptr_e651(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_State_ptr_2f68(
    __location: *mut *mut DFA_State,
    __args: *mut DFA_State,
) -> *mut *mut DFA_State {
    construct_at_State_ptr_3e3d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Frame_Frame_Frame_ptr(__location: *mut Frame, __args: *mut Frame) -> *mut Frame {
    construct_at_Frame_Frame_Frame_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Frame_a8d9(__location: *mut Frame, __args: *mut *mut Regexp, __args_3: i32) -> *mut Frame {
    construct_at_Frame_c3c1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_InstCond_InstCond_ptr(__location: *mut InstCond) -> *mut InstCond {
    construct_at_InstCond_InstCond_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Thread_ptr_6df7(
    __location: *mut *mut NFA_Thread,
    __args: *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    construct_at_Thread_ptr_52c3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Thread_ptr_a19b(
    __location: *mut *mut NFA_Thread,
    __args: *mut NFA_Thread,
) -> *mut *mut NFA_Thread {
    construct_at_Thread_ptr_b205(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Thread_Thread_ptr(__location: *mut NFA_Thread) -> *mut NFA_Thread {
    construct_at_Thread_Thread_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Prefilter_ptr_986b(
    __location: *mut *mut Prefilter,
    __args: *mut Prefilter,
) -> *mut *mut Prefilter {
    construct_at_Prefilter_ptr_1bf4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Prefilter_ptr_Prefilter_ptr_ptr(__location: *mut *mut Prefilter) -> *mut *mut Prefilter {
    construct_at_Prefilter_ptr_Prefilter_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Prefilter_ptr_2286(
    __location: *mut *mut Prefilter,
    __args: *mut Prefilter,
) -> *mut *mut Prefilter {
    construct_at_Prefilter_ptr_fa34(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_ptr(__location: *mut PrefilterTree_Entry) -> *mut PrefilterTree_Entry {
    construct_at_Entry_Entry_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_Entry_ptr(
    __location: *mut PrefilterTree_Entry,
    __args: *mut PrefilterTree_Entry,
) -> *mut PrefilterTree_Entry {
    construct_at_Entry_Entry_Entry_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Inst_Inst_ptr(__location: *mut Prog_Inst) -> *mut Prog_Inst {
    construct_at_Inst_Inst_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_RE2_ptr_RE2_ptr_ref_RE2_ptr_ptr(
    __location: *mut *mut RE2,
    __args: *mut RE2,
) -> *mut *mut RE2 {
    construct_at_RE2_ptr_RE2_ptr_ref_RE2_ptr_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Regexp_ptr_Regexp_ptr_ptr(__location: *mut *mut Regexp) -> *mut *mut Regexp {
    construct_at_Regexp_ptr_Regexp_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Regexp_ptr_c291(__location: *mut *mut Regexp, __args: *mut Regexp) -> *mut *mut Regexp {
    construct_at_Regexp_ptr_4074(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RuneRange_03a4(__location: *mut RuneRange, __args: RuneRange) -> *mut RuneRange {
    construct_at_RuneRange_63af(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RuneRange_3159(__location: *mut RuneRange, __args: RuneRange) -> *mut RuneRange {
    construct_at_RuneRange_fbf2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Splice_d7b1(
    __location: *mut Splice,
    __args: *mut Regexp,
    __args_3: *mut *mut Regexp,
    __args_4: i32,
) -> *mut Splice {
    construct_at_Splice_f3cf(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9dde(
    __location: *mut *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    construct_at_db41(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c03d(
    __location: *mut *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut *mut WalkState_bool {
    construct_at_b133(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WalkState_bool_494b(
    __location: *mut WalkState_bool,
    __args: *mut WalkState_bool,
) -> *mut WalkState_bool {
    construct_at_WalkState_bool_3029(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_38c8(
    __location: *mut *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    construct_at_3e2f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d16b(
    __location: *mut *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut *mut WalkState_i32 {
    construct_at_909d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WalkState_i32_b48c(
    __location: *mut WalkState_i32,
    __args: *mut WalkState_i32,
) -> *mut WalkState_i32 {
    construct_at_WalkState_i32_2183(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f4e0(
    __location: *mut *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    construct_at_ba6b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8577(
    __location: *mut *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut *mut WalkState_Frag {
    construct_at_b44a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WalkState_Frag_c849(
    __location: *mut WalkState_Frag,
    __args: *mut WalkState_Frag,
) -> *mut WalkState_Frag {
    construct_at_WalkState_Frag_c3fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e1f4(
    __location: *mut *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    construct_at_9b73(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0a1a(
    __location: *mut *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut *mut WalkState_Info_ptr {
    construct_at_eb19(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_30dc(
    __location: *mut WalkState_Info_ptr,
    __args: *mut WalkState_Info_ptr,
) -> *mut WalkState_Info_ptr {
    construct_at_fb00(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d9fd(
    __location: *mut *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    construct_at_6511(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_62f5(
    __location: *mut *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut *mut WalkState_Regexp_ptr {
    construct_at_def8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4e5d(
    __location: *mut WalkState_Regexp_ptr,
    __args: *mut WalkState_Regexp_ptr,
) -> *mut WalkState_Regexp_ptr {
    construct_at_3aab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i16_i16_i16_ptr(__location: *mut i16, __args: i16) -> *mut i16 {
    construct_at_i16_i16_i16_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_i8_i8_ref_i8_ptr(__location: *mut i8, __args: i8) -> *mut i8 {
    construct_at_i8_i8_ref_i8_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a6fd(
    __location: *mut __hash_node_const_i8_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_3ee4,
    __args_4: *const i8,
) -> *mut __hash_node_const_i8_ptr_void_ptr {
    construct_at_c405(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_58f2(
    __location: *mut __hash_node_const_HeapEntry_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_c995,
    __args_4: *const HeapEntry,
) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
    construct_at_935c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9b8e(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    construct_at_caab(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_16f1(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_i32_i32,
) -> *mut __hash_node_54df {
    construct_at_a86f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_93d7(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    construct_at_5a37(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_6f46(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_const_i32_i32,
) -> *mut __hash_node_54df {
    construct_at_9b64(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1e20(
    __location: *mut __hash_node_54df,
    __args: usize,
    __args_3: allocator_9dfe,
    __args_4: pair_i32_i32,
) -> *mut __hash_node_54df {
    construct_at_31b6(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3107(
    __location: *mut __hash_node_5591,
    __args: usize,
    __args_3: allocator_ab4d,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_i32_ref_7cb02,
    __args_6: tuple,
) -> *mut __hash_node_5591 {
    construct_at_ecc1(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_9884(
    __location: *mut __hash_node_0dda,
    __args: i32,
    __args_3: allocator_a10f,
    __args_4: *mut pair_i8_ptr_bool,
) -> *mut __hash_node_0dda {
    construct_at_c291(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ba9d(
    __location: *mut __hash_node_7495,
    __args: usize,
    __args_3: allocator_5c83,
    __args_4: *mut pair_const_string_i32,
) -> *mut __hash_node_7495 {
    construct_at_deea(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1680(
    __location: *mut __hash_node_e83b,
    __args: i32,
    __args_3: allocator_5354,
    __args_4: *const i8,
    __args_5: *mut *mut rt::c_void,
) -> *mut __hash_node_e83b {
    construct_at_2e11(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_e2c2(
    __location: *mut __hash_node_5ff8,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: *mut string,
    __args_5: *mut usize,
) -> *mut __hash_node_5ff8 {
    construct_at_3d8c(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_1a50(
    __location: *mut __hash_node_55b8,
    __args: usize,
    __args_3: allocator_1011,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_55b8 {
    construct_at_b195(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_51f5(
    __location: *mut __hash_node_54bb,
    __args: usize,
    __args_3: allocator_1217,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_u32_ref_e6c8d,
    __args_6: tuple,
) -> *mut __hash_node_54bb {
    construct_at_a5bf(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_f5d9(
    __location: *mut __hash_node_3016,
    __args: usize,
    __args_3: allocator_9b15,
    __args_4: *mut pair_const_usize_string,
) -> *mut __hash_node_3016 {
    construct_at_af99(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d426(
    __location: *mut __hash_node_85c7,
    __args: usize,
    __args_3: allocator_ac17,
    __args_4: piecewise_construct_t,
    __args_5: tuple_Type_ref,
    __args_6: tuple,
) -> *mut __hash_node_85c7 {
    construct_at_8fe0(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_d18b(
    __location: *mut __hash_node_InlineCacheState_void_ptr,
    __args: usize,
    __args_3: allocator_5241,
    __args_4: InlineCacheState,
) -> *mut __hash_node_InlineCacheState_void_ptr {
    construct_at_2ecc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d184(
    __location: *mut __hash_node_OpIndex_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_OpIndex_void_ptr,
    __args_4: OpIndex,
) -> *mut __hash_node_OpIndex_void_ptr {
    construct_at_7979(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_50cc(
    __location: *mut __hash_node_NodeType_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_NodeType_void_ptr,
    __args_4: NodeType,
) -> *mut __hash_node_NodeType_void_ptr {
    construct_at_ee6b___hash_node_NodeType_void_ptr_ptr(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_14fe(
    __location: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __args: usize,
    __args_3: allocator_e69c,
    __args_4: *mut MockPlatform_MockJobHandle,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
    construct_at_9403(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b464(
    __location: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d,
    __args: usize,
    __args_3: allocator_bf54,
    __args_4: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
    construct_at_fe3a(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b049(
    __location: *mut __hash_node_CanonicalTypeIndex_void_ptr,
    __args: usize,
    __args_3: allocator_29d9,
    __args_4: CanonicalTypeIndex,
) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
    construct_at_eb57(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2eb0(
    __location: *mut __list_node_CopyableAny_void_ptr,
    __args: *mut __list_node_base_CopyableAny_void_ptr,
    __args_3: *mut __list_node_base_CopyableAny_void_ptr,
) -> *mut __list_node_CopyableAny_void_ptr {
    construct_at_4fc7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b973(
    __location: *mut __list_node_ElementOfImplCorpusType_void_ptr,
    __args: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
    __args_3: *mut __list_node_base_ElementOfImplCorpusType_void_ptr,
) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
    construct_at_a88e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2308(
    __location: *mut __list_node_i32_void_ptr,
    __args: *mut __list_node_base_i32_void_ptr,
    __args_3: *mut __list_node_base_i32_void_ptr,
) -> *mut __list_node_i32_void_ptr {
    construct_at_3ba3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_94ed(
    __location: *mut __list_node_261e,
    __args: *mut __list_node_base_d8c2,
    __args_3: *mut __list_node_base_d8c2,
) -> *mut __list_node_261e {
    construct_at_53d6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0120(
    __location: *mut __list_node_tuple_i8_void_ptr,
    __args: *mut __list_node_base_tuple_i8_void_ptr,
    __args_3: *mut __list_node_base_tuple_i8_void_ptr,
) -> *mut __list_node_tuple_i8_void_ptr {
    construct_at_f05a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_694b(
    __location: *mut __list_node_6b16,
    __args: *mut __list_node_base_091d,
    __args_3: *mut __list_node_base_091d,
) -> *mut __list_node_6b16 {
    construct_at_fc2f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cd6b(
    __location: *mut __list_node_ba5d,
    __args: *mut __list_node_base_d25b,
    __args_3: *mut __list_node_base_d25b,
) -> *mut __list_node_ba5d {
    construct_at_7243___list_node_ba5d_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d988(
    __location: *mut __list_node_4eab,
    __args: *mut __list_node_base_3c03,
    __args_3: *mut __list_node_base_3c03,
) -> *mut __list_node_4eab {
    construct_at_c6be(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_21ef(
    __location: *mut __list_node_df83,
    __args: *mut __list_node_base_9588,
    __args_3: *mut __list_node_base_9588,
) -> *mut __list_node_df83 {
    construct_at_adbc(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f62e(
    __location: *mut __list_node_3af6,
    __args: *mut __list_node_base_2b2d,
    __args_3: *mut __list_node_base_2b2d,
) -> *mut __list_node_3af6 {
    construct_at_2edf(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7411(
    __location: *mut __list_node_3656,
    __args: *mut __list_node_base_33ac,
    __args_3: *mut __list_node_base_33ac,
) -> *mut __list_node_3656 {
    construct_at_1bad(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d761(
    __location: *mut __list_node_ff9f,
    __args: *mut __list_node_base_7ef9,
    __args_3: *mut __list_node_base_7ef9,
) -> *mut __list_node_ff9f {
    construct_at_bf4e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_98b9(
    __location: *mut __list_node_6e62,
    __args: *mut __list_node_base_a542,
    __args_3: *mut __list_node_base_a542,
) -> *mut __list_node_6e62 {
    construct_at_dc01(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7add(
    __location: *mut __list_node_a585,
    __args: *mut __list_node_base_50e2,
    __args_3: *mut __list_node_base_50e2,
) -> *mut __list_node_a585 {
    construct_at_5c51(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e0f2(
    __location: *mut __list_node_cdb3,
    __args: *mut __list_node_base_3414,
    __args_3: *mut __list_node_base_3414,
) -> *mut __list_node_cdb3 {
    construct_at_39b8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b2b9(
    __location: *mut __list_node_usize_void_ptr,
    __args: *mut __list_node_base_usize_void_ptr,
    __args_3: *mut __list_node_base_usize_void_ptr,
) -> *mut __list_node_usize_void_ptr {
    construct_at_f5ca(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f7c5(
    __location: *mut __list_node_JumpTablePatcher_void_ptr,
    __args: *mut __list_node_base_JumpTablePatcher_void_ptr,
    __args_3: *mut __list_node_base_JumpTablePatcher_void_ptr,
) -> *mut __list_node_JumpTablePatcher_void_ptr {
    construct_at_effd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6cc6(
    __location: *mut __list_node_JumpTableRunner_void_ptr,
    __args: *mut __list_node_base_JumpTableRunner_void_ptr,
    __args_3: *mut __list_node_base_JumpTableRunner_void_ptr,
) -> *mut __list_node_JumpTableRunner_void_ptr {
    construct_at_fd9e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4ef7(
    __location: *mut __list_node_ThreadWithNewIsolate_void_ptr,
    __args: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
    __args_3: *mut __list_node_base_ThreadWithNewIsolate_void_ptr,
) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
    construct_at_3a4b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b71a(
    __location: *mut __tree_node_e37d,
    __args: allocator_7a9c,
    __args_3: *const CopyAssignable,
) -> *mut __tree_node_e37d {
    construct_at_9b66(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_85bc(
    __location: *mut __tree_node_2327,
    __args: allocator_154b,
    __args_3: *const MoveAssignable,
) -> *mut __tree_node_2327 {
    construct_at_600f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_831c(
    __location: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
    __args: allocator_0d14,
    __args_3: *const NotAssignable,
) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
    construct_at_f16c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3a7a(
    __location: *mut __tree_node_BasePage_ptr_void_ptr,
    __args: allocator_1c61,
    __args_3: *mut BasePage,
) -> *mut __tree_node_BasePage_ptr_void_ptr {
    construct_at_42fa(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8146(
    __location: *mut __tree_node_f64_void_ptr,
    __args: allocator___tree_node_f64_void_ptr,
    __args_3: f64,
) -> *mut __tree_node_f64_void_ptr {
    construct_at_75f2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9567(
    __location: *mut __tree_node_f32_void_ptr,
    __args: allocator___tree_node_f32_void_ptr,
    __args_3: f32,
) -> *mut __tree_node_f32_void_ptr {
    construct_at_89ab(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8c61(
    __location: *mut __tree_node_i32_void_ptr,
    __args: allocator___tree_node_i32_void_ptr,
    __args_3: i32,
) -> *mut __tree_node_i32_void_ptr {
    construct_at_2164(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6b44(
    __location: *mut __tree_node_i32_void_ptr,
    __args: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
    __args_3: i32,
) -> *mut __tree_node_i32_void_ptr {
    construct_at_1178(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c3b4(
    __location: *mut __tree_node_i64_void_ptr,
    __args: allocator___tree_node_i64_void_ptr,
    __args_3: i64,
) -> *mut __tree_node_i64_void_ptr {
    construct_at_f0d8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5d4a(
    __location: *mut __tree_node_isize_void_ptr,
    __args: allocator___tree_node_isize_void_ptr,
    __args_3: isize,
) -> *mut __tree_node_isize_void_ptr {
    construct_at_05ed(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d731(
    __location: *mut __tree_node_isize_void_ptr,
    __args: allocator___tree_node_isize_void_ptr,
    __args_3: isize,
) -> *mut __tree_node_isize_void_ptr {
    construct_at_1ed5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_67d7(
    __location: *mut __tree_node_RuneRange_void_ptr,
    __args: allocator___tree_node_RuneRange_void_ptr,
    __args_3: RuneRange,
) -> *mut __tree_node_RuneRange_void_ptr {
    construct_at_23b5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e8f2(
    __location: *mut __tree_node_RuneRange_void_ptr,
    __args: allocator___tree_node_RuneRange_void_ptr,
    __args_3: RuneRange,
) -> *mut __tree_node_RuneRange_void_ptr {
    construct_at_13cb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8932(
    __location: *mut __tree_node_i16_void_ptr,
    __args: allocator___tree_node_i16_void_ptr,
    __args_3: i16,
) -> *mut __tree_node_i16_void_ptr {
    construct_at_a863___tree_node_i16_void_ptr_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_99bd(
    __location: *mut __tree_node_i8_void_ptr,
    __args: allocator___tree_node_i8_void_ptr,
    __args_3: i8,
) -> *mut __tree_node_i8_void_ptr {
    construct_at_6999(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_29f4(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_e57f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9d67(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_aeff(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_51ba(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_a074(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_9216(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: __Cr_tuple_i32_ref_2c637,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_2096(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0ede(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: __Cr_tuple_i32_ref_42602,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_c05d(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_4dc8(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_0dc6(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7d49(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: allocator_dba3,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_0bf8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1ef9(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: *mut ZoneAllocator_5546,
    __args_3: i32,
    __args_4: i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_d12c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4d0c(
    __location: *mut __tree_node___value_type_i32_i32_void_ptr,
    __args: *mut ZoneAllocator_5546,
    __args_3: pair_const_i32_i32,
) -> *mut __tree_node___value_type_i32_i32_void_ptr {
    construct_at_27e2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4fe7(
    __location: *mut __tree_node___value_type_i32_string_void_ptr,
    __args: allocator_d23a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    construct_at_a0d7(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6e01(
    __location: *mut __tree_node___value_type_i32_string_void_ptr,
    __args: allocator_d23a,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_7cb02,
    __args_5: tuple,
) -> *mut __tree_node___value_type_i32_string_void_ptr {
    construct_at_87f1(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8444(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: i32,
    __args_4: u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    construct_at_5f19(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1aea(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: pair_const_i32_u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    construct_at_4fe9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1b22(
    __location: *mut __tree_node___value_type_i32_u32_void_ptr,
    __args: *mut ZoneAllocator_5bdf,
    __args_3: i32,
    __args_4: u32,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    construct_at_2461(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8116(
    __location: *mut __tree_node_d46e,
    __args: allocator_e7c9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_d46e {
    construct_at_e7d6(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_060e(
    __location: *mut __tree_node_d46e,
    __args: allocator_e7c9,
    __args_3: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut __tree_node_d46e {
    construct_at_fedd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_444e(
    __location: *mut __tree_node_24d6,
    __args: allocator_8295,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_24d6 {
    construct_at_cadd(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5164(
    __location: *mut __tree_node_caf4,
    __args: allocator_c204,
    __args_3: *mut pair_i32_Constant,
) -> *mut __tree_node_caf4 {
    construct_at_32f9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2efe(
    __location: *mut __tree_node_54d3,
    __args: allocator_0e9e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_i32_ref_42602,
    __args_5: tuple,
) -> *mut __tree_node_54d3 {
    construct_at_7ec6(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6614(
    __location: *mut __tree_node_54d3,
    __args: allocator_0e9e,
    __args_3: pair_const_i32_Block_ptr,
) -> *mut __tree_node_54d3 {
    construct_at_2954(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_138e(
    __location: *mut __tree_node_40e4,
    __args: allocator_856a,
    __args_3: *mut pair_string_Value,
) -> *mut __tree_node_40e4 {
    construct_at_6d8f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1312(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    construct_at_d4cd(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6832(
    __location: *mut __tree_node___value_type_string_i32_void_ptr,
    __args: allocator_ef50,
    __args_3: *mut pair_const_string_i32,
) -> *mut __tree_node___value_type_string_i32_void_ptr {
    construct_at_bd0f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c39e(
    __location: *mut __tree_node_f348,
    __args: allocator_c820,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_f348 {
    construct_at_c095(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fabc(
    __location: *mut __tree_node_e372,
    __args: allocator_176d,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_e372 {
    construct_at_8b1f(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_aa4f(
    __location: *mut __tree_node_7ddf,
    __args: allocator_3e41,
    __args_3: *const string,
    __args_4: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut __tree_node_7ddf {
    construct_at_b6ce(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_465f(
    __location: *mut __tree_node_8d84,
    __args: allocator_5891,
    __args_3: *mut string,
    __args_4: *mut Global_Module,
) -> *mut __tree_node_8d84 {
    construct_at_011e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_bb88(
    __location: *mut __tree_node_977d,
    __args: allocator_f882,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_977d {
    construct_at_8301(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_38f5(
    __location: *mut __tree_node_977d,
    __args: allocator_f882,
    __args_3: *mut pair_const_string_CapturedOperation,
) -> *mut __tree_node_977d {
    construct_at_b9e7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0a61(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    construct_at_9303(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b95d(
    __location: *mut __tree_node_ce73,
    __args: allocator_36cd,
    __args_3: *mut pair_string_CanonicalTypeIndex,
) -> *mut __tree_node_ce73 {
    construct_at_4851(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4a4c(
    __location: *mut __tree_node___value_type_u32_i32_void_ptr,
    __args: allocator_6c41,
    __args_3: pair_const_u32_i32,
) -> *mut __tree_node___value_type_u32_i32_void_ptr {
    construct_at_8915(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_20cb(
    __location: *mut __tree_node_fa79,
    __args: allocator_0769,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_u32_ref_e6c8d,
    __args_5: tuple,
) -> *mut __tree_node_fa79 {
    construct_at_8154(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2a0a(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator_8435,
    __args_3: piecewise_construct_t,
    __args_4: tuple_usize_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    construct_at_d335(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2307(
    __location: *mut __tree_node___value_type_usize_bool_void_ptr,
    __args: allocator_8435,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_usize_ref_70780,
    __args_5: tuple,
) -> *mut __tree_node___value_type_usize_bool_void_ptr {
    construct_at_e86d(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_8727(
    __location: *mut __tree_node_1750,
    __args: allocator_94d0,
    __args_3: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut __tree_node_1750 {
    construct_at_a064(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e6b8(
    __location: *mut __tree_node_1750,
    __args: allocator_94d0,
    __args_3: usize,
    __args_4: *mut MoveOnlyType_usize,
) -> *mut __tree_node_1750 {
    construct_at_56bc(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_08b4(
    __location: *mut __tree_node_b088,
    __args: allocator_88eb,
    __args_3: *mut pair_const_CrashKeyId_string,
) -> *mut __tree_node_b088 {
    construct_at_32dc(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_83c5(
    __location: *mut __tree_node_dc66,
    __args: allocator_2c6d,
    __args_3: piecewise_construct_t,
    __args_4: tuple_UseCounterFeature_ref,
    __args_5: tuple,
) -> *mut __tree_node_dc66 {
    construct_at_75bc(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fd21(
    __location: *mut __tree_node_1bd3,
    __args: allocator_ef4a,
    __args_3: pair_const_MachineRepresentation_i32,
) -> *mut __tree_node_1bd3 {
    construct_at_9aac(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a186(
    __location: *mut __tree_node_1bd3,
    __args: allocator_ef4a,
    __args_3: MachineRepresentation,
    __args_4: i32,
) -> *mut __tree_node_1bd3 {
    construct_at_2f18(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9246(
    __location: *mut __tree_node_0594,
    __args: allocator_87bb,
    __args_3: piecewise_construct_t,
    __args_4: tuple_MachineRepresentation_ref,
    __args_5: tuple,
) -> *mut __tree_node_0594 {
    construct_at_2d88(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_03ac(
    __location: *mut __tree_node_0594,
    __args: allocator_87bb,
    __args_3: MachineRepresentation,
    __args_4: *mut vector_AllocatedOperand,
) -> *mut __tree_node_0594 {
    construct_at_9960(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_686d(
    __location: *mut __tree_node_5996,
    __args: allocator_6e99,
    __args_3: piecewise_construct_t,
    __args_4: tuple_MachineRepresentation_ref,
    __args_5: tuple,
) -> *mut __tree_node_5996 {
    construct_at_86cb(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_d2f8(
    __location: *mut __tree_node_5996,
    __args: allocator_6e99,
    __args_3: MachineRepresentation,
    __args_4: *mut vector_ConstantOperand,
) -> *mut __tree_node_5996 {
    construct_at_7abd(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5990(
    __location: *mut __tree_node_4573,
    __args: allocator_910e,
    __args_3: pair_998d,
) -> *mut __tree_node_4573 {
    construct_at_e52c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0604(
    __location: *mut __tree_node___value_type_Key_Key_void_ptr,
    __args: allocator_0e19,
    __args_3: *const pair_const_Key_Key,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    construct_at_79f2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_bb4d(
    __location: *mut __tree_node___value_type_Key_Key_void_ptr,
    __args: allocator_0e19,
    __args_3: piecewise_construct_t,
    __args_4: tuple_Key_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_Key_Key_void_ptr {
    construct_at_04d3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6a60(
    __location: *mut __tree_node_3c58,
    __args: allocator_e324,
    __args_3: *const pair_const_ShuffleKey_6bb4,
) -> *mut __tree_node_3c58 {
    construct_at_2f16(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9ef4(
    __location: *mut __tree_node_3c58,
    __args: allocator_e324,
    __args_3: piecewise_construct_t,
    __args_4: tuple_ShuffleKey_ref,
    __args_5: tuple,
) -> *mut __tree_node_3c58 {
    construct_at_bb83(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_23ad(
    __location: *mut __tree_node_u8_void_ptr,
    __args: allocator___tree_node_u8_void_ptr,
    __args_3: u8,
) -> *mut __tree_node_u8_void_ptr {
    construct_at_031d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a824(
    __location: *mut __tree_node_u32_void_ptr,
    __args: allocator___tree_node_u32_void_ptr,
    __args_3: u32,
) -> *mut __tree_node_u32_void_ptr {
    construct_at_1716(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_531a(
    __location: *mut __tree_node_u64_void_ptr,
    __args: allocator___tree_node_u64_void_ptr,
    __args_3: u64,
) -> *mut __tree_node_u64_void_ptr {
    construct_at_0962(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b739(
    __location: *mut __tree_node_usize_void_ptr,
    __args: allocator___tree_node_usize_void_ptr,
    __args_3: usize,
) -> *mut __tree_node_usize_void_ptr {
    construct_at_aca0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4a00(
    __location: *mut __tree_node_usize_void_ptr,
    __args: StrongRootAllocator___tree_node_usize_void_ptr,
    __args_3: usize,
) -> *mut __tree_node_usize_void_ptr {
    construct_at_b796(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_163c(
    __location: *mut __tree_node_u16_void_ptr,
    __args: allocator___tree_node_u16_void_ptr,
    __args_3: u16,
) -> *mut __tree_node_u16_void_ptr {
    construct_at_470c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ab80(
    __location: *mut __tree_node_NormalPage_ptr_void_ptr,
    __args: allocator_b59d,
    __args_3: *mut NormalPage,
) -> *mut __tree_node_NormalPage_ptr_void_ptr {
    construct_at_6ce2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8ce5(
    __location: *mut __tree_node_PositionTableEntry_void_ptr,
    __args: allocator_b7cd,
    __args_3: PositionTableEntry,
) -> *mut __tree_node_PositionTableEntry_void_ptr {
    construct_at_0ff5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1e3a(
    __location: *mut __tree_node_Tagged_Smi_void_ptr,
    __args: allocator___tree_node_Tagged_Smi_void_ptr,
    __args_3: Tagged_Smi,
) -> *mut __tree_node_Tagged_Smi_void_ptr {
    construct_at_4bb0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1d77(
    __location: *mut __tree_node_InstructionOperand_void_ptr,
    __args: allocator_570f,
    __args_3: InstructionOperand,
) -> *mut __tree_node_InstructionOperand_void_ptr {
    construct_at_da9a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0856(
    __location: *mut __tree_node_Node_ptr_void_ptr,
    __args: allocator___tree_node_Node_ptr_void_ptr,
    __args_3: *mut Node,
) -> *mut __tree_node_Node_ptr_void_ptr {
    construct_at_06e6___tree_node_Node_ptr_void_ptr_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d69c(
    __location: *mut __tree_node_OpIndex_void_ptr,
    __args: allocator___tree_node_OpIndex_void_ptr,
    __args_3: OpIndex,
) -> *mut __tree_node_OpIndex_void_ptr {
    construct_at_7da0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9e9c(
    __location: *mut crate::test_::unittests::copies::lib::__tree::__tree_node_Node_ptr_void_ptr,
    __args: crate::test_::unittests::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
    __args_3: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut crate::test_::unittests::copies::lib::__tree::__tree_node_Node_ptr_void_ptr {
    construct_at_5e15(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dd06(
    __location: *mut __tree_node_void_ptr_void_ptr,
    __args: allocator___tree_node_void_ptr_void_ptr,
    __args_3: *mut rt::c_void,
) -> *mut __tree_node_void_ptr_void_ptr {
    construct_at_0cc8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1663(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_0,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_5c10(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cc91(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_2ca7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_89ca(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_1,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_6fe2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_885e(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_1,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_29fb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8653(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_2,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_b6fd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d27d(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_2,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_5e29(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a24e(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_3,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_9e8a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_afce(
    __location: *mut __union_1_0_CopyableAny_8e33,
    __args: in_place_index_t_3,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_8e33 {
    construct_at_8048(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_93bf(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_0,
    __args_3: *const CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_01d7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2ec4(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_1e6c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a0df(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_1,
    __args_3: *const tuple_list_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_0a82(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5139(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_list_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_e53a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b1aa(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_2,
    __args_3: *const tuple_list_tuple_string_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_071a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8d40(
    __location: *mut __union_1_0_CopyableAny_6f70,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut __union_1_0_CopyableAny_6f70 {
    construct_at_7a98(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_58c7(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_a1c4 {
    construct_at_14ce(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_74d2(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_a1c4 {
    construct_at_090e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a498(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_1,
    __args_3: *const list_ff33,
) -> *mut __union_1_0_a1c4 {
    construct_at_0e7f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0ebd(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut __union_1_0_a1c4 {
    construct_at_559f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5c2b(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_2,
    __args_3: *const list_tuple_i8,
) -> *mut __union_1_0_a1c4 {
    construct_at_dd2c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5ea9(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut __union_1_0_a1c4 {
    construct_at_7677(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2ef6(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_3,
    __args_3: *const vector_u8,
) -> *mut __union_1_0_a1c4 {
    construct_at_de58(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9ef7(
    __location: *mut __union_1_0_a1c4,
    __args: in_place_index_t_3,
    __args_3: *mut vector_u8,
) -> *mut __union_1_0_a1c4 {
    construct_at_14c2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0506(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_19a5 {
    construct_at_1317(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7e44(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_1_0_19a5 {
    construct_at_c063(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d518(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_1,
    __args_3: *const list_ff33,
) -> *mut __union_1_0_19a5 {
    construct_at_ddd1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_32aa(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut __union_1_0_19a5 {
    construct_at_5954(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c7c3(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_2,
    __args_3: *const list_tuple_i8,
) -> *mut __union_1_0_19a5 {
    construct_at_138e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8c86(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut __union_1_0_19a5 {
    construct_at_05af(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_10cd(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_3,
    __args_3: *const __Cr_vector_u16_afb8d,
) -> *mut __union_1_0_19a5 {
    construct_at_d3d5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f71f(
    __location: *mut __union_1_0_19a5,
    __args: in_place_index_t_3,
    __args_3: *mut __Cr_vector_u16_afb8d,
) -> *mut __union_1_0_19a5 {
    construct_at_0c61(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3384(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_959e {
    construct_at_ee6b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2a87(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
) -> *mut __union_1_0_monostate_959e {
    construct_at_8c77(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a1dc(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_959e {
    construct_at_1359(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a033(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *const vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    construct_at_ad6f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f08a(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *mut vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    construct_at_c13f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0fc9(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_1,
    __args_3: *mut vector_Edge,
) -> *mut __union_1_0_monostate_959e {
    construct_at_ef7c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_093f(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: *const vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    construct_at_a200(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_18f0(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
) -> *mut __union_1_0_monostate_959e {
    construct_at_b7f2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_612d(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: initializer_list_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    construct_at_98cd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a9ef(
    __location: *mut __union_1_0_monostate_959e,
    __args: in_place_index_t_2,
    __args_3: *mut vector_ASTNode,
) -> *mut __union_1_0_monostate_959e {
    construct_at_233e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1faa(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_684b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5db9(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_0,
    __args_3: monostate,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_18a3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_300c(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
    __args_3: usize,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_33fb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0144(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_da16(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_93c1(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_1,
    __args_3: usize,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_de9d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_20d1(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
    __args_3: f64,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_a35f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cb18(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
    __args_3: f64,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_f932(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b8f0(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_2,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_a206(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3d2c(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
    __args_3: *const string,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_d8d1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c01d(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_111e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f65e(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_3,
    __args_3: *mut string,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_16e4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9e41(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
    __args_3: *const vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_1570(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3b8e(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_a75c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c10f(
    __location: *mut __union_1_0_monostate_3ca4,
    __args: in_place_index_t_4,
    __args_3: *mut vector_IRObject,
) -> *mut __union_1_0_monostate_3ca4 {
    construct_at_a133(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4eba(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_0,
    __args_3: *const tuple_4b37,
) -> *mut __union_1_0_88a5 {
    construct_at_f083(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_50f2(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_4b37,
) -> *mut __union_1_0_88a5 {
    construct_at_3045(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3281(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_1,
    __args_3: *const tuple_a178,
) -> *mut __union_1_0_88a5 {
    construct_at_02f2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a4af(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_a178,
) -> *mut __union_1_0_88a5 {
    construct_at_c1b5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0b0d(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_2,
    __args_3: *const tuple_07ea,
) -> *mut __union_1_0_88a5 {
    construct_at_870a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_28c0(
    __location: *mut __union_1_0_88a5,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_07ea,
) -> *mut __union_1_0_88a5 {
    construct_at_dc9c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6616(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_0,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_4f25(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_45ef(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_7aed(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_625f(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_1,
    __args_3: *const tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_454b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e0c2(
    __location: *mut __union_1_0_48b1,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_7018,
) -> *mut __union_1_0_48b1 {
    construct_at_648b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_04e7(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_0,
    __args_3: *const FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_b26d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_de23(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_0,
    __args_3: *mut FunctionType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_d96d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_84aa(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_1,
    __args_3: *const StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_f72a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8122(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_1,
    __args_3: *mut StructType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_7f04(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_92b6(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_2,
    __args_3: *const ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_ba37(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_649d(
    __location: *mut __union_1_0_FunctionType_3b3d,
    __args: in_place_index_t_2,
    __args_3: *mut ArrayType,
) -> *mut __union_1_0_FunctionType_3b3d {
    construct_at_c607(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8b71(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_0,
    __args_3: i8,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    construct_at_936a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9b85(
    __location: *mut __union_0_0_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_i8_ElementOfImplCorpusType {
    construct_at_fdde(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1094(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    construct_at_2d62___union_0_0_47b5_ptr(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6de9(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_47b5 {
    construct_at_7f38(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_fe4f(
    __location: *mut __union_0_0_47b5,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_cefd,
) -> *mut __union_0_0_47b5 {
    construct_at_3c1a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dc73(
    __location: *mut __union_0_0_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_ElementOfImplCorpusType_i32 {
    construct_at_9fa6(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9332(
    __location: *mut __union_0_0_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_1,
    __args_3: i32,
) -> *mut __union_0_0_ElementOfImplCorpusType_i32 {
    construct_at_abde(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_48e4(
    __location: *mut __union_0_0_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut __union_0_0_ElementOfImplCorpusType_u32 {
    construct_at_edc1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_16e4(
    __location: *mut __union_0_0_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_1,
    __args_3: u32,
) -> *mut __union_0_0_ElementOfImplCorpusType_u32 {
    construct_at_87c1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d56f(
    __location: *mut __union_0_0_d626,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_8365,
) -> *mut __union_0_0_d626 {
    construct_at_bb2e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_107c(
    __location: *mut __union_0_0_d626,
    __args: in_place_index_t_1,
    __args_3: tuple_tuple_ElementOfImplCorpusType,
) -> *mut __union_0_0_d626 {
    construct_at_68cc(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8167(
    __location: *mut __union_0_0_Flag_Flag,
    __args: in_place_index_t_0,
    __args_3: Flag,
) -> *mut __union_0_0_Flag_Flag {
    construct_at_eba2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c7a5(
    __location: *mut __union_0_0_Flag_Flag,
    __args: in_place_index_t_1,
    __args_3: Flag,
) -> *mut __union_0_0_Flag_Flag {
    construct_at_f654(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e52d(
    __location: *mut __union_0_0_GenericKind_u32,
    __args: in_place_index_t_0,
    __args_3: GenericKind,
) -> *mut __union_0_0_GenericKind_u32 {
    construct_at_538f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_array_i32_4_aa3c(__location: *mut array_i32_4, __args: array_i32_4) -> *mut array_i32_4 {
    construct_at_array_i32_4_79e1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_array_u8_16_3114(__location: *mut array_u8_16, __args: array_u8_16) -> *mut array_u8_16 {
    construct_at_array_u8_16_a590(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_975a(
    __location: *mut __Cr_function_fn_61ee7,
    __args: *const __Cr_function_fn_61ee7,
) -> *mut __Cr_function_fn_61ee7 {
    construct_at_function_fn_b9de(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_6bd2(
    __location: *mut __Cr_function_fn_61ee7,
    __args: *mut __Cr_function_fn_61ee7,
) -> *mut __Cr_function_fn_61ee7 {
    construct_at_function_fn_af32(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_5fa1(
    __location: *mut __Cr_function_fn_cb320,
    __args: *const __Cr_function_fn_cb320,
) -> *mut __Cr_function_fn_cb320 {
    construct_at_function_fn_8b32(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_e0c3(
    __location: *mut __Cr_function_fn_cb320,
    __args: *mut __Cr_function_fn_cb320,
) -> *mut __Cr_function_fn_cb320 {
    construct_at_function_fn_8eb9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_2bf7(
    __location: *mut __Cr_function_fn_53e4b,
    __args: *const __Cr_function_fn_53e4b,
) -> *mut __Cr_function_fn_53e4b {
    construct_at_function_fn_f35b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_10ad(
    __location: *mut __Cr_function_fn_53e4b,
    __args: *mut __Cr_function_fn_53e4b,
) -> *mut __Cr_function_fn_53e4b {
    construct_at_function_fn_4852(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_ac5e(
    __location: *mut __Cr_function_fn_c3274,
    __args: *const __Cr_function_fn_c3274,
) -> *mut __Cr_function_fn_c3274 {
    construct_at_function_fn_5c9a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_292c(
    __location: *mut __Cr_function_fn_c3274,
    __args: *mut __Cr_function_fn_c3274,
) -> *mut __Cr_function_fn_c3274 {
    construct_at_function_fn_84a3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_c7e0(
    __location: *mut __Cr_function_fn_d075e,
    __args: *const __Cr_function_fn_d075e,
) -> *mut __Cr_function_fn_d075e {
    construct_at_function_fn_c5e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_1ac8(
    __location: *mut __Cr_function_fn_d075e,
    __args: *mut __Cr_function_fn_d075e,
) -> *mut __Cr_function_fn_d075e {
    construct_at_function_fn_6cf5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_ff84(
    __location: *mut __Cr_function_fn_44151,
    __args: *const __Cr_function_fn_44151,
) -> *mut __Cr_function_fn_44151 {
    construct_at_function_fn_93a3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_b138(
    __location: *mut __Cr_function_fn_44151,
    __args: *mut __Cr_function_fn_44151,
) -> *mut __Cr_function_fn_44151 {
    construct_at_function_fn_db19(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_3960(
    __location: *mut __Cr_function_fn_2293d,
    __args: *const __Cr_function_fn_2293d,
) -> *mut __Cr_function_fn_2293d {
    construct_at_function_fn_5b76(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_208a(
    __location: *mut __Cr_function_fn_2293d,
    __args: *mut __Cr_function_fn_2293d,
) -> *mut __Cr_function_fn_2293d {
    construct_at_function_fn_dd70(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_3684(
    __location: *mut __Cr_function_fn_44904,
    __args: *const __Cr_function_fn_44904,
) -> *mut __Cr_function_fn_44904 {
    construct_at_function_fn_5463(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_7d39(
    __location: *mut __Cr_function_fn_44904,
    __args: *mut __Cr_function_fn_44904,
) -> *mut __Cr_function_fn_44904 {
    construct_at_function_fn_1f93(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_029f(
    __location: *mut __Cr_function_fn_8ea33,
    __args: *const __Cr_function_fn_8ea33,
) -> *mut __Cr_function_fn_8ea33 {
    construct_at_function_fn_2221(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_80f3(
    __location: *mut __Cr_function_fn_8ea33,
    __args: *mut __Cr_function_fn_8ea33,
) -> *mut __Cr_function_fn_8ea33 {
    construct_at_function_fn_3998(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_3ac0(
    __location: *mut __Cr_function_fn_b0ec5,
    __args: *const __Cr_function_fn_b0ec5,
) -> *mut __Cr_function_fn_b0ec5 {
    construct_at_function_fn_7396(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_42e0(
    __location: *mut __Cr_function_fn_b0ec5,
    __args: *mut __Cr_function_fn_b0ec5,
) -> *mut __Cr_function_fn_b0ec5 {
    construct_at_function_fn_e09d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_db06(
    __location: *mut __Cr_function_fn_6353b,
    __args: *const __Cr_function_fn_6353b,
) -> *mut __Cr_function_fn_6353b {
    construct_at_function_fn_8b4a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_a630(
    __location: *mut __Cr_function_fn_6353b,
    __args: *mut __Cr_function_fn_6353b,
) -> *mut __Cr_function_fn_6353b {
    construct_at_function_fn_5b50(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_bb2e(
    __location: *mut __Cr_function_fn_3ce79,
    __args: *const __Cr_function_fn_3ce79,
) -> *mut __Cr_function_fn_3ce79 {
    construct_at_function_fn_b56b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_8833(
    __location: *mut __Cr_function_fn_3ce79,
    __args: *mut __Cr_function_fn_3ce79,
) -> *mut __Cr_function_fn_3ce79 {
    construct_at_function_fn_e901(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_ac26(
    __location: *mut __Cr_function_fn_46dd3,
    __args: *const __Cr_function_fn_46dd3,
) -> *mut __Cr_function_fn_46dd3 {
    construct_at_function_fn_f601(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_a8c2(
    __location: *mut __Cr_function_fn_46dd3,
    __args: *mut __Cr_function_fn_46dd3,
) -> *mut __Cr_function_fn_46dd3 {
    construct_at_function_fn_eee4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_6268(
    __location: *mut __Cr_function_fn_cff63,
    __args: *const __Cr_function_fn_cff63,
) -> *mut __Cr_function_fn_cff63 {
    construct_at_function_fn_1740(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_8c64(
    __location: *mut __Cr_function_fn_cff63,
    __args: *mut __Cr_function_fn_cff63,
) -> *mut __Cr_function_fn_cff63 {
    construct_at_function_fn_6838(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_3471(
    __location: *mut __Cr_function_fn_af6cc,
    __args: *const __Cr_function_fn_af6cc,
) -> *mut __Cr_function_fn_af6cc {
    construct_at_function_fn_0080(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_238e(
    __location: *mut __Cr_function_fn_af6cc,
    __args: *mut __Cr_function_fn_af6cc,
) -> *mut __Cr_function_fn_af6cc {
    construct_at_function_fn_b423(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_3265(
    __location: *mut __Cr_function_fn_12625,
    __args: *const __Cr_function_fn_12625,
) -> *mut __Cr_function_fn_12625 {
    construct_at_function_fn_9602(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_1ca9(
    __location: *mut __Cr_function_fn_12625,
    __args: *mut __Cr_function_fn_12625,
) -> *mut __Cr_function_fn_12625 {
    construct_at_function_fn_c1d4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_58d0(
    __location: *mut __Cr_function_fn_bb03d,
    __args: *const __Cr_function_fn_bb03d,
) -> *mut __Cr_function_fn_bb03d {
    construct_at_function_fn_fd00(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_2b93(
    __location: *mut __Cr_function_fn_bb03d,
    __args: *mut __Cr_function_fn_bb03d,
) -> *mut __Cr_function_fn_bb03d {
    construct_at_function_fn_bba6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_5276(
    __location: *mut __Cr_function_fn_a9089,
    __args: *const __Cr_function_fn_a9089,
) -> *mut __Cr_function_fn_a9089 {
    construct_at_function_fn_a607(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_4ac2(
    __location: *mut __Cr_function_fn_a9089,
    __args: *mut __Cr_function_fn_a9089,
) -> *mut __Cr_function_fn_a9089 {
    construct_at_function_fn_0441(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_CopyableAny_d636(
    __location: *mut list_CopyableAny,
    __args: *const list_CopyableAny,
) -> *mut list_CopyableAny {
    construct_at_list_CopyableAny_f857(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_CopyableAny_d657(
    __location: *mut list_CopyableAny,
    __args: *mut list_CopyableAny,
) -> *mut list_CopyableAny {
    construct_at_list_CopyableAny_cb15(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dcd9(
    __location: *mut list_ElementOfImplCorpusType,
    __args: *const list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    construct_at_87d9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fbee(
    __location: *mut list_ElementOfImplCorpusType,
    __args: *mut list_ElementOfImplCorpusType,
) -> *mut list_ElementOfImplCorpusType {
    construct_at_ecec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_i32_c99a(__location: *mut list_i32, __args: *const list_i32) -> *mut list_i32 {
    construct_at_list_i32_5440(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_i32_list_i32_list_i32_ptr(
    __location: *mut list_i32,
    __args: *mut list_i32,
) -> *mut list_i32 {
    construct_at_list_i32_list_i32_list_i32_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_tuple_i8_5756(
    __location: *mut list_tuple_i8,
    __args: *const list_tuple_i8,
) -> *mut list_tuple_i8 {
    construct_at_list_tuple_i8_92f2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_list_tuple_i8_3136(
    __location: *mut list_tuple_i8,
    __args: *mut list_tuple_i8,
) -> *mut list_tuple_i8 {
    construct_at_list_tuple_i8_68b0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f149(__location: *mut list_db77, __args: *const list_db77) -> *mut list_db77 {
    construct_at_12bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9ab7(__location: *mut list_db77, __args: *mut list_db77) -> *mut list_db77 {
    construct_at_e81a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3db4(
    __location: *mut list_tuple_ElementOfImplCorpusType_u8,
    __args: *const list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    construct_at_7b36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c6d5(
    __location: *mut list_tuple_ElementOfImplCorpusType_u8,
    __args: *mut list_tuple_ElementOfImplCorpusType_u8,
) -> *mut list_tuple_ElementOfImplCorpusType_u8 {
    construct_at_fa35(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_46de(__location: *mut list_6dd3, __args: *const list_6dd3) -> *mut list_6dd3 {
    construct_at_1cd2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5b1c(__location: *mut list_6dd3, __args: *mut list_6dd3) -> *mut list_6dd3 {
    construct_at_cc91(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cffc(
    __location: *mut list_tuple_string_CopyableAny,
    __args: *const list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    construct_at_b76d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4144(
    __location: *mut list_tuple_string_CopyableAny,
    __args: *mut list_tuple_string_CopyableAny,
) -> *mut list_tuple_string_CopyableAny {
    construct_at_1803(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e02a(__location: *mut list_ff33, __args: *const list_ff33) -> *mut list_ff33 {
    construct_at_5749(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c745(__location: *mut list_ff33, __args: *mut list_ff33) -> *mut list_ff33 {
    construct_at_491d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f6e6(__location: *mut list_98dd, __args: *const list_98dd) -> *mut list_98dd {
    construct_at_3c85(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bfdc(__location: *mut list_98dd, __args: *mut list_98dd) -> *mut list_98dd {
    construct_at_250e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b245(__location: *mut list_c7b7, __args: *const list_c7b7) -> *mut list_c7b7 {
    construct_at_ddac(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a897(__location: *mut list_c7b7, __args: *mut list_c7b7) -> *mut list_c7b7 {
    construct_at_f40a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9dea(__location: *mut list_c801, __args: *const list_c801) -> *mut list_c801 {
    construct_at_435b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_663c(__location: *mut list_c801, __args: *mut list_c801) -> *mut list_c801 {
    construct_at_13fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d773(
    __location: *mut list_tuple_u8_ElementOfImplCorpusType,
    __args: *const list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    construct_at_88c3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4ba2(
    __location: *mut list_tuple_u8_ElementOfImplCorpusType,
    __args: *mut list_tuple_u8_ElementOfImplCorpusType,
) -> *mut list_tuple_u8_ElementOfImplCorpusType {
    construct_at_953e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7413(__location: *mut list_24c3, __args: *const list_24c3) -> *mut list_24c3 {
    construct_at_0d2f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_de13(__location: *mut list_24c3, __args: *mut list_24c3) -> *mut list_24c3 {
    construct_at_c3b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_map_i32_i32_map_i32_i32_ptr(__location: *mut map_i32_i32) -> *mut map_i32_i32 {
    construct_at_map_i32_i32_map_i32_i32_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_map_i32_i32_1b3f(
    __location: *mut map_i32_i32,
    __args: *mut map_i32_i32,
) -> *mut map_i32_i32 {
    construct_at_map_i32_i32_9a97(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_optional_ASTNode_dcd5(
    __location: *mut optional_ASTNode,
    __args: *mut optional_ASTNode,
) -> *mut optional_ASTNode {
    construct_at_optional_ASTNode_dd0f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_optional_i32_optional_i32_ptr(__location: *mut optional_i32) -> *mut optional_i32 {
    construct_at_optional_i32_optional_i32_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_0407(
    __location: *mut pair_FastTypeIdType_fn,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) -> *mut pair_FastTypeIdType_fn {
    construct_at_c13d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_841f(
    __location: *mut pair_FastTypeIdType_fn,
    __args: pair_FastTypeIdType_fn,
) -> *mut pair_FastTypeIdType_fn {
    construct_at_92bd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ee11(
    __location: *mut pair_const_FastTypeIdType_fn,
    __args: FastTypeIdType,
    __args_3: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
) -> *mut pair_const_FastTypeIdType_fn {
    construct_at_64da(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_84e0(
    __location: *mut pair_const_FastTypeIdType_fn,
    __args: pair_const_FastTypeIdType_fn,
) -> *mut pair_const_FastTypeIdType_fn {
    construct_at_361b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_36e8(
    __location: *mut pair_const_i8_ptr_const_i8_ptr,
    __args: pair_const_i8_ptr_const_i8_ptr,
) -> *mut pair_const_i8_ptr_const_i8_ptr {
    construct_at_782c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_34e0(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    construct_at_32e7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_be26(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    construct_at_6c26(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6590(
    __location: *mut pair_const_i32_i32,
    __args: pair_const_i32_i32,
) -> *mut pair_const_i32_i32 {
    construct_at_6aac(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c073(
    __location: *mut pair_const_i32_i32,
    __args: pair_i32_i32,
) -> *mut pair_const_i32_i32 {
    construct_at_3529(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_24e2(
    __location: *mut pair_const_i32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: __Cr_tuple_i32_ref_2c637,
) -> *mut pair_const_i32_i32 {
    construct_at_5c67(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8866(
    __location: *mut pair_const_i32_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: __Cr_tuple_i32_ref_42602,
) -> *mut pair_const_i32_i32 {
    construct_at_1040(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b939(
    __location: *mut pair_const_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_const_i32_i32 {
    construct_at_7d35(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ec59(
    __location: *mut pair_const_i32_i32,
    __args: pair_const_i32_i32,
) -> *mut pair_const_i32_i32 {
    construct_at_7f21(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_06c5(
    __location: *mut pair_const_i32_i32,
    __args: pair_i32_i32,
) -> *mut pair_const_i32_i32 {
    construct_at_4766(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a176(
    __location: *mut pair_const_i32_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_string {
    construct_at_5917(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_febd(
    __location: *mut pair_const_i32_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_string {
    construct_at_acd7(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ccaf(
    __location: *mut pair_const_i32_vector_ASTNode_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_vector_ASTNode_ptr {
    construct_at_d123(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9e79(
    __location: *mut pair_const_i32_vector_ASTNode_ptr,
    __args: *mut pair_const_i32_vector_ASTNode_ptr,
) -> *mut pair_const_i32_vector_ASTNode_ptr {
    construct_at_8275(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_03af(
    __location: *mut pair_const_i32_u32,
    __args: i32,
    __args_3: u32,
) -> *mut pair_const_i32_u32 {
    construct_at_0efa(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c66d(
    __location: *mut pair_const_i32_u32,
    __args: pair_const_i32_u32,
) -> *mut pair_const_i32_u32 {
    construct_at_0ea4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_696a(
    __location: *mut pair_const_i32_u32,
    __args: i32,
    __args_3: u32,
) -> *mut pair_const_i32_u32 {
    construct_at_4aa4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ea4b(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    construct_at_f3c9(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f055(
    __location: *mut pair_const_i32_MoveOnlyType_i32,
    __args: *mut pair_const_i32_MoveOnlyType_i32,
) -> *mut pair_const_i32_MoveOnlyType_i32 {
    construct_at_5e20(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8744(
    __location: *mut pair_const_i32_MutablePage_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_MutablePage_ptr {
    construct_at_85c6(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_03e2(
    __location: *mut pair_const_i32_Constant,
    __args: *mut pair_i32_Constant,
) -> *mut pair_const_i32_Constant {
    construct_at_2903(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1fce(
    __location: *mut pair_const_i32_Block_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_const_i32_Block_ptr {
    construct_at_da95(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d29e(
    __location: *mut pair_const_i32_Block_ptr,
    __args: pair_const_i32_Block_ptr,
) -> *mut pair_const_i32_Block_ptr {
    construct_at_0787(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d43f(
    __location: *mut pair_const_i32_String16,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_7cb02,
    __args_4: tuple,
) -> *mut pair_const_i32_String16 {
    construct_at_b974(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3c64(
    __location: *mut pair_const_string_Value,
    __args: *mut pair_string_Value,
) -> *mut pair_const_string_Value {
    construct_at_6161(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2ba9(
    __location: *mut pair_const_string_bool,
    __args: *mut pair_i8_ptr_bool,
) -> *mut pair_const_string_bool {
    construct_at_4f63(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9f1f(
    __location: *mut pair_const_string_i32,
    __args: *mut pair_const_string_i32,
) -> *mut pair_const_string_i32 {
    construct_at_03a9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6d0f(
    __location: *mut pair_const_string_pair_fn_fn,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple_fn_ref_fn_ref,
) -> *mut pair_const_string_pair_fn_fn {
    construct_at_0dcb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1bc1(
    __location: *mut pair_const_string_pair_fn_fn,
    __args: *mut pair_const_string_pair_fn_fn,
) -> *mut pair_const_string_pair_fn_fn {
    construct_at_06e6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f216(
    __location: *mut pair_const_string_f1fd,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_const_string_f1fd {
    construct_at_1365(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5bca(
    __location: *mut pair_const_string_f1fd,
    __args: *mut pair_const_string_f1fd,
) -> *mut pair_const_string_f1fd {
    construct_at_9225(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bb40(
    __location: *mut pair_const_string_9b1d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_9b1d {
    construct_at_924d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a708(
    __location: *mut pair_const_string_unique_ptr_Entry,
    __args: *const i8,
    __args_3: *mut *mut rt::c_void,
) -> *mut pair_const_string_unique_ptr_Entry {
    construct_at_0262(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b6ed(
    __location: *mut pair_const_string_5cdf,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_5cdf {
    construct_at_068c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5f4e(
    __location: *mut pair_const_string_usize,
    __args: *mut string,
    __args_3: *mut usize,
) -> *mut pair_const_string_usize {
    construct_at_4a30(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3476(
    __location: *mut pair_const_string_ExportSnapshot,
    __args: *const string,
    __args_3: *mut ModuleGraphTest_ExportSnapshot,
) -> *mut pair_const_string_ExportSnapshot {
    construct_at_0a0d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_909f(
    __location: *mut pair_const_string_Global_Module,
    __args: *mut string,
    __args_3: *mut Global_Module,
) -> *mut pair_const_string_Global_Module {
    construct_at_8b0c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_eda1(
    __location: *mut pair_const_string_CapturedOperation,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CapturedOperation {
    construct_at_2ef2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f3c2(
    __location: *mut pair_const_string_CapturedOperation,
    __args: *mut pair_const_string_CapturedOperation,
) -> *mut pair_const_string_CapturedOperation {
    construct_at_cd26(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_20e3(
    __location: *mut pair_const_string_CachedKey,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_CachedKey {
    construct_at_41d1(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_dac3(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    construct_at_05a7_pair_const_string_JsonValue_ptr(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_74f0(
    __location: *mut pair_const_string_CanonicalTypeIndex,
    __args: *mut pair_string_CanonicalTypeIndex,
) -> *mut pair_const_string_CanonicalTypeIndex {
    construct_at_c894(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3bbd(
    __location: *mut pair_const_u32_i32,
    __args: pair_const_u32_i32,
) -> *mut pair_const_u32_i32 {
    construct_at_d353(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2294(
    __location: *mut pair_const_u32_BranchHintMap,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_e6c8d,
    __args_4: tuple,
) -> *mut pair_const_u32_BranchHintMap {
    construct_at_5289(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1ed7(
    __location: *mut pair_const_u32_CompilationPriority,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_u32_ref_e6c8d,
    __args_4: tuple,
) -> *mut pair_const_u32_CompilationPriority {
    construct_at_dd63(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1b7d(
    __location: *mut pair_const_usize_bool,
    __args: piecewise_construct_t,
    __args_3: tuple_usize_ref,
    __args_4: tuple,
) -> *mut pair_const_usize_bool {
    construct_at_91fb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5b0f(
    __location: *mut pair_const_usize_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_usize_ref_70780,
    __args_4: tuple,
) -> *mut pair_const_usize_bool {
    construct_at_5929(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1191(
    __location: *mut pair_const_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_const_usize_i32 {
    construct_at_b7db(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e29f(
    __location: *mut pair_const_usize_i32,
    __args: pair_const_usize_i32,
) -> *mut pair_const_usize_i32 {
    construct_at_ce16(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7bf8(
    __location: *mut pair_const_usize_string,
    __args: *mut pair_const_usize_string,
) -> *mut pair_const_usize_string {
    construct_at_fd91(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_24e7(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: *mut pair_const_usize_MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    construct_at_ff44(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ae30(
    __location: *mut pair_const_usize_MoveOnlyType_usize,
    __args: usize,
    __args_3: *mut MoveOnlyType_usize,
) -> *mut pair_const_usize_MoveOnlyType_usize {
    construct_at_91ca(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d17f(
    __location: *mut pair_const_CrashKeyId_string,
    __args: *mut pair_const_CrashKeyId_string,
) -> *mut pair_const_CrashKeyId_string {
    construct_at_4cbc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_28c4(
    __location: *mut pair_const_UseCounterFeature_i32,
    __args: pair_const_UseCounterFeature_i32,
) -> *mut pair_const_UseCounterFeature_i32 {
    construct_at_ea46(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f0a4(
    __location: *mut pair_const_UseCounterFeature_i32,
    __args: piecewise_construct_t,
    __args_3: tuple_UseCounterFeature_ref,
    __args_4: tuple,
) -> *mut pair_const_UseCounterFeature_i32 {
    construct_at_8343(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_da99(
    __location: *mut pair_7fba,
    __args: SnapshotScopeId,
    __args_3: *mut SnapshotSourceScopeData,
) -> *mut pair_7fba {
    construct_at_d5f3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d772(__location: *mut pair_7fba, __args: pair_7fba) -> *mut pair_7fba {
    construct_at_c74c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0bf0(
    __location: *mut pair_const_MachineRepresentation_i32,
    __args: pair_const_MachineRepresentation_i32,
) -> *mut pair_const_MachineRepresentation_i32 {
    construct_at_aaf4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f62c(
    __location: *mut pair_const_MachineRepresentation_i32,
    __args: MachineRepresentation,
    __args_3: i32,
) -> *mut pair_const_MachineRepresentation_i32 {
    construct_at_9d5e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6590_pair_362a_ptr(
    __location: *mut pair_362a,
    __args: piecewise_construct_t,
    __args_3: tuple_MachineRepresentation_ref,
    __args_4: tuple,
) -> *mut pair_362a {
    construct_at_e7d8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_67cf(
    __location: *mut pair_362a,
    __args: MachineRepresentation,
    __args_3: *mut vector_AllocatedOperand,
) -> *mut pair_362a {
    construct_at_307e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_05c4(
    __location: *mut pair_0841,
    __args: piecewise_construct_t,
    __args_3: tuple_MachineRepresentation_ref,
    __args_4: tuple,
) -> *mut pair_0841 {
    construct_at_3b39(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_002a(
    __location: *mut pair_0841,
    __args: MachineRepresentation,
    __args_3: *mut vector_ConstantOperand,
) -> *mut pair_0841 {
    construct_at_79fc(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b67a(
    __location: *mut pair_const_Type_i32,
    __args: piecewise_construct_t,
    __args_3: tuple_Type_ref,
    __args_4: tuple,
) -> *mut pair_const_Type_i32 {
    construct_at_f1d1(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f773(__location: *mut pair_ad1f, __args: pair_998d) -> *mut pair_ad1f {
    construct_at_df98(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_100f(
    __location: *mut pair_const_Key_Key,
    __args: *const pair_const_Key_Key,
) -> *mut pair_const_Key_Key {
    construct_at_718f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_75e7(
    __location: *mut pair_const_Key_Key,
    __args: piecewise_construct_t,
    __args_3: tuple_Key_ref,
    __args_4: tuple,
) -> *mut pair_const_Key_Key {
    construct_at_6e48(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3b19(
    __location: *mut pair_const_ShuffleKey_6bb4,
    __args: *const pair_const_ShuffleKey_6bb4,
) -> *mut pair_const_ShuffleKey_6bb4 {
    construct_at_93f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a625(
    __location: *mut pair_const_ShuffleKey_6bb4,
    __args: piecewise_construct_t,
    __args_3: tuple_ShuffleKey_ref,
    __args_4: tuple,
) -> *mut pair_const_ShuffleKey_6bb4 {
    construct_at_3f85(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2638(
    __location: *mut pair_HeapObjectHeader_ptr_bool,
    __args: *mut HeapObjectHeader,
    __args_3: bool,
) -> *mut pair_HeapObjectHeader_ptr_bool {
    construct_at_5db3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_f64_usize_2736(
    __location: *mut pair_f64_usize,
    __args: pair_f64_usize,
) -> *mut pair_f64_usize {
    construct_at_pair_f64_usize_5f0c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_f64_usize_8380(
    __location: *mut pair_f64_usize,
    __args: f64,
    __args_3: i32,
) -> *mut pair_f64_usize {
    construct_at_pair_f64_usize_1fa9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_i32_i32_f153(
    __location: *mut pair_i32_i32,
    __args: i32,
    __args_3: i32,
) -> *mut pair_i32_i32 {
    construct_at_pair_i32_i32_27ef(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d686(
    __location: *mut pair_i32_vector_ASTNode_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_i32_ref_42602,
    __args_4: tuple,
) -> *mut pair_i32_vector_ASTNode_ptr {
    construct_at_a7a8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_4c5e(
    __location: *mut pair_i32_vector_ASTNode_ptr,
    __args: *mut pair_i32_vector_ASTNode_ptr,
) -> *mut pair_i32_vector_ASTNode_ptr {
    construct_at_175c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4a07(
    __location: *mut pair_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_State_ptr_i32 {
    construct_at_b51a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_37a7(
    __location: *mut pair_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_State_ptr_i32 {
    construct_at_5878(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_44f3(
    __location: *mut pair_State_ptr_i32,
    __args: pair_State_ptr_i32,
) -> *mut pair_State_ptr_i32 {
    construct_at_67be(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_97e4(
    __location: *mut pair_const_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_const_State_ptr_i32 {
    construct_at_8cb5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c24c(
    __location: *mut pair_const_State_ptr_i32,
    __args: *mut DFA_State,
    __args_3: i32,
) -> *mut pair_const_State_ptr_i32 {
    construct_at_a25c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8b70(
    __location: *mut pair_const_State_ptr_i32,
    __args: pair_const_State_ptr_i32,
) -> *mut pair_const_State_ptr_i32 {
    construct_at_c59b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c7a7(
    __location: *mut pair_Regexp_ptr_i32,
    __args: *mut Regexp,
    __args_3: i32,
) -> *mut pair_Regexp_ptr_i32 {
    construct_at_00ee(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_02ed(
    __location: *mut pair_Regexp_ptr_i32,
    __args: pair_Regexp_ptr_i32,
) -> *mut pair_Regexp_ptr_i32 {
    construct_at_6ee8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_89d9(
    __location: *mut pair_const_Regexp_ptr_i32,
    __args: *mut Regexp,
    __args_3: i32,
) -> *mut pair_const_Regexp_ptr_i32 {
    construct_at_20f4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2695(
    __location: *mut pair_const_Regexp_ptr_i32,
    __args: pair_const_Regexp_ptr_i32,
) -> *mut pair_const_Regexp_ptr_i32 {
    construct_at_475e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_168c(
    __location: *mut pair_span_const_u8_9d38,
    __args: *mut pair_span_const_u8_9d38,
) -> *mut pair_span_const_u8_9d38 {
    construct_at_f180(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_08e2(
    __location: *mut pair_string_Regexp_ptr,
    __args: *mut string,
    __args_3: *mut *mut Regexp,
) -> *mut pair_string_Regexp_ptr {
    construct_at_7802(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_58d5(
    __location: *mut pair_string_pair_fn_fn,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple_fn_ref_fn_ref,
) -> *mut pair_string_pair_fn_fn {
    construct_at_3df8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ff57(
    __location: *mut pair_string_pair_fn_fn,
    __args: *mut pair_string_pair_fn_fn,
) -> *mut pair_string_pair_fn_fn {
    construct_at_6bb5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_28bc(
    __location: *mut pair_string_string,
    __args: *const [i8; 5],
    __args_3: *const [i8; 5],
) -> *mut pair_string_string {
    construct_at_5c81(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f701(
    __location: *mut pair_string_unique_ptr_MoveOnlyAny,
    __args: piecewise_construct_t,
    __args_3: tuple_string_view_ref,
    __args_4: tuple,
) -> *mut pair_string_unique_ptr_MoveOnlyAny {
    construct_at_63ba(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_354d(
    __location: *mut pair_string_unique_ptr_MoveOnlyAny,
    __args: *mut pair_string_unique_ptr_MoveOnlyAny,
) -> *mut pair_string_unique_ptr_MoveOnlyAny {
    construct_at_75e1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8382(
    __location: *mut pair_string_usize,
    __args: *const pair_string_usize,
) -> *mut pair_string_usize {
    construct_at_55f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cdbf(
    __location: *mut pair_string_ByteSize,
    __args: *const pair_string_ByteSize,
) -> *mut pair_string_ByteSize {
    construct_at_e23c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6535(
    __location: *mut pair_unique_ptr_Task_TimeTicks,
    __args: *mut __Cr_unique_ptr_Task_abff1,
    __args_3: *mut TimeTicks,
) -> *mut pair_unique_ptr_Task_TimeTicks {
    construct_at_5347(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5fd2(
    __location: *mut pair_vector_i32_vector_i32,
    __args: *const pair_vector_i32_vector_i32,
) -> *mut pair_vector_i32_vector_i32 {
    construct_at_0f6a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b333(__location: *mut pair_3bd7, __args: *const pair_3bd7) -> *mut pair_3bd7 {
    construct_at_c1af(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_u32_string_7e62(
    __location: *mut pair_u32_string,
    __args: u32,
    __args_3: *mut string,
) -> *mut pair_u32_string {
    construct_at_pair_u32_string_f6f4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_usize_i32_8518(
    __location: *mut pair_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_usize_i32 {
    construct_at_pair_usize_i32_f2db(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_pair_usize_i32_8cf1(
    __location: *mut pair_usize_i32,
    __args: pair_usize_i32,
) -> *mut pair_usize_i32 {
    construct_at_pair_usize_i32_d0ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_usize_i32_873c(
    __location: *mut pair_usize_i32,
    __args: usize,
    __args_3: i32,
) -> *mut pair_usize_i32 {
    construct_at_pair_usize_i32_2628(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a135(
    __location: *mut pair_SnapshotScopeId_18ff,
    __args: SnapshotScopeId,
    __args_3: *mut SnapshotSourceScopeData,
) -> *mut pair_SnapshotScopeId_18ff {
    construct_at_c5ce(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ec54(
    __location: *mut pair_SnapshotScopeId_18ff,
    __args: pair_SnapshotScopeId_18ff,
) -> *mut pair_SnapshotScopeId_18ff {
    construct_at_fc2d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5f8e(
    __location: *mut pair_LocationOperand_LocationOperand,
    __args: LocationOperand,
    __args_3: LocationOperand,
) -> *mut pair_LocationOperand_LocationOperand {
    construct_at_96ee(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_bb80(
    __location: *mut pair_fn_const_void_ptr,
    __args: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
    __args_3: *const rt::c_void,
) -> *mut pair_fn_const_void_ptr {
    construct_at_47ff(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_13cd(
    __location: *mut shared_ptr_ExpectationBase,
    __args: shared_ptr_ExpectationBase,
) -> *mut shared_ptr_ExpectationBase {
    construct_at_535f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2aa4(
    __location: *mut __Cr_shared_ptr_TestInfo_32115,
    __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_32115 {
    construct_at_1a8d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_627e(
    __location: *mut __Cr_shared_ptr_TestInfo_48e9b,
    __args: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_48e9b {
    construct_at_0757(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cad0(
    __location: *mut __Cr_shared_ptr_TestInfo_a4087,
    __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_a4087 {
    construct_at_c4b7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_25ba(
    __location: *mut __Cr_shared_ptr_TestInfo_ace03,
    __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_ace03 {
    construct_at_6f67(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7078(
    __location: *mut __Cr_shared_ptr_TestInfo_e1c50,
    __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e1c50 {
    construct_at_9ea2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6bbd(
    __location: *mut __Cr_shared_ptr_TestInfo_e090a,
    __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e090a {
    construct_at_f054(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4711(
    __location: *mut __Cr_shared_ptr_TestInfo_70141,
    __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_70141 {
    construct_at_644d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ae3b(
    __location: *mut __Cr_shared_ptr_TestInfo_d1edd,
    __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_d1edd {
    construct_at_b0c7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6c8e(
    __location: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_dd7a5 {
    construct_at_e925(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7457(
    __location: *mut __Cr_shared_ptr_TestInfo_292c7,
    __args: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_292c7 {
    construct_at_da20(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_eee7(
    __location: *mut __Cr_shared_ptr_TestInfo_b1149,
    __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_b1149 {
    construct_at_6247(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_418a(
    __location: *mut __Cr_shared_ptr_TestInfo_58c94,
    __args: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_58c94 {
    construct_at_7e42(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_03e7(
    __location: *mut __Cr_shared_ptr_TestInfo_47978,
    __args: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_47978 {
    construct_at_ece2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_34af(
    __location: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    __args: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_a4fb9 {
    construct_at_a5c9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_41a3(
    __location: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    __args: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_8fbc1 {
    construct_at_2953(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fe13(
    __location: *mut __Cr_shared_ptr_TestInfo_acf37,
    __args: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_acf37 {
    construct_at_05a7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8460(
    __location: *mut __Cr_shared_ptr_TestInfo_e733f,
    __args: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_e733f {
    construct_at_eb1b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0528(
    __location: *mut __Cr_shared_ptr_TestInfo_906d9,
    __args: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_906d9 {
    construct_at_ee55(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0f16(
    __location: *mut __Cr_shared_ptr_TestInfo_36875,
    __args: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_36875 {
    construct_at_cde7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bcb0(
    __location: *mut __Cr_shared_ptr_TestInfo_ac99e,
    __args: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_ac99e {
    construct_at_9326(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e330(
    __location: *mut __Cr_shared_ptr_TestInfo_d00de,
    __args: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_d00de {
    construct_at_b024(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3fbc(
    __location: *mut __Cr_shared_ptr_TestInfo_03b8b,
    __args: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_03b8b {
    construct_at_79bd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2d12(
    __location: *mut __Cr_shared_ptr_TestInfo_f29e3,
    __args: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_f29e3 {
    construct_at_6f10(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0a21(
    __location: *mut __Cr_shared_ptr_TestInfo_01db1,
    __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_01db1 {
    construct_at_66dd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bdfe(
    __location: *mut __Cr_shared_ptr_TestInfo_26190,
    __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_26190 {
    construct_at_e5c4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b108(
    __location: *mut __Cr_shared_ptr_TestInfo_99cfa,
    __args: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_99cfa {
    construct_at_67b4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0734(
    __location: *mut __Cr_shared_ptr_TestInfo_9a36f,
    __args: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_9a36f {
    construct_at_6c4e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6583(
    __location: *mut __Cr_shared_ptr_TestInfo_89a4d,
    __args: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_89a4d {
    construct_at_9f52(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_531e(
    __location: *mut __Cr_shared_ptr_TestInfo_22a01,
    __args: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_22a01 {
    construct_at_7d79(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_104d(
    __location: *mut __Cr_shared_ptr_TestInfo_b693c,
    __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_b693c {
    construct_at_c537(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d342(
    __location: *mut __Cr_shared_ptr_TestInfo_42626,
    __args: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_42626 {
    construct_at_f916(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e66e(
    __location: *mut __Cr_shared_ptr_TestInfo_4a05c,
    __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_4a05c {
    construct_at_8cc5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dced(
    __location: *mut __Cr_shared_ptr_TestInfo_012c5,
    __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
) -> *mut __Cr_shared_ptr_TestInfo_012c5 {
    construct_at_9210(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_i8_ptr_ref_string_ptr(__location: *mut string, __args: *mut i8) -> *mut string {
    construct_at_string_i8_ptr_ref_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_i8_array_ref_string_ptr(
    __location: *mut string,
    __args: *const [i8; 12],
) -> *mut string {
    construct_at_string_i8_array_ref_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_0e96(__location: *mut string_view, __args: *const string) -> *mut string_view {
    construct_at_string_view_517b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_3334(
    __location: *mut string_view,
    __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
) -> *mut string_view {
    construct_at_string_view_ae7d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_view_string_view_ptr(__location: *mut string_view) -> *mut string_view {
    construct_at_string_view_string_view_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_tuple_bool_bool_e22f(
    __location: *mut tuple_bool_bool,
    __args: bool,
    __args_3: bool,
) -> *mut tuple_bool_bool {
    construct_at_tuple_bool_bool_d85f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_tuple_bool_eada(__location: *mut tuple_bool, __args: tuple_bool) -> *mut tuple_bool {
    construct_at_tuple_bool_0034(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_bool_f9d7(__location: *mut tuple_bool, __args: tuple_bool) -> *mut tuple_bool {
    construct_at_tuple_bool_3bdc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_i8_df9b(__location: *mut tuple_i8, __args: tuple_i8) -> *mut tuple_i8 {
    construct_at_tuple_i8_6b81(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_i8_tuple_i8_tuple_i8_ptr(
    __location: *mut tuple_i8,
    __args: tuple_i8,
) -> *mut tuple_i8 {
    construct_at_tuple_i8_tuple_i8_tuple_i8_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3e2d(
    __location: *mut tuple_const_i8_ptr_i32,
    __args: tuple_const_i8_ptr_i32,
) -> *mut tuple_const_i8_ptr_i32 {
    construct_at_dc5b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_f64_da15(__location: *mut tuple_f64, __args: tuple_f64) -> *mut tuple_f64 {
    construct_at_tuple_f64_a197(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_f64_b5b5(__location: *mut tuple_f64, __args: tuple_f64) -> *mut tuple_f64 {
    construct_at_tuple_f64_9172(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e705(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *const tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    construct_at_e5bc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_52ee(
    __location: *mut tuple_CopyableAny_7dda,
    __args: *mut tuple_CopyableAny_7dda,
) -> *mut tuple_CopyableAny_7dda {
    construct_at_99bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_581c(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *const tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    construct_at_c90a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_98df(
    __location: *mut tuple_CopyableAny_aefe,
    __args: *mut tuple_CopyableAny_aefe,
) -> *mut tuple_CopyableAny_aefe {
    construct_at_06fd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6486(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *const tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    construct_at_4b6b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0886(
    __location: *mut tuple_CopyableAny_CopyableAny,
    __args: *mut tuple_CopyableAny_CopyableAny,
) -> *mut tuple_CopyableAny_CopyableAny {
    construct_at_a821(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d216(
    __location: *mut tuple_CopyableAny,
    __args: *const tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    construct_at_fcdd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5248(
    __location: *mut tuple_CopyableAny,
    __args: *mut tuple_CopyableAny,
) -> *mut tuple_CopyableAny {
    construct_at_c44a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8cdc(__location: *mut tuple_b38f, __args: *const tuple_b38f) -> *mut tuple_b38f {
    construct_at_3990(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bd12(__location: *mut tuple_b38f, __args: *mut tuple_b38f) -> *mut tuple_b38f {
    construct_at_7576(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_464e(__location: *mut tuple_1705, __args: *const tuple_1705) -> *mut tuple_1705 {
    construct_at_b6c8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_642a(__location: *mut tuple_1705, __args: *mut tuple_1705) -> *mut tuple_1705 {
    construct_at_acd3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2592(__location: *mut tuple_c20e, __args: *const tuple_c20e) -> *mut tuple_c20e {
    construct_at_2a31(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8414(__location: *mut tuple_c20e, __args: *mut tuple_c20e) -> *mut tuple_c20e {
    construct_at_f438(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3cc1(__location: *mut tuple_5abf, __args: *const tuple_5abf) -> *mut tuple_5abf {
    construct_at_a863(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_496e(__location: *mut tuple_5abf, __args: *mut tuple_5abf) -> *mut tuple_5abf {
    construct_at_4e61(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c735(__location: *mut tuple_8723, __args: *const tuple_8723) -> *mut tuple_8723 {
    construct_at_50e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5ffd(__location: *mut tuple_8723, __args: *mut tuple_8723) -> *mut tuple_8723 {
    construct_at_5e53(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0d6e(__location: *mut tuple_59c5, __args: *const tuple_59c5) -> *mut tuple_59c5 {
    construct_at_7dad(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_66d8(__location: *mut tuple_59c5, __args: *mut tuple_59c5) -> *mut tuple_59c5 {
    construct_at_2ceb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_14c6(__location: *mut tuple_cefd, __args: *const tuple_cefd) -> *mut tuple_cefd {
    construct_at_ca9a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f776(__location: *mut tuple_cefd, __args: *mut tuple_cefd) -> *mut tuple_cefd {
    construct_at_912d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c256(__location: *mut tuple_225c, __args: *const tuple_225c) -> *mut tuple_225c {
    construct_at_957b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_44b6(__location: *mut tuple_225c, __args: *mut tuple_225c) -> *mut tuple_225c {
    construct_at_d11a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ed96(__location: *mut tuple_292b, __args: *const tuple_292b) -> *mut tuple_292b {
    construct_at_77c0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dede(__location: *mut tuple_292b, __args: *mut tuple_292b) -> *mut tuple_292b {
    construct_at_5857(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3e42(
    __location: *mut tuple_ElementOfImplCorpusType_u8,
    __args: tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    construct_at_2d62(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d948(
    __location: *mut tuple_ElementOfImplCorpusType_u8,
    __args: tuple_ElementOfImplCorpusType_u8,
) -> *mut tuple_ElementOfImplCorpusType_u8 {
    construct_at_d3ff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_71d6(
    __location: *mut tuple_ElementOfImplCorpusType,
    __args: tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    construct_at_ba04(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_72bf(
    __location: *mut tuple_ElementOfImplCorpusType,
    __args: tuple_ElementOfImplCorpusType,
) -> *mut tuple_ElementOfImplCorpusType {
    construct_at_3a97(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3b9e(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *const tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    construct_at_c3fc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c02f(
    __location: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
) -> *mut tuple_ASTNode_CopyableAny_CopyableAny {
    construct_at_3324(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d11b(
    __location: *mut tuple_i32_i32_tuple_i32,
    __args: tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    construct_at_79cd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_faa8(
    __location: *mut tuple_i32_i32_tuple_i32,
    __args: tuple_i32_i32_tuple_i32,
) -> *mut tuple_i32_i32_tuple_i32 {
    construct_at_6e96(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7937(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *const tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    construct_at_8c9b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d6fa(
    __location: *mut tuple_i32_i32_vector_u8_bool,
    __args: *mut tuple_i32_i32_vector_u8_bool,
) -> *mut tuple_i32_i32_vector_u8_bool {
    construct_at_e9d7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_831d(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *const tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    construct_at_37d3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_27f4(
    __location: *mut tuple_i32_i32_vector_u8,
    __args: *mut tuple_i32_i32_vector_u8,
) -> *mut tuple_i32_i32_vector_u8 {
    construct_at_aea2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c03a(
    __location: *mut tuple_i32_TestCaseData,
    __args: i32,
    __args_3: *const TestCaseData,
) -> *mut tuple_i32_TestCaseData {
    construct_at_ca93(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_tuple_i32_2d22(__location: *mut tuple_i32, __args: tuple_i32) -> *mut tuple_i32 {
    construct_at_tuple_i32_2b91(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_i32_f242(__location: *mut tuple_i32, __args: tuple_i32) -> *mut tuple_i32 {
    construct_at_tuple_i32_5f8a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_88aa(
    __location: *mut tuple_array_i32_4,
    __args: tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    construct_at_58bd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_60b4(
    __location: *mut tuple_array_i32_4,
    __args: tuple_array_i32_4,
) -> *mut tuple_array_i32_4 {
    construct_at_76e4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_05e4(
    __location: *mut tuple_list_CopyableAny,
    __args: *const tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    construct_at_615b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3918(
    __location: *mut tuple_list_CopyableAny,
    __args: *mut tuple_list_CopyableAny,
) -> *mut tuple_list_CopyableAny {
    construct_at_a124(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c36b(
    __location: *mut tuple_list_i32_list_i32,
    __args: *const tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    construct_at_d909(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_70e9(
    __location: *mut tuple_list_i32_list_i32,
    __args: *mut tuple_list_i32_list_i32,
) -> *mut tuple_list_i32_list_i32 {
    construct_at_6248(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dc28(__location: *mut tuple_fff1, __args: *const tuple_fff1) -> *mut tuple_fff1 {
    construct_at_ffad(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8e0e(__location: *mut tuple_fff1, __args: *mut tuple_fff1) -> *mut tuple_fff1 {
    construct_at_6829(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6bcc(
    __location: *mut tuple_list_tuple_string_CopyableAny,
    __args: *const tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    construct_at_3102(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0410(
    __location: *mut tuple_list_tuple_string_CopyableAny,
    __args: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut tuple_list_tuple_string_CopyableAny {
    construct_at_8baf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dfa6(__location: *mut tuple_4b37, __args: *const tuple_4b37) -> *mut tuple_4b37 {
    construct_at_3b9f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_886e(__location: *mut tuple_4b37, __args: *mut tuple_4b37) -> *mut tuple_4b37 {
    construct_at_6690(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dd64(__location: *mut tuple_7018, __args: *const tuple_7018) -> *mut tuple_7018 {
    construct_at_9e99(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_094c(__location: *mut tuple_7018, __args: *mut tuple_7018) -> *mut tuple_7018 {
    construct_at_e309(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fc5e(__location: *mut tuple_a178, __args: *const tuple_a178) -> *mut tuple_a178 {
    construct_at_382c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1cd8(__location: *mut tuple_a178, __args: *mut tuple_a178) -> *mut tuple_a178 {
    construct_at_5191(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_507a(__location: *mut tuple_5bd2, __args: *const tuple_5bd2) -> *mut tuple_5bd2 {
    construct_at_1179(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8e46(__location: *mut tuple_5bd2, __args: *mut tuple_5bd2) -> *mut tuple_5bd2 {
    construct_at_1be7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bee4(__location: *mut tuple_44cc, __args: *const tuple_44cc) -> *mut tuple_44cc {
    construct_at_d068(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6290(__location: *mut tuple_44cc, __args: *mut tuple_44cc) -> *mut tuple_44cc {
    construct_at_cff2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_985a(
    __location: *mut tuple_string_CopyableAny,
    __args: *const tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    construct_at_b626(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_df13(
    __location: *mut tuple_string_CopyableAny,
    __args: *mut tuple_string_CopyableAny,
) -> *mut tuple_string_CopyableAny {
    construct_at_2c36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_319a(
    __location: *mut tuple_string_string,
    __args: *const tuple_string_string,
) -> *mut tuple_string_string {
    construct_at_2103(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6d8f(
    __location: *mut tuple_string_string,
    __args: *mut tuple_string_string,
) -> *mut tuple_string_string {
    construct_at_3493(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_5ab0(
    __location: *mut tuple_string,
    __args: *const tuple_string,
) -> *mut tuple_string {
    construct_at_tuple_string_dda3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_4be1(
    __location: *mut tuple_string,
    __args: *mut string,
) -> *mut tuple_string {
    construct_at_tuple_string_5195(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_string_8358(
    __location: *mut tuple_string,
    __args: *mut tuple_string,
) -> *mut tuple_string {
    construct_at_tuple_string_62fd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bbc0(__location: *mut tuple_8356, __args: *const tuple_8356) -> *mut tuple_8356 {
    construct_at_67a9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_95ed(__location: *mut tuple_8356, __args: *mut tuple_8356) -> *mut tuple_8356 {
    construct_at_8478(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b799(
    __location: *mut tuple_tuple_CopyableAny,
    __args: *const tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    construct_at_ce51(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b0ed(
    __location: *mut tuple_tuple_CopyableAny,
    __args: *mut tuple_tuple_CopyableAny,
) -> *mut tuple_tuple_CopyableAny {
    construct_at_deb1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_25ed(
    __location: *mut tuple_tuple_ElementOfImplCorpusType,
    __args: tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    construct_at_fd34(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b5bd(
    __location: *mut tuple_tuple_ElementOfImplCorpusType,
    __args: tuple_tuple_ElementOfImplCorpusType,
) -> *mut tuple_tuple_ElementOfImplCorpusType {
    construct_at_c5a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0cee(__location: *mut tuple_59d1, __args: *const tuple_59d1) -> *mut tuple_59d1 {
    construct_at_ef34(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7898(__location: *mut tuple_59d1, __args: *mut tuple_59d1) -> *mut tuple_59d1 {
    construct_at_14e3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e32f(__location: *mut tuple_07ea, __args: *const tuple_07ea) -> *mut tuple_07ea {
    construct_at_63a8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2c04(__location: *mut tuple_07ea, __args: *mut tuple_07ea) -> *mut tuple_07ea {
    construct_at_b3a9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5053(__location: *mut tuple_e895, __args: tuple_e895) -> *mut tuple_e895 {
    construct_at_84ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fb67(__location: *mut tuple_e895, __args: tuple_e895) -> *mut tuple_e895 {
    construct_at_7d88(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2d78(__location: *mut tuple_7caf, __args: *const tuple_7caf) -> *mut tuple_7caf {
    construct_at_c44d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_66a4(__location: *mut tuple_7caf, __args: *mut tuple_7caf) -> *mut tuple_7caf {
    construct_at_5ba7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_14e7(__location: *mut tuple_8365, __args: *const tuple_8365) -> *mut tuple_8365 {
    construct_at_fe0c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7031(__location: *mut tuple_8365, __args: *mut tuple_8365) -> *mut tuple_8365 {
    construct_at_566e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_dff1(__location: *mut tuple_d73d, __args: *const tuple_d73d) -> *mut tuple_d73d {
    construct_at_7462(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b755(__location: *mut tuple_d73d, __args: *mut tuple_d73d) -> *mut tuple_d73d {
    construct_at_f1f6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_23af(__location: *mut tuple_f893, __args: *const tuple_f893) -> *mut tuple_f893 {
    construct_at_28bb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3684(__location: *mut tuple_f893, __args: *mut tuple_f893) -> *mut tuple_f893 {
    construct_at_cbdd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6b56(
    __location: *mut tuple_variant_Flag_Flag,
    __args: tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    construct_at_dffe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d9b1(
    __location: *mut tuple_variant_Flag_Flag,
    __args: tuple_variant_Flag_Flag,
) -> *mut tuple_variant_Flag_Flag {
    construct_at_ef5f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4c10(
    __location: *mut tuple_vector_i32_i32,
    __args: *const tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    construct_at_ff9c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_be10(
    __location: *mut tuple_vector_i32_i32,
    __args: *mut tuple_vector_i32_i32,
) -> *mut tuple_vector_i32_i32 {
    construct_at_baaf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2ad4(
    __location: *mut tuple_u8_ElementOfImplCorpusType,
    __args: tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    construct_at_faaf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5696(
    __location: *mut tuple_u8_ElementOfImplCorpusType,
    __args: tuple_u8_ElementOfImplCorpusType,
) -> *mut tuple_u8_ElementOfImplCorpusType {
    construct_at_eca7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_u32_b9c8(__location: *mut tuple_u32, __args: tuple_u32) -> *mut tuple_u32 {
    construct_at_tuple_u32_8501(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_tuple_u32_a918(__location: *mut tuple_u32, __args: tuple_u32) -> *mut tuple_u32 {
    construct_at_tuple_u32_d32f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b673(
    __location: *mut tuple_d5eb,
    __args: MachineRepresentation,
    __args_3: tuple_016c,
) -> *mut tuple_d5eb {
    construct_at_da4e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dd81(
    __location: *mut tuple_ce01,
    __args: MachineRepresentation,
    __args_3: MachineType,
) -> *mut tuple_ce01 {
    construct_at_5439(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c144(
    __location: *mut tuple_016c,
    __args: MachineRepresentation,
    __args_3: WriteBarrierKind,
) -> *mut tuple_016c {
    construct_at_334d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_53cb(
    __location: *mut tuple_ParameterType_i32,
    __args: ParameterType,
    __args_3: i32,
) -> *mut tuple_ParameterType_i32 {
    construct_at_13ac(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_tuple_V_Word32_e9f1(
    __location: *mut tuple_V_Word32,
    __args: tuple_V_Word32,
) -> *mut tuple_V_Word32 {
    construct_at_tuple_V_Word32_2368(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8d1e(
    __location: *mut tuple_ValueType_bool_SharedFlag,
    __args: ValueType,
    __args_3: bool,
    __args_4: SharedFlag,
) -> *mut tuple_ValueType_bool_SharedFlag {
    construct_at_8ba2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c6d6(
    __location: *mut tuple_ValueType_SharedFlag,
    __args: ValueType,
    __args_3: SharedFlag,
) -> *mut tuple_ValueType_SharedFlag {
    construct_at_6a3e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_096c(__location: *mut unique_ptr_MutexTestThread) -> *mut unique_ptr_MutexTestThread {
    construct_at_088d(__location)
}

#[inline]
pub unsafe fn __construct_at_cf38(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_ff17(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9476(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_dddc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_42b0(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_99b3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ec01(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_96b5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1dda(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace1,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_2ca5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_842b(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpace2,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_d5b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b9c3(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_CustomSpaceForTest,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_8b7c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a3d2(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_DefaultCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_0f93(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9f43(
    __location: *mut unique_ptr_CustomSpaceBase,
    __args: *mut unique_ptr_NotCompactableCustomSpace,
) -> *mut unique_ptr_CustomSpaceBase {
    construct_at_b552(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ef9a(
    __location: *mut unique_ptr_u8_array,
    __args: *mut unique_ptr_u8_array,
) -> *mut unique_ptr_u8_array {
    construct_at_393f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unique_ptr_u32_c425(
    __location: *mut unique_ptr_u32,
    __args: *mut unique_ptr_u32,
) -> *mut unique_ptr_u32 {
    construct_at_unique_ptr_u32_535f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0242(
    __location: *mut unique_ptr_DeserializeThread,
    __args: *mut unique_ptr_DeserializeThread,
) -> *mut unique_ptr_DeserializeThread {
    construct_at_d0c0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8846(
    __location: *mut unique_ptr_MergeThread,
    __args: *mut unique_ptr_MergeThread,
) -> *mut unique_ptr_MergeThread {
    construct_at_2cc7_unique_ptr_MergeThread_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c313(
    __location: *mut unique_ptr_CachedData,
    __args: *mut ScriptCompiler_CachedData,
) -> *mut unique_ptr_CachedData {
    construct_at_b129(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5383(
    __location: *mut unique_ptr_ConsumeCodeCacheTask,
    __args: *mut unique_ptr_ConsumeCodeCacheTask,
) -> *mut unique_ptr_ConsumeCodeCacheTask {
    construct_at_3023(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4c03(
    __location: *mut unique_ptr_ConcurrentAllocationThread,
    __args: *mut unique_ptr_ConcurrentAllocationThread,
) -> *mut unique_ptr_ConcurrentAllocationThread {
    construct_at_3523(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e1a6(
    __location: *mut unique_ptr_IdentityMapOnClientThread,
    __args: *mut unique_ptr_IdentityMapOnClientThread,
) -> *mut unique_ptr_IdentityMapOnClientThread {
    construct_at_a2a6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_aa95(
    __location: *mut unique_ptr_InfiniteLooperThread,
    __args: *mut unique_ptr_InfiniteLooperThread,
) -> *mut unique_ptr_InfiniteLooperThread {
    construct_at_9622(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b69e(
    __location: *mut unique_ptr_9903,
    __args: *mut unique_ptr_9903,
) -> *mut unique_ptr_9903 {
    construct_at_87e1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_aa3b(
    __location: *mut unique_ptr_SharedFixedArrayAllocationThread,
    __args: *mut unique_ptr_SharedFixedArrayAllocationThread,
) -> *mut unique_ptr_SharedFixedArrayAllocationThread {
    construct_at_f2fc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5848(
    __location: *mut unique_ptr_c5fa,
    __args: *mut unique_ptr_c5fa,
) -> *mut unique_ptr_c5fa {
    construct_at_45c1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_317a(
    __location: *mut unique_ptr_SharedMapSpaceAllocationThread,
    __args: *mut unique_ptr_SharedMapSpaceAllocationThread,
) -> *mut unique_ptr_SharedMapSpaceAllocationThread {
    construct_at_f21b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cbb9(
    __location: *mut unique_ptr_SharedOldSpaceAllocationThread,
    __args: *mut unique_ptr_SharedOldSpaceAllocationThread,
) -> *mut unique_ptr_SharedOldSpaceAllocationThread {
    construct_at_f237(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5e52(
    __location: *mut unique_ptr_6b6d,
    __args: *mut unique_ptr_6b6d,
) -> *mut unique_ptr_6b6d {
    construct_at_dbe4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5e78(
    __location: *mut unique_ptr_c1d7,
    __args: *mut unique_ptr_c1d7,
) -> *mut unique_ptr_c1d7 {
    construct_at_b91a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_671a(
    __location: *mut unique_ptr_b3bc,
    __args: *mut unique_ptr_b3bc,
) -> *mut unique_ptr_b3bc {
    construct_at_7bc7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9a04(
    __location: *mut unique_ptr_IsolateAllocatingThread,
    __args: *mut unique_ptr_IsolateAllocatingThread,
) -> *mut unique_ptr_IsolateAllocatingThread {
    construct_at_5c5b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2305(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_0,
    __args_3: i8,
) -> *mut variant_i8_ElementOfImplCorpusType {
    construct_at_2f10(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e731(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    construct_at_aa65(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_3a94(
    __location: *mut variant_i8_ElementOfImplCorpusType,
    __args: variant_i8_ElementOfImplCorpusType,
) -> *mut variant_i8_ElementOfImplCorpusType {
    construct_at_3310(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8895(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_615c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_01e1(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_1,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_972d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f7b6(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_2,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_ac28(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5fe0(
    __location: *mut variant_CopyableAny_dc04,
    __args: in_place_index_t_3,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_4c3a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e5d5(
    __location: *mut variant_CopyableAny_dc04,
    __args: *const variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_7e8d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f7cb(
    __location: *mut variant_CopyableAny_dc04,
    __args: *mut variant_CopyableAny_dc04,
) -> *mut variant_CopyableAny_dc04 {
    construct_at_dd36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_adde(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_0,
    __args_3: *mut CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    construct_at_ab2a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c12b(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_list_CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    construct_at_12cf(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_40d9(
    __location: *mut variant_CopyableAny_f486,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_list_tuple_string_CopyableAny,
) -> *mut variant_CopyableAny_f486 {
    construct_at_acdb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_79e9(
    __location: *mut variant_CopyableAny_f486,
    __args: *const variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    construct_at_8b00(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1f2c(
    __location: *mut variant_CopyableAny_f486,
    __args: *mut variant_CopyableAny_f486,
) -> *mut variant_CopyableAny_f486 {
    construct_at_0aeb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5c3e(
    __location: *mut variant_ede0,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    construct_at_6263(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_8ce7(
    __location: *mut variant_ede0,
    __args: in_place_index_t_1,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ede0 {
    construct_at_f93a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0c1d(
    __location: *mut variant_ede0,
    __args: in_place_index_t_2,
    __args_3: *mut tuple_cefd,
) -> *mut variant_ede0 {
    construct_at_80e5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b886(__location: *mut variant_ede0, __args: *const variant_ede0) -> *mut variant_ede0 {
    construct_at_efb7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fe76(__location: *mut variant_ede0, __args: *mut variant_ede0) -> *mut variant_ede0 {
    construct_at_31a6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ea48(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    construct_at_32ed(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_74b3(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: in_place_index_t_1,
    __args_3: i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    construct_at_5514(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c7ad(
    __location: *mut variant_ElementOfImplCorpusType_i32,
    __args: variant_ElementOfImplCorpusType_i32,
) -> *mut variant_ElementOfImplCorpusType_i32 {
    construct_at_5f23(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0926(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_d3fa {
    construct_at_e2f2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6dee(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut variant_d3fa {
    construct_at_b5a0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ae9c(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut variant_d3fa {
    construct_at_e61a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_05a1(
    __location: *mut variant_d3fa,
    __args: in_place_index_t_3,
    __args_3: *mut vector_u8,
) -> *mut variant_d3fa {
    construct_at_666e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_397b(__location: *mut variant_d3fa, __args: *const variant_d3fa) -> *mut variant_d3fa {
    construct_at_14a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_30f4(__location: *mut variant_d3fa, __args: *mut variant_d3fa) -> *mut variant_d3fa {
    construct_at_1066(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_49fc(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_e1d0 {
    construct_at_1080(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e62b(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_1,
    __args_3: *mut list_ff33,
) -> *mut variant_e1d0 {
    construct_at_679f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0839(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_2,
    __args_3: *mut list_tuple_i8,
) -> *mut variant_e1d0 {
    construct_at_da61(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5bd8(
    __location: *mut variant_e1d0,
    __args: in_place_index_t_3,
    __args_3: *mut __Cr_vector_u16_afb8d,
) -> *mut variant_e1d0 {
    construct_at_2179(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6982(__location: *mut variant_e1d0, __args: *const variant_e1d0) -> *mut variant_e1d0 {
    construct_at_2c3f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e43f(__location: *mut variant_e1d0, __args: *mut variant_e1d0) -> *mut variant_e1d0 {
    construct_at_65af(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8ecd(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_0,
    __args_3: ElementOfImplCorpusType,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    construct_at_acc0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_471b(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: in_place_index_t_1,
    __args_3: u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    construct_at_dcf1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5072(
    __location: *mut variant_ElementOfImplCorpusType_u32,
    __args: variant_ElementOfImplCorpusType_u32,
) -> *mut variant_ElementOfImplCorpusType_u32 {
    construct_at_0339(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0baa(__location: *mut variant_09ab, __args: *const variant_09ab) -> *mut variant_09ab {
    construct_at_c1a7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_44ce(__location: *mut variant_09ab, __args: *mut variant_09ab) -> *mut variant_09ab {
    construct_at_b48b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_16d5(__location: *mut variant_00fe, __args: *const variant_00fe) -> *mut variant_00fe {
    construct_at_f494(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e4d1(__location: *mut variant_00fe, __args: *mut variant_00fe) -> *mut variant_00fe {
    construct_at_a2f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_aeba(
    __location: *mut variant_37e9,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    construct_at_7aa3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e614(
    __location: *mut variant_37e9,
    __args: in_place_index_t_1,
    __args_3: *mut tuple_7018,
) -> *mut variant_37e9 {
    construct_at_9fbc(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_20c0(__location: *mut variant_37e9, __args: *const variant_37e9) -> *mut variant_37e9 {
    construct_at_af75(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5638(__location: *mut variant_37e9, __args: *mut variant_37e9) -> *mut variant_37e9 {
    construct_at_6578(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0411(
    __location: *mut variant_1f78,
    __args: in_place_index_t_0,
    __args_3: *mut tuple_8365,
) -> *mut variant_1f78 {
    construct_at_ffd4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d750(
    __location: *mut variant_1f78,
    __args: in_place_index_t_1,
    __args_3: tuple_tuple_ElementOfImplCorpusType,
) -> *mut variant_1f78 {
    construct_at_84a4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ba1e(__location: *mut variant_1f78, __args: *const variant_1f78) -> *mut variant_1f78 {
    construct_at_47d3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e4e9(__location: *mut variant_1f78, __args: *mut variant_1f78) -> *mut variant_1f78 {
    construct_at_631b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4055(
    __location: *mut variant_Flag_Flag,
    __args: in_place_index_t_0,
    __args_3: Flag,
) -> *mut variant_Flag_Flag {
    construct_at_69ed(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_333a(
    __location: *mut variant_Flag_Flag,
    __args: in_place_index_t_1,
    __args_3: Flag,
) -> *mut variant_Flag_Flag {
    construct_at_936e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c7e3(
    __location: *mut variant_Flag_Flag,
    __args: variant_Flag_Flag,
) -> *mut variant_Flag_Flag {
    construct_at_bd79(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f864(
    __location: *mut vector_LastEdgeAndCounter,
    __args: *const vector_LastEdgeAndCounter,
) -> *mut vector_LastEdgeAndCounter {
    construct_at_6fb6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_bool_e42c(
    __location: *mut vector_bool,
    __args: *const vector_bool,
) -> *mut vector_bool {
    construct_at_vector_bool_4ed0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_Edge_bde4(
    __location: *mut vector_Edge,
    __args: *const vector_Edge,
) -> *mut vector_Edge {
    construct_at_vector_Edge_368d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_Edge_7b2c(
    __location: *mut vector_Edge,
    __args: *mut vector_Edge,
) -> *mut vector_Edge {
    construct_at_vector_Edge_975c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_i32_be61(
    __location: *mut vector_i32,
    __args: *const i32,
    __args_3: *const i32,
) -> *mut vector_i32 {
    construct_at_vector_i32_8497(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_vector_i32_1986(
    __location: *mut vector_i32,
    __args: *const vector_i32,
) -> *mut vector_i32 {
    construct_at_vector_i32_f598(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_i32_vector_i32_ptr(__location: *mut vector_i32) -> *mut vector_i32 {
    construct_at_vector_i32_vector_i32_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_vector_string_1d82(
    __location: *mut vector_string,
    __args: *const vector_string,
) -> *mut vector_string {
    construct_at_vector_string_3d4d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_u16_6391(
    __location: *mut __Cr_vector_u16_afb8d,
    __args: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __args_3: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> *mut __Cr_vector_u16_afb8d {
    construct_at_vector_u16_5035(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Matcher_i32_ref_3620(
    __location: *mut Matcher_i32_ref,
    __args: *mut Matcher_i32_ref,
) -> *mut Matcher_i32_ref {
    construct_at_Matcher_i32_ref_03c1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6d58(__location: *mut Matcher_f37d, __args: *mut Matcher_f37d) -> *mut Matcher_f37d {
    construct_at_8185(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_81c9(
    __location: *mut Matcher_string_ref,
    __args: *mut Matcher_string_ref,
) -> *mut Matcher_string_ref {
    construct_at_6b77(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Matcher_u8_ref_3995(
    __location: *mut Matcher_u8_ref,
    __args: *mut Matcher_u8_ref,
) -> *mut Matcher_u8_ref {
    construct_at_Matcher_u8_ref_341b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Matcher_u32_ref_9553(
    __location: *mut Matcher_u32_ref,
    __args: *mut Matcher_u32_ref,
) -> *mut Matcher_u32_ref {
    construct_at_Matcher_u32_ref_777a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Matcher_u16_ref_a8f5(
    __location: *mut Matcher_u16_ref,
    __args: *mut Matcher_u16_ref,
) -> *mut Matcher_u16_ref {
    construct_at_Matcher_u16_ref_5aa2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_936e(
    __location: *mut Matcher_TryAbortResult_ref,
    __args: *mut Matcher_TryAbortResult_ref,
) -> *mut Matcher_TryAbortResult_ref {
    construct_at_f6d2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_827e(
    __location: *mut Matcher_BasicBlock_ptr_ref,
    __args: *mut Matcher_BasicBlock_ptr_ref,
) -> *mut Matcher_BasicBlock_ptr_ref {
    construct_at_e953(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Matcher_Node_ptr_94a8(
    __location: *mut Matcher_Node_ptr,
    __args: *const Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    construct_at_Matcher_Node_ptr_342a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Matcher_Node_ptr_3d90(
    __location: *mut Matcher_Node_ptr,
    __args: *mut Matcher_Node_ptr,
) -> *mut Matcher_Node_ptr {
    construct_at_Matcher_Node_ptr_fbfa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_53f4(
    __location: *mut Matcher_Node_ptr_ref,
    __args: *mut Matcher_Node_ptr_ref,
) -> *mut Matcher_Node_ptr_ref {
    construct_at_7895(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_0b9f(
    __location: *mut testing_OnceAction_fn_b5201,
    __args: *mut testing_OnceAction_fn_b5201,
) -> *mut testing_OnceAction_fn_b5201 {
    construct_at_OnceAction_fn_931f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_9110(
    __location: *mut testing_OnceAction_fn_5842d,
    __args: *mut testing_OnceAction_fn_5842d,
) -> *mut testing_OnceAction_fn_5842d {
    construct_at_OnceAction_fn_2283(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_dd4f(
    __location: *mut testing_OnceAction_fn_9f2f6,
    __args: *mut testing_OnceAction_fn_9f2f6,
) -> *mut testing_OnceAction_fn_9f2f6 {
    construct_at_OnceAction_fn_a79e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_cc48(
    __location: *mut testing_OnceAction_fn_0502b,
    __args: *mut testing_OnceAction_fn_0502b,
) -> *mut testing_OnceAction_fn_0502b {
    construct_at_OnceAction_fn_4230(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_edcb(
    __location: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    construct_at_a092(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_bdac(
    __location: *mut testing_OnceAction_fn_4c147,
    __args: *mut testing_OnceAction_fn_4c147,
) -> *mut testing_OnceAction_fn_4c147 {
    construct_at_OnceAction_fn_e6cc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_2554(
    __location: *mut testing_OnceAction_fn_4ad44,
    __args: *mut testing_OnceAction_fn_4ad44,
) -> *mut testing_OnceAction_fn_4ad44 {
    construct_at_OnceAction_fn_a5e4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_5f6d(
    __location: *mut testing_OnceAction_fn_a9deb,
    __args: *mut testing_OnceAction_fn_a9deb,
) -> *mut testing_OnceAction_fn_a9deb {
    construct_at_OnceAction_fn_14b7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fd3f(
    __location: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
) -> *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    construct_at_c663(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceAction_fn_efe6(
    __location: *mut testing_OnceAction_fn_b2a95,
    __args: *mut testing_OnceAction_fn_b2a95,
) -> *mut testing_OnceAction_fn_b2a95 {
    construct_at_OnceAction_fn_95f4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8cb8(
    __location: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_i32)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_i32)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    construct_at_acb7(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7d7a(
    __location: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo {
    construct_at_ba4c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c34a(
    __location: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_FunctionId)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FunctionId)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    construct_at_2de7(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3482(
    __location: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo {
    construct_at_b3a5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_63bb(
    __location: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_FlagAndName)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FlagAndName)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    construct_at_a92e(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7f37(
    __location: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo {
    construct_at_7ae1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6d46(
    __location: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MicrotaskQueueTestConfig)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MicrotaskQueueTestConfig)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    construct_at_ebd6(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_2420(
    __location: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo {
    construct_at_41ea(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_84b1(
    __location: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ParameterType_i32)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ParameterType_i32)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    construct_at_cb05(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_367b(
    __location: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo {
    construct_at_e96c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8c58(
    __location: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_b0a6e)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_88eff)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    construct_at_4ffe(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_36a7(
    __location: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo {
    construct_at_234b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_463d(
    __location: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_752f5)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_358be)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    construct_at_971e(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_f02c(
    __location: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo {
    construct_at_23e1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d9e2(
    __location: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_a254)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d792)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    construct_at_705a(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_8316(
    __location: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo {
    construct_at_33c7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2b9a(
    __location: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_e805)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d5d0)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    construct_at_39b9(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ab8a(
    __location: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo {
    construct_at_58ff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_60fc(
    __location: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ElementAccess)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ElementAccess)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    construct_at_c740(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_323d(
    __location: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo {
    construct_at_722a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a4a2(
    __location: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_PureOperator)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_PureOperator)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    construct_at_cbbb(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_897c(
    __location: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo {
    construct_at_052f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7099(
    __location: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BoundedLoop)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedLoop)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    construct_at_2779(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1192(
    __location: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo {
    construct_at_e053(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_90eb(
    __location: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BoundedPartialLoop)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedPartialLoop)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    construct_at_041b(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_cdd9(
    __location: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo {
    construct_at_8bec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cef6(
    __location: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MachineType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachineType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    construct_at_d7f1(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_74eb(
    __location: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo {
    construct_at_ac9d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_30a1(
    __location: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_BinaryOperation)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BinaryOperation)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    construct_at_7059(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_6e50(
    __location: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo {
    construct_at_c771(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1a23(
    __location: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_LoadWithToInt64Extension)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_LoadWithToInt64Extension)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    construct_at_6ced(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4734(
    __location: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo {
    construct_at_4968(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f8f2(
    __location: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MachInst2)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachInst2)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    construct_at_debb(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_2670(
    __location: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo {
    construct_at_a284(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_02a7(
    __location: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_MemoryAccess)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MemoryAccess)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    construct_at_3dbf(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ff3c(
    __location: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo {
    construct_at_2cc7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6195(
    __location: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddOrSub128)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddOrSub128)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    construct_at_2a15(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4499(
    __location: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo {
    construct_at_7c4b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bf56(
    __location: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ArchShuffle)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ArchShuffle)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    construct_at_e99d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_f363(
    __location: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo {
    construct_at_6bf1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_575e(
    __location: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_OverflowBinopOp)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_OverflowBinopOp)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    construct_at_2ffd(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_e1bf(
    __location: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo {
    construct_at_9a8c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_197a(
    __location: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_ShuffleWithZeroInput)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ShuffleWithZeroInput)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    construct_at_55f8(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7827(
    __location: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo {
    construct_at_0157(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4dbf(
    __location: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_SwizzleConstants)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_SwizzleConstants)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    construct_at_2573(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3aa0(
    __location: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo {
    construct_at_61c1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f088(
    __location: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_path)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_path)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    construct_at_21e8(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_433f(
    __location: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo {
    construct_at_245d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fb07(
    __location: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_i32_TestCaseData)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_i32_TestCaseData)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    construct_at_b807(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ccae(
    __location: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo {
    construct_at_8ac9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a154(
    __location: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    construct_at_6998(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_a235(
    __location: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo {
    construct_at_5cc3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c0ad(
    __location: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    construct_at_58bb(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_e296(
    __location: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo {
    construct_at_405d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_789d(
    __location: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    construct_at_8c95(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_21a6(
    __location: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo {
    construct_at_84b6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_de57(
    __location: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    construct_at_3492(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1e5e(
    __location: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo {
    construct_at_6bb4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8a59(
    __location: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    construct_at_7351(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_7c5d(
    __location: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo {
    construct_at_0719(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4382(
    __location: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_tuple_bool_bool)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_bool_bool)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    construct_at_5137(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_b368(
    __location: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo {
    construct_at_c697(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b441(
    __location: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_TrapHandlerStyle)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_TrapHandlerStyle)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    construct_at_1c7a(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1eb9(
    __location: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo {
    construct_at_c8a1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_91ee(
    __location: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __args: *mut string,
    __args_3: *mut Option<unsafe fn(*mut ParamGenerator_CompileType)>,
    __args_4: *mut Option<unsafe fn(*mut string, *const TestParamInfo_CompileType)>,
    __args_5: *mut *const i8,
    __args_6: *mut i32,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    construct_at_165f(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_cb9d(
    __location: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) -> *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo {
    construct_at_f753(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c406(
    __location: *mut *mut ParameterizedTestSuiteInfoBase,
    __args: *mut ParameterizedTestSuiteInfoBase,
) -> *mut *mut ParameterizedTestSuiteInfoBase {
    construct_at_0fb1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_OnceImpl_usize_a179(
    __location: *mut ReturnAction_i32_OnceImpl_usize,
    __args: ReturnAction_i32_OnceImpl_usize,
) -> *mut ReturnAction_i32_OnceImpl_usize {
    construct_at_OnceImpl_usize_a89a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_u32_i32_ref_u32_ptr(__location: *mut u32, __args: i32) -> *mut u32 {
    construct_at_u32_i32_ref_u32_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_u64_u64_ref_u64_ptr(__location: *mut u64, __args: u64) -> *mut u64 {
    construct_at_u64_u64_ref_u64_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DriverActionSpec_7a9b(
    __location: *mut DriverActionSpec,
    __args: DriverActionSpec,
) -> *mut DriverActionSpec {
    construct_at_DriverActionSpec_2dff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EdgeSpec_EdgeSpec_EdgeSpec_ptr(
    __location: *mut EdgeSpec,
    __args: EdgeSpec,
) -> *mut EdgeSpec {
    construct_at_EdgeSpec_EdgeSpec_EdgeSpec_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceModuleSpec_954c(
    __location: *mut SourceModuleSpec,
    __args: *mut SourceModuleSpec,
) -> *mut SourceModuleSpec {
    construct_at_SourceModuleSpec_7db6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StmtSpec_StmtSpec_StmtSpec_ptr(
    __location: *mut StmtSpec,
    __args: StmtSpec,
) -> *mut StmtSpec {
    construct_at_StmtSpec_StmtSpec_StmtSpec_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e6a7(
    __location: *mut SyntheticModuleKind,
    __args: SyntheticModuleKind,
) -> *mut SyntheticModuleKind {
    construct_at_cf44(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Global_Function_d6ba(__location: *mut Global_Function) -> *mut Global_Function {
    construct_at_Global_Function_d640(__location)
}

#[inline]
pub unsafe fn __construct_at_Global_Module_b27f(
    __location: *mut Global_Module,
    __args: *mut Global_Module,
) -> *mut Global_Module {
    construct_at_Global_Module_57da(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Global_Module_a2cf(
    __location: *mut Global_Module,
    __args: *mut Isolate,
    __args_3: Local_Module,
) -> *mut Global_Module {
    construct_at_Global_Module_6ae1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Isolate_ptr_a2b7(
    __location: *mut *mut Isolate,
    __args: *mut Isolate,
) -> *mut *mut Isolate {
    construct_at_Isolate_ptr_0983(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_IsolateWrapper_f099(
    __location: *mut IsolateWrapper,
    __args: CountersMode,
) -> *mut IsolateWrapper {
    construct_at_IsolateWrapper_0bec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Local_String__49f0(
    __location: *mut Local_String_,
    __args: Local_String_,
) -> *mut Local_String_ {
    construct_at_Local_String__d893(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ee47(
    __location: *mut TracedReference_Object,
    __args: *mut Isolate,
    __args_3: Local_Object,
) -> *mut TracedReference_Object {
    construct_at_958e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a6af(__location: *mut TracedReference_Object) -> *mut TracedReference_Object {
    construct_at_b325(__location)
}

#[inline]
pub unsafe fn __construct_at_b03a(
    __location: *mut TracedReference_Object,
    __args: *mut TracedReference_Object,
) -> *mut TracedReference_Object {
    construct_at_f7c5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ThreadId_a079(__location: *mut ThreadId, __args: ThreadId) -> *mut ThreadId {
    construct_at_ThreadId_002a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestClass1_TestClass1_ptr(__location: *mut TestClass1) -> *mut TestClass1 {
    construct_at_TestClass1_TestClass1_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_Location_Location_Location_ptr(
    __location: *mut Location,
    __args: Location,
) -> *mut Location {
    construct_at_Location_Location_Location_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ScopeType_887a(
    __location: *mut ScopeIterator_ScopeType,
    __args: ScopeIterator_ScopeType,
) -> *mut ScopeIterator_ScopeType {
    construct_at_ScopeType_f2fe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DeleteNative_DeleteNative_ptr(__location: *mut DeleteNative) -> *mut DeleteNative {
    construct_at_DeleteNative_DeleteNative_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_ObjectRequest_320f(
    __location: *mut InnerPointerResolutionTest_ObjectRequest,
    __args: *const InnerPointerResolutionTest_ObjectRequest,
) -> *mut InnerPointerResolutionTest_ObjectRequest {
    construct_at_ObjectRequest_e464(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_27ba(
    __location: *mut MockPlatform_MockForegroundTaskRunner,
    __args: *mut MockPlatform,
) -> *mut MockPlatform_MockForegroundTaskRunner {
    construct_at_6732(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_aabd(__location: *mut MockTaskRunner) -> *mut MockTaskRunner {
    construct_at_MockTaskRunner_d97c(__location)
}

#[inline]
pub unsafe fn __construct_at_SnapshotScopeId_d61d(
    __location: *mut SnapshotScopeId,
    __args: SnapshotScopeId,
) -> *mut SnapshotScopeId {
    construct_at_SnapshotScopeId_679e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0223(
    __location: *mut *mut SnapshotSourceScopeData,
    __args: *mut SnapshotSourceScopeData,
) -> *mut *mut SnapshotSourceScopeData {
    construct_at_aa46(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3104(
    __location: *mut SnapshotSourceScopeData,
    __args: *mut SnapshotSourceScopeData,
) -> *mut SnapshotSourceScopeData {
    construct_at_3497(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e93a(
    __location: *mut *mut TracedReferenceWrapper,
    __args: *mut TracedReferenceWrapper,
) -> *mut *mut TracedReferenceWrapper {
    construct_at_7cbb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1196(
    __location: *mut VariableDefinition,
    __args: *mut VariableDefinition,
) -> *mut VariableDefinition {
    construct_at_39ca(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_baa76(
    __location: *mut Collector_i32_Chunk,
    __args: *mut Collector_i32_Chunk,
) -> *mut Collector_i32_Chunk {
    __Cr_construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_35_5137a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Ptr_Ptr_Ptr_ptr(
    __location: *mut CppGCManaged_NativeModule_Ptr,
    __args: *mut CppGCManaged_NativeModule_Ptr,
) -> *mut CppGCManaged_NativeModule_Ptr {
    construct_at_Ptr_Ptr_Ptr_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DeleteCounter_9824(
    __location: *mut DeleteCounter,
    __args: *mut i32,
) -> *mut DeleteCounter {
    construct_at_DeleteCounter_5bbb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e99f(
    __location: *mut DirectHandleUnchecked_HeapNumber,
    __args: DirectHandleUnchecked_HeapNumber,
) -> *mut DirectHandleUnchecked_HeapNumber {
    construct_at_2206(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_67cc(
    __location: *mut DirectHandleUnchecked_JSObject,
    __args: DirectHandleUnchecked_JSObject,
) -> *mut DirectHandleUnchecked_JSObject {
    construct_at_fe96(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_73d2(
    __location: *mut DirectHandleUnchecked_String_,
) -> *mut DirectHandleUnchecked_String_ {
    construct_at_dd0e(__location)
}

#[inline]
pub unsafe fn __construct_at_FeedbackSlot_01ca(
    __location: *mut FeedbackSlot,
    __args: FeedbackSlot,
) -> *mut FeedbackSlot {
    construct_at_FeedbackSlot_2459(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a853(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    construct_at_d2ea(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0c99(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    construct_at_642c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_83f2(
    __location: *mut Handle_FixedArray,
    __args: Handle_FixedArray,
) -> *mut Handle_FixedArray {
    construct_at_df1b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1012(
    __location: *mut Handle_HeapNumber,
    __args: Handle_HeapNumber,
) -> *mut Handle_HeapNumber {
    construct_at_121a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c3ac(
    __location: *mut Handle_HeapNumber,
    __args: Handle_HeapNumber,
) -> *mut Handle_HeapNumber {
    construct_at_b5d9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_JSArray_8944(
    __location: *mut Handle_JSArray,
    __args: Handle_JSArray,
) -> *mut Handle_JSArray {
    construct_at_Handle_JSArray_a5a1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_JSArray_2199(
    __location: *mut Handle_JSArray,
    __args: Handle_JSArray,
) -> *mut Handle_JSArray {
    construct_at_Handle_JSArray_7331(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2943(
    __location: *mut Handle_JSFunction,
    __args: Tagged_JSFunction,
    __args_3: *mut crate::src::execution::isolate::Isolate,
) -> *mut Handle_JSFunction {
    construct_at_5382(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Handle_Map_25cd(__location: *mut Handle_Map, __args: Handle_Map) -> *mut Handle_Map {
    construct_at_Handle_Map_5cc5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_Name_e42d(__location: *mut Handle_Name, __args: Handle_Name) -> *mut Handle_Name {
    construct_at_Handle_Name_25f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_Object_e62a(
    __location: *mut Handle_Object,
    __args: Handle_String_,
) -> *mut Handle_Object {
    construct_at_Handle_Object_fd88(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Handle_Script_1aad(
    __location: *mut Handle_Script,
    __args: Tagged_Script,
    __args_3: *mut crate::src::execution::isolate::Isolate,
) -> *mut Handle_Script {
    construct_at_Handle_Script_4148(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Handle_String__3c13(
    __location: *mut Handle_String_,
    __args: Handle_String_,
) -> *mut Handle_String_ {
    construct_at_Handle_String__7860(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a222(
    __location: *mut Handle_WasmExportedFunction,
    __args: Handle_WasmExportedFunction,
) -> *mut Handle_WasmExportedFunction {
    construct_at_c1b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_HandleScope_a21f(
    __location: *mut HandleScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut HandleScope {
    construct_at_HandleScope_9c4c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_InlineCacheState_5b61(
    __location: *mut InlineCacheState,
    __args: InlineCacheState,
) -> *mut InlineCacheState {
    construct_at_InlineCacheState_9325(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3fce(__location: *mut LocalUnchecked_FixedArray) -> *mut LocalUnchecked_FixedArray {
    construct_at_5ba6(__location)
}

#[inline]
pub unsafe fn __construct_at_ParkedThread_ptr_dbd8(
    __location: *mut *mut ParkedThread,
    __args: *mut ParkedThread,
) -> *mut *mut ParkedThread {
    construct_at_ParkedThread_ptr_cfef(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8fd8(
    __location: *mut PersistentHandlesScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    construct_at_2a2c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_34d8(
    __location: *mut PersistentHandlesScope,
    __args: *mut crate::src::execution::isolate::Isolate,
) -> *mut PersistentHandlesScope {
    construct_at_d8a5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_33e3(
    __location: *mut PositionTableEntry,
    __args: PositionTableEntry,
) -> *mut PositionTableEntry {
    construct_at_ea6c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3d4b(__location: *mut PositionTableEntry) -> *mut PositionTableEntry {
    construct_at_066c(__location)
}

#[inline]
pub unsafe fn __construct_at_4641(
    __location: *mut PositionTableEntry,
    __args: PositionTableEntry,
) -> *mut PositionTableEntry {
    construct_at_bcff(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PropertyDetails_5f97(
    __location: *mut PropertyDetails,
    __args: PropertyDetails,
) -> *mut PropertyDetails {
    construct_at_PropertyDetails_1728(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_PropertyDetails_dec8(
    __location: *mut PropertyDetails,
    __args: PropertyDetails,
) -> *mut PropertyDetails {
    construct_at_PropertyDetails_01c9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Register_Register_Register_ptr(
    __location: *mut Register,
    __args: Register,
) -> *mut Register {
    construct_at_Register_Register_Register_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ecc8(
    __location: *mut *mut RunningThread,
    __args: *mut RunningThread,
) -> *mut *mut RunningThread {
    construct_at_fb34(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Segment_ptr_5e16(
    __location: *mut *mut Segment,
    __args: *mut Segment,
) -> *mut *mut Segment {
    construct_at_Segment_ptr_2b9c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SegmentBase_4d5d(
    __location: *mut SegmentedTableBase_SegmentBase,
    __args: SegmentedTableBase_SegmentBase,
) -> *mut SegmentedTableBase_SegmentBase {
    construct_at_SegmentBase_67c4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_45bf(
    __location: *mut Tagged_FixedArray,
    __args: Tagged_FixedArray,
) -> *mut Tagged_FixedArray {
    construct_at_96ed(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Tagged_Smi_435a(__location: *mut Tagged_Smi, __args: Tagged_Smi) -> *mut Tagged_Smi {
    construct_at_Tagged_Smi_50f1(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_1f997(
    __location: *mut Token_Value,
    __args: Token_Value,
) -> *mut Token_Value {
    __Cr_construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_35_8d3fa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmCodePointer_8b05(
    __location: *mut WasmCodePointer,
    __args: WasmCodePointer,
) -> *mut WasmCodePointer {
    construct_at_WasmCodePointer_5480(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d045(__location: *mut WithSharedManagedTag, __args: i32) -> *mut WithSharedManagedTag {
    construct_at_0b30(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_XMMRegister_9a33(__location: *mut XMMRegister, __args: XMMRegister) -> *mut XMMRegister {
    construct_at_XMMRegister_5aac(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3e66(
    __location: *mut ZoneVector_CopyAssignable,
    __args: initializer_list_CopyAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_CopyAssignable {
    construct_at_a7c2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_6b4f(
    __location: *mut ZoneVector_MoveAssignable,
    __args: initializer_list_MoveAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_MoveAssignable {
    construct_at_17c0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_59ab(
    __location: *mut ZoneVector_NotAssignable,
    __args: initializer_list_NotAssignable,
    __args_3: *mut Zone,
) -> *mut ZoneVector_NotAssignable {
    construct_at_0ce3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_35db(
    __location: *mut ZoneVector_Trivial,
    __args: initializer_list_Trivial,
    __args_3: *mut Zone,
) -> *mut ZoneVector_Trivial {
    construct_at_82df(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_AllocatedOperand_938b(
    __location: *mut AllocatedOperand,
    __args: AllocatedOperand,
) -> *mut AllocatedOperand {
    construct_at_AllocatedOperand_eae6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ConstantOperand_a382(
    __location: *mut ConstantOperand,
    __args: i32,
) -> *mut ConstantOperand {
    construct_at_ConstantOperand_6019(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FeedbackSource_1c74(
    __location: *mut FeedbackSource,
    __args: FeedbackSource,
) -> *mut FeedbackSource {
    construct_at_FeedbackSource_bc80(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ba88(
    __location: *mut *mut *mut FrameStateDescriptor,
    __args: *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    construct_at_140a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_62e2(
    __location: *mut *mut *mut FrameStateDescriptor,
    __args: *mut *mut FrameStateDescriptor,
) -> *mut *mut *mut FrameStateDescriptor {
    construct_at_8427(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ace6(
    __location: *mut *mut FrameStateDescriptor,
    __args: *mut FrameStateDescriptor,
) -> *mut *mut FrameStateDescriptor {
    construct_at_15a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_268d(
    __location: *mut *mut *mut Instruction,
    __args: *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    construct_at_9004(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ec3d(
    __location: *mut *mut *mut Instruction,
    __args: *mut *mut Instruction,
) -> *mut *mut *mut Instruction {
    construct_at_9781(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Instruction_ptr_edb9(
    __location: *mut *mut Instruction,
    __args: *mut Instruction,
) -> *mut *mut Instruction {
    construct_at_Instruction_ptr_9e28(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8303(
    __location: *mut InstructionOperand,
    __args: InstructionOperand,
) -> *mut InstructionOperand {
    construct_at_7273(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BlockCompletion_3f92(
    __location: *mut InstructionSequenceTest_BlockCompletion,
    __args: *const InstructionSequenceTest_BlockCompletion,
) -> *mut InstructionSequenceTest_BlockCompletion {
    construct_at_BlockCompletion_c439(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_LoopData_efd0(
    __location: *mut InstructionSequenceTest_LoopData,
    __args: InstructionSequenceTest_LoopData,
) -> *mut InstructionSequenceTest_LoopData {
    construct_at_LoopData_ab7d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5bbc(
    __location: *mut PersistentMap_i32_i32,
    __args: *mut Zone,
) -> *mut PersistentMap_i32_i32 {
    construct_at_e502(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Type_Type_Type_ptr(__location: *mut Type, __args: Type) -> *mut Type {
    construct_at_Type_Type_Type_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_ptr_3fff(
    __location: *mut *mut crate::src::compiler::turboshaft::graph::Block,
    __args: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut *mut crate::src::compiler::turboshaft::graph::Block {
    construct_at_Block_ptr_f9d4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b6a1(
    __location: *mut CatchScopeImpl_c43c,
    __args: *mut Assembler_GraphVisitor_edd0,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_c43c {
    construct_at_f86b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_cf6e(
    __location: *mut CatchScopeImpl_e4e8,
    __args: *mut Assembler_GraphVisitor_d67f,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_e4e8 {
    construct_at_8748(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_89f2(
    __location: *mut CatchScopeImpl_f83c,
    __args: *mut Assembler_GraphVisitor_1320,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_f83c {
    construct_at_cd85(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0a15(
    __location: *mut CatchScopeImpl_481a,
    __args: *mut Assembler_GraphVisitor_7f3a,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_481a {
    construct_at_0ab5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c1ff(
    __location: *mut CatchScopeImpl_86d1,
    __args: *mut Assembler_GraphVisitor_f472,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_86d1 {
    construct_at_83e3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_b64b(
    __location: *mut CatchScopeImpl_88a7,
    __args: *mut Assembler_GraphVisitor_accf,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_88a7 {
    construct_at_5d5e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_520f(
    __location: *mut CatchScopeImpl_65c0,
    __args: *mut Assembler_GraphVisitor_fe30,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_65c0 {
    construct_at_b243(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7318(
    __location: *mut CatchScopeImpl_c17a,
    __args: *mut Assembler_GraphVisitor_LoopPeelingReducer,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_c17a {
    construct_at_4e68(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7fc3(
    __location: *mut CatchScopeImpl_86a8,
    __args: *mut Assembler_GraphVisitor_04bb,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_86a8 {
    construct_at_645a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e467(
    __location: *mut CatchScopeImpl_6b64,
    __args: *mut Assembler_GraphVisitor_01e4,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_6b64 {
    construct_at_9ad3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4bd4(
    __location: *mut CatchScopeImpl_d851,
    __args: *mut Assembler_GraphVisitor_4f84,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_d851 {
    construct_at_a9fa(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5890(
    __location: *mut CatchScopeImpl_a56d,
    __args: *mut Assembler_GraphVisitor_79d5,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_a56d {
    construct_at_574a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_eb5c(
    __location: *mut CatchScopeImpl_b4a5,
    __args: *mut Assembler_GraphVisitor_f4d1,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_b4a5 {
    construct_at_a3bf(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_19cc(
    __location: *mut CatchScopeImpl_36f6,
    __args: *mut Assembler_GraphVisitor_d259,
    __args_3: *mut crate::src::compiler::turboshaft::graph::Block,
) -> *mut CatchScopeImpl_36f6 {
    construct_at_b8eb(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_30ca(
    __location: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    construct_at_SnapshotData_ptr_0dfd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_ae00(
    __location: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData {
    construct_at_SnapshotData_ptr_df75(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ac17(
    __location: *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
    construct_at_SnapshotData_94a1(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_8d35(
    __location: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    construct_at_SnapshotData_ptr_3274(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_cce8(
    __location: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
) -> *mut *mut SnapshotTable_i32_Data_SnapshotData {
    construct_at_SnapshotData_ptr_5558(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_aa49(
    __location: *mut SnapshotTable_i32_Data_SnapshotData,
    __args: *mut SnapshotTable_i32_Data_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_i32_Data_SnapshotData {
    construct_at_SnapshotData_2df2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_860e(
    __location: *mut *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    construct_at_SnapshotData_ptr_767b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_ptr_d84b(
    __location: *mut *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
) -> *mut *mut SnapshotTable_i32_SnapshotData {
    construct_at_SnapshotData_ptr_5221(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SnapshotData_0c39(
    __location: *mut SnapshotTable_i32_SnapshotData,
    __args: *mut SnapshotTable_i32_SnapshotData,
    __args_3: usize,
) -> *mut SnapshotTable_i32_SnapshotData {
    construct_at_SnapshotData_8f1d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9dfa(
    __location: *mut *mut SnapshotTableEntry_bool_KeyData,
    __args: *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    construct_at_3cb6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ba81(
    __location: *mut *mut SnapshotTableEntry_bool_KeyData,
    __args: *mut SnapshotTableEntry_bool_KeyData,
) -> *mut *mut SnapshotTableEntry_bool_KeyData {
    construct_at_8977(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_abef(
    __location: *mut SnapshotTableEntry_bool_KeyData,
    __args: SnapshotTableEntry_bool_KeyData,
) -> *mut SnapshotTableEntry_bool_KeyData {
    construct_at_69bf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6284(
    __location: *mut *mut SnapshotTableEntry_i32_Data,
    __args: *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    construct_at_e2f8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_be2d(
    __location: *mut *mut SnapshotTableEntry_i32_Data,
    __args: *mut SnapshotTableEntry_i32_Data,
) -> *mut *mut SnapshotTableEntry_i32_Data {
    construct_at_5550(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_df5f(
    __location: *mut SnapshotTableEntry_i32_Data,
    __args: SnapshotTableEntry_i32_Data,
) -> *mut SnapshotTableEntry_i32_Data {
    construct_at_5a9a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2486(
    __location: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __args: *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    construct_at_7df7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1c1a(
    __location: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    __args: *mut SnapshotTableEntry_i32_NoKeyData,
) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
    construct_at_b24d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_be91(
    __location: *mut SnapshotTableEntry_i32_NoKeyData,
    __args: SnapshotTableEntry_i32_NoKeyData,
) -> *mut SnapshotTableEntry_i32_NoKeyData {
    construct_at_26a0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RegisterTransfer_f7fa(
    __location: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
    __args: BytecodeRegisterOptimizerTest_RegisterTransfer,
) -> *mut BytecodeRegisterOptimizerTest_RegisterTransfer {
    construct_at_RegisterTransfer_8aa2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_GoldenCase_473d(
    __location: *mut GoldenCase,
    __args: *mut string,
    __args_3: *mut string,
    __args_4: *mut i32,
) -> *mut GoldenCase {
    construct_at_GoldenCase_5c26(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_GoldenCase_9923(__location: *mut GoldenCase, __args: *mut GoldenCase) -> *mut GoldenCase {
    construct_at_GoldenCase_4264(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestCaseData_adfb(
    __location: *mut TestCaseData,
    __args: *const TestCaseData,
) -> *mut TestCaseData {
    construct_at_TestCaseData_4a36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_StackEntry_a912(
    __location: *mut HAMT_i32_i32_Iterator__StackEntry,
    __args: HAMT_i32_i32_Iterator__StackEntry,
) -> *mut HAMT_i32_i32_Iterator__StackEntry {
    construct_at_StackEntry_b822(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_NodeType_0905(__location: *mut NodeType, __args: NodeType) -> *mut NodeType {
    construct_at_NodeType_95ec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_6b5d(
    __location: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
) -> *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner {
    construct_at_MockTaskRunner_19d2(__location)
}

#[inline]
pub unsafe fn __construct_at_Flag_Flag_Flag_ptr(__location: *mut Flag, __args: Flag) -> *mut Flag {
    construct_at_Flag_Flag_Flag_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(
    __location: *mut *mut crate::src::regexp::regexp_nodes::Node,
    __args: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut *mut crate::src::regexp::regexp_nodes::Node {
    construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Node_ptr_8fbc(
    __location: *mut *mut crate::src::regexp::regexp_nodes::Node,
    __args: *mut crate::src::regexp::regexp_nodes::Node,
) -> *mut *mut crate::src::regexp::regexp_nodes::Node {
    construct_at_Node_ptr_9030(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b139(
    __location: *mut *mut InternalFieldData,
    __args: *mut InternalFieldData,
) -> *mut *mut InternalFieldData {
    construct_at_d7fa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d3b8(
    __location: *mut *mut OneByteResource,
    __args: *mut OneByteResource,
) -> *mut *mut OneByteResource {
    construct_at_aa13(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e37b(
    __location: *mut *mut TwoByteResource,
    __args: *mut TwoByteResource,
) -> *mut *mut TwoByteResource {
    construct_at_285e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceFileMap_f8f0(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    construct_at_SourceFileMap_c510(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BreakPoint_5e73(
    __location: *mut BreakHandler_BreakPoint,
    __args: *const BreakHandler_BreakPoint,
) -> *mut BreakHandler_BreakPoint {
    construct_at_BreakPoint_560b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BreakpointValues_1a2a(
    __location: *mut CollectValuesBreakHandler_BreakpointValues,
    __args: *const CollectValuesBreakHandler_BreakpointValues,
) -> *mut CollectValuesBreakHandler_BreakpointValues {
    construct_at_BreakpointValues_62f8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CompileResolver_9b74(
    __location: *mut CompileResolver,
    __args: *mut CompilationStatus,
    __args_3: *mut string,
    __args_4: *mut crate::src::execution::isolate::Isolate,
    __args_5: *mut CppGCManaged_NativeModule_Ptr,
) -> *mut CompileResolver {
    construct_at_CompileResolver_1017(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fb7b(
    __location: *mut DebugSideTableEntry,
    __args: *const DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    construct_at_6ab0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8ba8(
    __location: *mut DebugSideTableEntry,
    __args: i32,
    __args_3: *mut vector_Value,
) -> *mut DebugSideTableEntry {
    construct_at_edce(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_0b84(
    __location: *mut DebugSideTableEntry,
    __args: *mut DebugSideTableEntry,
) -> *mut DebugSideTableEntry {
    construct_at_274a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JumpTablePatcher_61f6(
    __location: *mut JumpTablePatcher,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
    __args_5: usize,
    __args_6: usize,
    __args_7: *mut Mutex,
) -> *mut JumpTablePatcher {
    construct_at_JumpTablePatcher_f802(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_JumpTableRunner_38a2(
    __location: *mut JumpTableRunner,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: usize,
    __args_4: i32,
) -> *mut JumpTableRunner {
    construct_at_JumpTableRunner_4c51(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d59a(
    __location: *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
    __args: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle,
) -> *mut *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle {
    construct_at_1c37(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4773(
    __location: *mut *mut MockPlatform_MockJobHandle,
    __args: *mut MockPlatform_MockJobHandle,
) -> *mut *mut MockPlatform_MockJobHandle {
    construct_at_2618(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_134a(
    __location: *mut MockPlatform_MockTaskRunner,
) -> *mut MockPlatform_MockTaskRunner {
    construct_at_MockTaskRunner_52ab(__location)
}

#[inline]
pub unsafe fn __construct_at_MockTaskRunner_ade5(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner {
    construct_at_MockTaskRunner_81e6(__location)
}

#[inline]
pub unsafe fn __construct_at_TestResolver_8c6c(
    __location: *mut TestResolver,
    __args: *mut atomic_i32,
) -> *mut TestResolver {
    construct_at_TestResolver_1461(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestResolver_e700(
    __location: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
    __args: *mut crate::src::execution::isolate::Isolate,
    __args_3: *mut CompilationState,
    __args_4: *mut string,
    __args_5: *mut Handle_WasmModuleObject,
) -> *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver {
    construct_at_TestResolver_1bf8(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_96ca(__location: *mut CodeSpaceWriteScope) -> *mut CodeSpaceWriteScope {
    construct_at_9aaf(__location)
}

#[inline]
pub unsafe fn __construct_at_EmptyResolver_EmptyResolver_ptr(__location: *mut EmptyResolver) -> *mut EmptyResolver {
    construct_at_EmptyResolver_EmptyResolver_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_FuzzBinopOp_6013(__location: *mut FuzzBinopOp, __args: FuzzBinopOp) -> *mut FuzzBinopOp {
    construct_at_FuzzBinopOp_9b7b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MetricsRecorder_129b(__location: *mut MetricsRecorder) -> *mut MetricsRecorder {
    construct_at_MetricsRecorder_d11d(__location)
}

#[inline]
pub unsafe fn __construct_at_RefTypeKind_d453(__location: *mut RefTypeKind, __args: RefTypeKind) -> *mut RefTypeKind {
    construct_at_RefTypeKind_93f1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TestResolver_TestResolver_ptr(
    __location: *mut WasmCompileHelper_TestResolver,
) -> *mut WasmCompileHelper_TestResolver {
    construct_at_TestResolver_TestResolver_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_WasmElemSegment_4d19(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: SharedFlag,
    __args_4: IndependentHeapType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    construct_at_WasmElemSegment_ad59(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_WasmElemSegment_5193(
    __location: *mut WasmElemSegment,
    __args: WasmElemSegment_Status,
    __args_3: SharedFlag,
    __args_4: ValueType,
    __args_5: WasmElemSegment_ElementType,
    __args_6: i32,
    __args_7: i32,
) -> *mut WasmElemSegment {
    construct_at_WasmElemSegment_7a0e(__location, __args, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __construct_at_WasmMemory_f6fb(__location: *mut WasmMemory, __args: *mut WasmMemory) -> *mut WasmMemory {
    construct_at_WasmMemory_ba68(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmTable_1b75(__location: *mut WasmTable, __args: *mut WasmTable) -> *mut WasmTable {
    construct_at_WasmTable_43dc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_WasmTag_8de6(
    __location: *mut WasmTag,
    __args: *mut FunctionSig,
    __args_3: ModuleTypeIndex,
) -> *mut WasmTag {
    construct_at_WasmTag_10ab(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_FieldType_34cd(__location: *mut FieldType, __args: *const FieldType) -> *mut FieldType {
    construct_at_FieldType_a21e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_FieldType_28d5(__location: *mut FieldType, __args: *mut FieldType) -> *mut FieldType {
    construct_at_FieldType_6ada(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Module_Module_Module_ptr(__location: *mut Module, __args: *mut Module) -> *mut Module {
    construct_at_Module_Module_Module_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RecursionGroup_991e(
    __location: *mut RecursionGroup,
    __args: *const RecursionGroup,
) -> *mut RecursionGroup {
    construct_at_RecursionGroup_da8f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_RecursionGroup_067b(
    __location: *mut RecursionGroup,
    __args: *mut RecursionGroup,
) -> *mut RecursionGroup {
    construct_at_RecursionGroup_60ce(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SubType_SubType_ref_SubType_ptr(
    __location: *mut SubType,
    __args: *const SubType,
) -> *mut SubType {
    construct_at_SubType_SubType_ref_SubType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SubType_SubType_SubType_ptr(
    __location: *mut SubType,
    __args: *mut SubType,
) -> *mut SubType {
    construct_at_SubType_SubType_SubType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ValType_ValType_ref_ValType_ptr(
    __location: *mut ValType,
    __args: *const ValType,
) -> *mut ValType {
    construct_at_ValType_ValType_ref_ValType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ValType_ValType_ValType_ptr(
    __location: *mut ValType,
    __args: *mut ValType,
) -> *mut ValType {
    construct_at_ValType_ValType_ValType_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ecf7(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
) -> *mut ThreadWithNewIsolate {
    construct_at_93ab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bd70(
    __location: *mut ThreadWithNewIsolate,
    __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
) -> *mut ThreadWithNewIsolate {
    construct_at_9f04(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4427(
    __location: *mut WasmModuleCompiled,
    __args: *const WasmModuleCompiled,
) -> *mut WasmModuleCompiled {
    construct_at_f936(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e3b4(
    __location: *mut WasmModuleDecoded,
    __args: *const WasmModuleDecoded,
) -> *mut WasmModuleDecoded {
    construct_at_125e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1c51(
    __location: *mut WasmModuleInstantiated,
    __args: *const WasmModuleInstantiated,
) -> *mut WasmModuleInstantiated {
    construct_at_8631(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_e7e6(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_9c28a,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_a9a3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_3764(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_0eb16,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_11a1(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_76bd(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_61dc3,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_49a3(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_e165(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_dd431,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_5e82(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_1615(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_276e7,
    __args_4: *mut TaskPriority,
    __args_5: *const usize,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_b152(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_47cb(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_7f568,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_f321(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_DefaultJobState_5a13(
    __location: *mut DefaultJobState,
    __args: *mut DefaultPlatform,
    __args_3: *mut __Cr_unique_ptr_JobTest_05ebb,
    __args_4: *mut TaskPriority,
    __args_5: *mut i32,
) -> *mut DefaultJobState {
    construct_at_DefaultJobState_48b2(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __destroy_at_Value(__loc: *mut Value) { Json_dtor_2e845(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_57_4ef39(
    __loc: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_57_51725(
    __loc: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_57_ca66f(
    __loc: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestCase_TestCase_ptr_57_b3dfc(
    __loc: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
) {
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_AnyInvocable_fn(__loc: *mut absl_AnyInvocable_fn_1c00c) {
    absl_AnyInvocable_fn_1c00c::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_UnrecognizedFlag(__loc: *mut UnrecognizedFlag) { UnrecognizedFlag::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Block(__loc: *mut Block) { Block::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8a86(__loc: *mut BasicCrossThreadPersistent_GCed_69a7) {
    BasicCrossThreadPersistent_GCed_69a7::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2ffe(__loc: *mut BasicCrossThreadPersistent_GCed_e4e9) {
    BasicCrossThreadPersistent_GCed_e4e9::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_c3d3(__loc: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4) {
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_42fc(__loc: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9) {
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_3026(__loc: *mut BasicPersistent_GCed_131072_161b) {
    BasicPersistent_GCed_131072_161b::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_afc9(__loc: *mut BasicPersistent_GCed_240_StrongPersistentPolicy) {
    BasicPersistent_GCed_240_StrongPersistentPolicy::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ab42(__loc: *mut BasicPersistent_GCed_8_StrongPersistentPolicy) {
    BasicPersistent_GCed_8_StrongPersistentPolicy::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_e747(__loc: *mut BasicPersistent_EphemeronKey_9f7d) {
    BasicPersistent_EphemeronKey_9f7d::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CopyableAny(__loc: *mut CopyableAny) { CopyableAny::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DictionaryEntry_string(__loc: *mut DictionaryEntry_string) {
    DictionaryEntry_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DictionaryEntry_vector_i32(__loc: *mut DictionaryEntry_vector_i32) {
    DictionaryEntry_vector_i32::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DictionaryEntry_vector_u8(__loc: *mut DictionaryEntry_vector_u8) {
    DictionaryEntry_vector_u8::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DictionaryEntry_vector_u16(__loc: *mut DictionaryEntry_vector_u16) {
    DictionaryEntry_vector_u16::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FilePathAndData(__loc: *mut FilePathAndData) { FilePathAndData::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Input(__loc: *mut FuzzTestFuzzerImpl_Input) { FuzzTestFuzzerImpl_Input::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_StateTransition(__loc: *mut RegexpDFA_State_StateTransition) {
    RegexpDFA_State_StateTransition::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_State(__loc: *mut RegexpDFA_State) { RegexpDFA_State::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ASTNode(__loc: *mut ASTNode) { ASTNode::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_IRObject(__loc: *mut IRObject) { IRObject::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Frame(__loc: *mut Frame) { Frame::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Entry(__loc: *mut PrefilterTree_Entry) { PrefilterTree_Entry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ffc6(__loc: *mut __hash_node_e83b) { __hash_node_e83b::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_45f3(__loc: *mut __hash_node_55b8) { __hash_node_55b8::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_308c(__loc: *mut __hash_node_3016) { __hash_node_3016::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at___list_node_CopyableAny_void_ptr(__loc: *mut __list_node_CopyableAny_void_ptr) {
    __list_node_CopyableAny_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_b2f3(__loc: *mut __list_node_261e) { __list_node_261e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ebef(__loc: *mut __list_node_4eab) { __list_node_4eab::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_5729(__loc: *mut __list_node_df83) { __list_node_df83::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b41e(__loc: *mut __list_node_ff9f) { __list_node_ff9f::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_cd82(__loc: *mut __list_node_cdb3) { __list_node_cdb3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_2f9f(__loc: *mut __list_node_JumpTablePatcher_void_ptr) {
    __list_node_JumpTablePatcher_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_04f3(__loc: *mut __list_node_JumpTableRunner_void_ptr) {
    __list_node_JumpTableRunner_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f780(__loc: *mut __list_node_ThreadWithNewIsolate_void_ptr) {
    __list_node_ThreadWithNewIsolate_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_list_CopyableAny(__loc: *mut list_CopyableAny) { list_CopyableAny::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_list_ElementOfImplCorpusType(__loc: *mut list_ElementOfImplCorpusType) {
    list_ElementOfImplCorpusType::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_list_i32(__loc: *mut list_i32) { list_i32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_list_tuple_i8(__loc: *mut list_tuple_i8) { list_tuple_i8::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_0c31(__loc: *mut list_db77) { list_db77::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_c5bd(__loc: *mut list_tuple_ElementOfImplCorpusType_u8) {
    list_tuple_ElementOfImplCorpusType_u8::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a2bd(__loc: *mut list_6dd3) { list_6dd3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_list_tuple_string_CopyableAny(__loc: *mut list_tuple_string_CopyableAny) {
    list_tuple_string_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a8e2(__loc: *mut list_ff33) { list_ff33::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8db9(__loc: *mut list_98dd) { list_98dd::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8557(__loc: *mut list_c7b7) { list_c7b7::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_2e85(__loc: *mut list_c801) { list_c801::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_34ba(__loc: *mut list_tuple_u8_ElementOfImplCorpusType) {
    list_tuple_u8_ElementOfImplCorpusType::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2687(__loc: *mut list_24c3) { list_24c3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_map_i32_i32(__loc: *mut map_i32_i32) { map_i32_i32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_map_string_Value(__loc: *mut map_string_Value) { map_string_Value::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_optional_ASTNode(__loc: *mut optional_ASTNode) { optional_ASTNode::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_i32_string(__loc: *mut pair_const_i32_string) {
    pair_const_i32_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f540(__loc: *mut pair_const_i32_vector_ASTNode_ptr) {
    pair_const_i32_vector_ASTNode_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Value(__loc: *mut pair_const_string_Value) {
    pair_const_string_Value::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_pair_fn_fn(__loc: *mut pair_const_string_pair_fn_fn) {
    pair_const_string_pair_fn_fn::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d043(__loc: *mut pair_const_string_f1fd) { pair_const_string_f1fd::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_6b47(__loc: *mut pair_const_string_9b1d) { pair_const_string_9b1d::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_60bb(__loc: *mut pair_const_string_unique_ptr_Entry) {
    pair_const_string_unique_ptr_Entry::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6a78(__loc: *mut pair_const_string_5cdf) { pair_const_string_5cdf::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_ExportSnapshot(__loc: *mut pair_const_string_ExportSnapshot) {
    pair_const_string_ExportSnapshot::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Global_Module(__loc: *mut pair_const_string_Global_Module) {
    pair_const_string_Global_Module::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_230f(__loc: *mut pair_const_string_CapturedOperation) {
    pair_const_string_CapturedOperation::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_CachedKey(__loc: *mut pair_const_string_CachedKey) {
    pair_const_string_CachedKey::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ef49(__loc: *mut pair_const_string_CanonicalTypeIndex) {
    pair_const_string_CanonicalTypeIndex::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_usize_string(__loc: *mut pair_const_usize_string) {
    pair_const_usize_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_CrashKeyId_string(__loc: *mut pair_const_CrashKeyId_string) {
    pair_const_CrashKeyId_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_b925(__loc: *mut pair_362a) { pair_362a::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b38c(__loc: *mut pair_0841) { pair_0841::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_i32_vector_ASTNode_ptr(__loc: *mut pair_i32_vector_ASTNode_ptr) {
    pair_i32_vector_ASTNode_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_db2b(__loc: *mut pair_span_const_u8_9d38) { pair_span_const_u8_9d38::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_string_Value(__loc: *mut pair_string_Value) { pair_string_Value::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_string_Regexp_ptr(__loc: *mut pair_string_Regexp_ptr) {
    pair_string_Regexp_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_string_pair_fn_fn(__loc: *mut pair_string_pair_fn_fn) {
    pair_string_pair_fn_fn::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_3ad6(__loc: *mut pair_string_unique_ptr_MoveOnlyAny) {
    pair_string_unique_ptr_MoveOnlyAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_string_usize(__loc: *mut pair_string_usize) { pair_string_usize::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_string_ByteSize(__loc: *mut pair_string_ByteSize) { pair_string_ByteSize::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_unique_ptr_Task_TimeTicks(__loc: *mut pair_unique_ptr_Task_TimeTicks) {
    pair_unique_ptr_Task_TimeTicks::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_vector_i32_vector_i32(__loc: *mut pair_vector_i32_vector_i32) {
    pair_vector_i32_vector_i32::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_911c(__loc: *mut pair_3bd7) { pair_3bd7::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_u32_string(__loc: *mut pair_u32_string) { pair_u32_string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_set_i32(__loc: *mut set_i32) { set_i32::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_49ddd(
    __loc: *mut __Cr_shared_ptr_TestInfo_32115,
) {
    __Cr_shared_ptr_TestInfo_32115::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_03922(
    __loc: *mut __Cr_shared_ptr_TestInfo_48e9b,
) {
    __Cr_shared_ptr_TestInfo_48e9b::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3fd2d(
    __loc: *mut __Cr_shared_ptr_TestInfo_a4087,
) {
    __Cr_shared_ptr_TestInfo_a4087::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ebddb(
    __loc: *mut __Cr_shared_ptr_TestInfo_ace03,
) {
    __Cr_shared_ptr_TestInfo_ace03::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d5dae(
    __loc: *mut __Cr_shared_ptr_TestInfo_e1c50,
) {
    __Cr_shared_ptr_TestInfo_e1c50::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ef75b(
    __loc: *mut __Cr_shared_ptr_TestInfo_e090a,
) {
    __Cr_shared_ptr_TestInfo_e090a::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4e740(
    __loc: *mut __Cr_shared_ptr_TestInfo_70141,
) {
    __Cr_shared_ptr_TestInfo_70141::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3e218(
    __loc: *mut __Cr_shared_ptr_TestInfo_d1edd,
) {
    __Cr_shared_ptr_TestInfo_d1edd::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9fb6d(
    __loc: *mut __Cr_shared_ptr_TestInfo_dd7a5,
) {
    __Cr_shared_ptr_TestInfo_dd7a5::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_0259e(
    __loc: *mut __Cr_shared_ptr_TestInfo_292c7,
) {
    __Cr_shared_ptr_TestInfo_292c7::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4ac0e(
    __loc: *mut __Cr_shared_ptr_TestInfo_b1149,
) {
    __Cr_shared_ptr_TestInfo_b1149::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_db4f1(
    __loc: *mut __Cr_shared_ptr_TestInfo_58c94,
) {
    __Cr_shared_ptr_TestInfo_58c94::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_50246(
    __loc: *mut __Cr_shared_ptr_TestInfo_47978,
) {
    __Cr_shared_ptr_TestInfo_47978::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_243ad(
    __loc: *mut __Cr_shared_ptr_TestInfo_a4fb9,
) {
    __Cr_shared_ptr_TestInfo_a4fb9::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_dfb7c(
    __loc: *mut __Cr_shared_ptr_TestInfo_8fbc1,
) {
    __Cr_shared_ptr_TestInfo_8fbc1::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1cec3(
    __loc: *mut __Cr_shared_ptr_TestInfo_acf37,
) {
    __Cr_shared_ptr_TestInfo_acf37::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_20f4b(
    __loc: *mut __Cr_shared_ptr_TestInfo_e733f,
) {
    __Cr_shared_ptr_TestInfo_e733f::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e8010(
    __loc: *mut __Cr_shared_ptr_TestInfo_906d9,
) {
    __Cr_shared_ptr_TestInfo_906d9::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1a903(
    __loc: *mut __Cr_shared_ptr_TestInfo_36875,
) {
    __Cr_shared_ptr_TestInfo_36875::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3693f(
    __loc: *mut __Cr_shared_ptr_TestInfo_ac99e,
) {
    __Cr_shared_ptr_TestInfo_ac99e::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e248b(
    __loc: *mut __Cr_shared_ptr_TestInfo_d00de,
) {
    __Cr_shared_ptr_TestInfo_d00de::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3ef7(
    __loc: *mut __Cr_shared_ptr_TestInfo_03b8b,
) {
    __Cr_shared_ptr_TestInfo_03b8b::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_6b103(
    __loc: *mut __Cr_shared_ptr_TestInfo_f29e3,
) {
    __Cr_shared_ptr_TestInfo_f29e3::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_24c4d(
    __loc: *mut __Cr_shared_ptr_TestInfo_01db1,
) {
    __Cr_shared_ptr_TestInfo_01db1::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9a9e7(
    __loc: *mut __Cr_shared_ptr_TestInfo_26190,
) {
    __Cr_shared_ptr_TestInfo_26190::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3e92(
    __loc: *mut __Cr_shared_ptr_TestInfo_99cfa,
) {
    __Cr_shared_ptr_TestInfo_99cfa::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_412a0(
    __loc: *mut __Cr_shared_ptr_TestInfo_9a36f,
) {
    __Cr_shared_ptr_TestInfo_9a36f::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_a56cf(
    __loc: *mut __Cr_shared_ptr_TestInfo_89a4d,
) {
    __Cr_shared_ptr_TestInfo_89a4d::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ce472(
    __loc: *mut __Cr_shared_ptr_TestInfo_22a01,
) {
    __Cr_shared_ptr_TestInfo_22a01::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_c885d(
    __loc: *mut __Cr_shared_ptr_TestInfo_b693c,
) {
    __Cr_shared_ptr_TestInfo_b693c::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_7d5cd(
    __loc: *mut __Cr_shared_ptr_TestInfo_42626,
) {
    __Cr_shared_ptr_TestInfo_42626::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d0b09(
    __loc: *mut __Cr_shared_ptr_TestInfo_4a05c,
) {
    __Cr_shared_ptr_TestInfo_4a05c::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_2e893(
    __loc: *mut __Cr_shared_ptr_TestInfo_012c5,
) {
    __Cr_shared_ptr_TestInfo_012c5::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_1b4f(__loc: *mut tuple_CopyableAny_7dda) { tuple_CopyableAny_7dda::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_91d1(__loc: *mut tuple_CopyableAny_aefe) { tuple_CopyableAny_aefe::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_CopyableAny_CopyableAny(__loc: *mut tuple_CopyableAny_CopyableAny) {
    tuple_CopyableAny_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_CopyableAny(__loc: *mut tuple_CopyableAny) { tuple_CopyableAny::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_4e15(__loc: *mut tuple_b38f) { tuple_b38f::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_947c(__loc: *mut tuple_1705) { tuple_1705::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_94c0(__loc: *mut tuple_c20e) { tuple_c20e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_94a2(__loc: *mut tuple_5abf) { tuple_5abf::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8ac7(__loc: *mut tuple_8723) { tuple_8723::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_c274(__loc: *mut tuple_292b) { tuple_292b::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_6dbe(__loc: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
    tuple_ASTNode_CopyableAny_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_i32_i32_vector_u8_bool(__loc: *mut tuple_i32_i32_vector_u8_bool) {
    tuple_i32_i32_vector_u8_bool::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_i32_i32_vector_u8(__loc: *mut tuple_i32_i32_vector_u8) {
    tuple_i32_i32_vector_u8::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_list_CopyableAny(__loc: *mut tuple_list_CopyableAny) {
    tuple_list_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_list_i32_list_i32(__loc: *mut tuple_list_i32_list_i32) {
    tuple_list_i32_list_i32::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_370e(__loc: *mut tuple_fff1) { tuple_fff1::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_48e5(__loc: *mut tuple_list_tuple_string_CopyableAny) {
    tuple_list_tuple_string_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_4a10(__loc: *mut tuple_4b37) { tuple_4b37::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_21a5(__loc: *mut tuple_7018) { tuple_7018::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_efb4(__loc: *mut tuple_a178) { tuple_a178::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_c93c(__loc: *mut tuple_5bd2) { tuple_5bd2::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b521(__loc: *mut tuple_44cc) { tuple_44cc::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_set_i32_set_i32(__loc: *mut tuple_set_i32_set_i32) {
    tuple_set_i32_set_i32::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_CopyableAny(__loc: *mut tuple_string_CopyableAny) {
    tuple_string_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_string(__loc: *mut tuple_string_string) { tuple_string_string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_string_Flags_vector_u8(__loc: *mut tuple_string_Flags_vector_u8) {
    tuple_string_Flags_vector_u8::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string_Flags_vector_u16(__loc: *mut tuple_string_Flags_vector_u16) {
    tuple_string_Flags_vector_u16::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_tuple_string(__loc: *mut tuple_string) { tuple_string::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_62c3(__loc: *mut tuple_8356) { tuple_8356::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_tuple_CopyableAny(__loc: *mut tuple_tuple_CopyableAny) {
    tuple_tuple_CopyableAny::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_2386(__loc: *mut tuple_59d1) { tuple_59d1::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_cf42(__loc: *mut tuple_d73d) { tuple_d73d::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_vector_i32_i32(__loc: *mut tuple_vector_i32_i32) { tuple_vector_i32_i32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_vector_Module(__loc: *mut tuple_vector_Module) { tuple_vector_Module::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_tuple_ModuleGraphSpec(__loc: *mut tuple_ModuleGraphSpec) {
    tuple_ModuleGraphSpec::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_5442(__loc: *mut tuple_WasmOpcode_ca5a) { tuple_WasmOpcode_ca5a::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MutexTestThread(__loc: *mut unique_ptr_MutexTestThread) {
    unique_ptr_MutexTestThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_i32(__loc: *mut unique_ptr_i32) { unique_ptr_i32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_u8_array(__loc: *mut unique_ptr_u8_array) { unique_ptr_u8_array::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_u32(__loc: *mut unique_ptr_u32) { unique_ptr_u32::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_DeserializeThread(__loc: *mut unique_ptr_DeserializeThread) {
    unique_ptr_DeserializeThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_MergeThread(__loc: *mut unique_ptr_MergeThread) {
    unique_ptr_MergeThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CachedData(__loc: *mut unique_ptr_CachedData) {
    unique_ptr_CachedData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_ConsumeCodeCacheTask(__loc: *mut unique_ptr_ConsumeCodeCacheTask) {
    unique_ptr_ConsumeCodeCacheTask::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_7dcd(__loc: *mut unique_ptr_ConcurrentAllocationThread) {
    unique_ptr_ConcurrentAllocationThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f36d(__loc: *mut unique_ptr_IdentityMapOnClientThread) {
    unique_ptr_IdentityMapOnClientThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_InfiniteLooperThread(__loc: *mut unique_ptr_InfiniteLooperThread) {
    unique_ptr_InfiniteLooperThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_3f29(__loc: *mut unique_ptr_9903) { unique_ptr_9903::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_4e28(__loc: *mut unique_ptr_SharedFixedArrayAllocationThread) {
    unique_ptr_SharedFixedArrayAllocationThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a363(__loc: *mut unique_ptr_c5fa) { unique_ptr_c5fa::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_d7b7(__loc: *mut unique_ptr_SharedMapSpaceAllocationThread) {
    unique_ptr_SharedMapSpaceAllocationThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_012c(__loc: *mut unique_ptr_SharedOldSpaceAllocationThread) {
    unique_ptr_SharedOldSpaceAllocationThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_fff4(__loc: *mut unique_ptr_6b6d) { unique_ptr_6b6d::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_1ab3(__loc: *mut unique_ptr_c1d7) { unique_ptr_c1d7::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_0690(__loc: *mut unique_ptr_b3bc) { unique_ptr_b3bc::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_fa1b(__loc: *mut unique_ptr_TestingAssemblerBuffer) {
    unique_ptr_TestingAssemblerBuffer::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_0e2d(__loc: *mut unique_ptr_IsolateAllocatingThread) {
    unique_ptr_IsolateAllocatingThread::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_a45d(__loc: *mut variant_CopyableAny_dc04) { variant_CopyableAny_dc04::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_1d73(__loc: *mut variant_CopyableAny_f486) { variant_CopyableAny_f486::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_a1ab(__loc: *mut variant_d3fa) { variant_d3fa::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_e333(__loc: *mut variant_e1d0) { variant_e1d0::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_e3c5(__loc: *mut variant_00fe) { variant_00fe::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_4c7b(__loc: *mut variant_37e9) { variant_37e9::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b893(__loc: *mut variant_FunctionType_a37b) { variant_FunctionType_a37b::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Value(__loc: *mut __Cr_vector_Value_e452e) { __Cr_vector_Value_e452e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_LastEdgeAndCounter(__loc: *mut vector_LastEdgeAndCounter) {
    vector_LastEdgeAndCounter::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_bool(__loc: *mut vector_bool) { vector_bool::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Edge(__loc: *mut vector_Edge) { vector_Edge::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_DriverActionSpec(__loc: *mut vector_DriverActionSpec) {
    vector_DriverActionSpec::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_EdgeSpec(__loc: *mut vector_EdgeSpec) { vector_EdgeSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_SourceModuleSpec(__loc: *mut vector_SourceModuleSpec) {
    vector_SourceModuleSpec::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_StmtSpec(__loc: *mut vector_StmtSpec) { vector_StmtSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_SyntheticModuleKind(__loc: *mut vector_SyntheticModuleKind) {
    vector_SyntheticModuleKind::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_FuzzBinopOp(__loc: *mut vector_FuzzBinopOp) { vector_FuzzBinopOp::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_FieldType(__loc: *mut vector_FieldType) { vector_FieldType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Module(__loc: *mut vector_Module) { vector_Module::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_RecursionGroup(__loc: *mut vector_RecursionGroup) {
    vector_RecursionGroup::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_vector_SubType(__loc: *mut vector_SubType) { vector_SubType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_ValType(__loc: *mut vector_ValType) { vector_ValType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Matcher_i32_ref(__loc: *mut Matcher_i32_ref) {
    ((**(__loc as *const *const Matcher_i32_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d078(__loc: *mut Matcher_f37d) {
    ((**(__loc as *const *const Matcher_f37d_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_string_ref(__loc: *mut Matcher_string_ref) {
    ((**(__loc as *const *const Matcher_string_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_u8_ref(__loc: *mut Matcher_u8_ref) {
    ((**(__loc as *const *const Matcher_u8_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_u32_ref(__loc: *mut Matcher_u32_ref) {
    ((**(__loc as *const *const Matcher_u32_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_u16_ref(__loc: *mut Matcher_u16_ref) {
    ((**(__loc as *const *const Matcher_u16_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_TryAbortResult_ref(__loc: *mut Matcher_TryAbortResult_ref) {
    ((**(__loc as *const *const Matcher_TryAbortResult_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_BasicBlock_ptr_ref(__loc: *mut Matcher_BasicBlock_ptr_ref) {
    ((**(__loc as *const *const Matcher_BasicBlock_ptr_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_Node_ptr(__loc: *mut Matcher_Node_ptr) {
    ((**(__loc as *const *const Matcher_Node_ptr_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Matcher_Node_ptr_ref(__loc: *mut Matcher_Node_ptr_ref) {
    ((**(__loc as *const *const Matcher_Node_ptr_ref_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a21f4(__loc: *mut testing_OnceAction_fn_b5201) {
    testing_OnceAction_fn_b5201::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_d3c44(__loc: *mut testing_OnceAction_fn_5842d) {
    testing_OnceAction_fn_5842d::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a49ad(__loc: *mut testing_OnceAction_fn_9f2f6) {
    testing_OnceAction_fn_9f2f6::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_e4f0(__loc: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32) {
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_abc7a(__loc: *mut testing_OnceAction_fn_0502b) {
    testing_OnceAction_fn_0502b::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_e9a69(__loc: *mut testing_OnceAction_fn_4c147) {
    testing_OnceAction_fn_4c147::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_8a93e(__loc: *mut testing_OnceAction_fn_4ad44) {
    testing_OnceAction_fn_4ad44::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_81d5(__loc: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction) {
    OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_046b4(__loc: *mut testing_OnceAction_fn_a9deb) {
    testing_OnceAction_fn_a9deb::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_7fd67(__loc: *mut testing_OnceAction_fn_b2a95) {
    testing_OnceAction_fn_b2a95::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_55b70(
    __loc: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ae9f0(
    __loc: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_d072_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_fab2b(
    __loc: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_59c7a(
    __loc: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_cbc4b(
    __loc: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_84242(
    __loc: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_01a62(
    __loc: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4e59b(
    __loc: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_6cc9f(
    __loc: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9efa3(
    __loc: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_9591_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_af519(
    __loc: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_28481(
    __loc: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_cc61_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_bb76c(
    __loc: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_1ec9_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c3d2f(
    __loc: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_f291_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_86d2d(
    __loc: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_d5b8_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_8ebe3(
    __loc: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_e542_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_46d0c(
    __loc: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_6b70_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_77fde(
    __loc: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_a031_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_5b95b(
    __loc: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_35d5_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_436e4(
    __loc: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_86e2_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_f6705(
    __loc: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_ab71_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_2a00d(
    __loc: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_6818_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4f858(
    __loc: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_ee71_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_260a5(
    __loc: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_7b415(
    __loc: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_45f33(
    __loc: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_9090_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ad9f5(
    __loc: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_e22d_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c8259(
    __loc: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_8d2e_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9ccf2(
    __loc: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_03b1_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9c111(
    __loc: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4a14f(
    __loc: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_b4c7_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_00495(
    __loc: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_296c7(
    __loc: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
) {
    ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_OnceImpl_usize(__loc: *mut ReturnAction_i32_OnceImpl_usize) {
    ReturnAction_i32_OnceImpl_usize::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_ModuleGraphSpec(__loc: *mut ModuleGraphSpec) { ModuleGraphSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SourceModuleSpec(__loc: *mut SourceModuleSpec) { SourceModuleSpec::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Global_Function(__loc: *mut Global_Function) { Global_Function::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Global_Module(__loc: *mut Global_Module) { Global_Module::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_NonTrivial_i32(__loc: *mut NonTrivial_i32) { NonTrivial_i32::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_b720b(__loc: *mut MockTaskRunner) {
    ((**(__loc as *const *const MockTaskRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_SnapshotSourceScopeData(__loc: *mut SnapshotSourceScopeData) {
    SnapshotSourceScopeData::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_VariableDefinition(__loc: *mut VariableDefinition) { VariableDefinition::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Chunk(__loc: *mut Collector_i32_Chunk) { Collector_i32_Chunk::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_DeleteCounter(__loc: *mut DeleteCounter) { DeleteCounter::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_GoldenCase(__loc: *mut GoldenCase) { GoldenCase::dtor(__loc); }

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_9f008(
    __loc: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
) {
    crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_TorqueMessage(__loc: *mut TorqueMessage) { TorqueMessage::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BreakPoint(__loc: *mut BreakHandler_BreakPoint) { BreakHandler_BreakPoint::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BreakpointValues(__loc: *mut CollectValuesBreakHandler_BreakpointValues) {
    CollectValuesBreakHandler_BreakpointValues::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CompileResolver(__loc: *mut CompileResolver) {
    ((**(__loc as *const *const CompileResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_DebugSideTableEntry(__loc: *mut DebugSideTableEntry) { DebugSideTableEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_JumpTablePatcher(__loc: *mut JumpTablePatcher) {
    ((**(__loc as *const *const JumpTablePatcher_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_JumpTableRunner(__loc: *mut JumpTableRunner) {
    ((**(__loc as *const *const JumpTableRunner_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_ebf23(__loc: *mut MockPlatform_MockTaskRunner) {
    MockPlatform_MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_3c3d3(
    __loc: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner,
) {
    crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockTaskRunner::dtor(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_57_938c4(
    __loc: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
) {
    ((**(__loc as *const *const TestResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_57_32757(__loc: *mut TestResolver) {
    ((**(__loc as *const *const crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver_vtable))
        .destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_EmptyResolver(__loc: *mut EmptyResolver) {
    ((**(__loc as *const *const EmptyResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_MetricsRecorder(__loc: *mut MetricsRecorder) {
    ((**(__loc as *const *const MetricsRecorder_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __Cr___destroy_at_TestResolver_TestResolver_ptr_57_c89f9(__loc: *mut WasmCompileHelper_TestResolver) {
    ((**(__loc as *const *const WasmCompileHelper_TestResolver_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn __destroy_at_FunctionType(__loc: *mut FunctionType) { FunctionType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Module(__loc: *mut Module) { Module::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_RecursionGroup(__loc: *mut RecursionGroup) { RecursionGroup::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_StructType(__loc: *mut StructType) { StructType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_SubType(__loc: *mut SubType) { SubType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ThreadWithNewIsolate(__loc: *mut ThreadWithNewIsolate) {
    ((**(__loc as *const *const ThreadWithNewIsolate_vtable)).destroy)(__loc);
}

#[inline]
pub unsafe fn destroy_at_unique_ptr_i32(__loc: *mut unique_ptr_i32) { __destroy_at_unique_ptr_i32(__loc); }

#[inline]
pub unsafe fn destroy_at_4276(__loc: *mut variant_00fe) { __destroy_at_e3c5(__loc); }
