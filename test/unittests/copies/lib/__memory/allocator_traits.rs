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

use crate::experimental::fuzztests::modules_fuzztest::{
    DefaultExportKind, DriverActionKind, DriverActionSpec, EdgeKind, EdgeSpec, ModuleGraphSpec,
    ModuleGraphTest_ExportSnapshot, OpKind, SourceModuleSpec, StmtSpec, SyntheticModuleKind, ThenExportSpec,
    ThenSettleKind, WrapperKind,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Module, Local_Object, Local_String_};
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_persistent_handle::{Global_Function, Global_Module};
use crate::include::v8_platform::TaskPriority;
use crate::include::v8_script::ScriptCompiler_CachedData;
use crate::include::v8_traced_handle::TracedReference_Object;
use crate::lib::__atomic::atomic::atomic_i32;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66};
use crate::lib::__memory::allocator::{allocator_9476, allocator_adf1, allocator_pair_string_string, allocator_string};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_7034, allocator_traits_77e5, allocator_traits_allocator_pair_string_string,
    allocator_traits_allocator_string,
};
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__utility::pair::{
    pair_const_i8_ptr_const_i8_ptr, pair_const_string_usize, pair_i32_i32, pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_string;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::array::array_i32_4;
use crate::lib::json::value::Value;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::flags::internal::flag::{
    FlagOps_Duration_AlignedSpace, FlagOps_TimeBudgetType_AlignedSpace, FlagOps_bool_AlignedSpace,
    FlagOps_optional_bool_AlignedSpace, FlagOps_optional_string_AlignedSpace, FlagOps_optional_usize_AlignedSpace,
    FlagOps_string_AlignedSpace, FlagOps_usize_AlignedSpace,
};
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
use crate::src::builtins::copies::lib::__memory::allocator_traits::allocator_traits_4d06;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{InlineCacheState, WasmCodePointer};
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand, LocationOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::ElementAccess;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::Flags;
use crate::src::copies::lib::__hash_table::{
    __hash_node_OpIndex_void_ptr, __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_const_u16_ptr_b8fd7;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_Block_ptr_8552e, __Cr_allocator_Chunk_3b87f, __Cr_allocator_Type_a33b9, __Cr_allocator_Value_dfcb7,
    allocator_0769, allocator_1217, allocator_5c83, allocator_6c41, allocator_9dfe, allocator_CustomSpaceIndex,
    allocator_DefaultJobState, allocator_DirectHandleUnchecked_String_, allocator_Handle_JSFunction,
    allocator_Handle_Map, allocator_Handle_Script, allocator_HeapObjectHeader_ptr, allocator_InstructionOperand,
    allocator_NumberFormatSpan, allocator_RefTypeKind, allocator_Tagged_Object, allocator_WasmElemSegment,
    allocator_WasmMemory, allocator_WasmTable, allocator_WasmTag, allocator___tree_node_i32_void_ptr,
    allocator___tree_node_u32_void_ptr, allocator___tree_node_usize_void_ptr, allocator___tree_node_void_ptr_void_ptr,
    allocator_ab4d, allocator_dba3, allocator_f32, allocator_i16, allocator_i32, allocator_i8_ptr,
    allocator_string_view, allocator_u32, allocator_u8, allocator_unique_ptr_CustomSpaceBase, allocator_vector_u16,
    allocator_vector_u8,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_Block_ptr_aba34, __Cr_allocator_traits_allocator_Chunk_96d65,
    __Cr_allocator_traits_allocator_Type_f2c7b, __Cr_allocator_traits_allocator_Value_76c39, allocator_traits_0544,
    allocator_traits_12dc, allocator_traits_1cb2, allocator_traits_2277, allocator_traits_2462, allocator_traits_623f,
    allocator_traits_78ff, allocator_traits_7d7f, allocator_traits_8989, allocator_traits_RecyclingZoneAllocator_i32,
    allocator_traits_StrongRootAllocator_usize, allocator_traits_ZoneAllocator_u32,
    allocator_traits_allocator_CustomSpaceIndex, allocator_traits_allocator_DefaultJobState,
    allocator_traits_allocator_Handle_JSFunction, allocator_traits_allocator_Handle_Map,
    allocator_traits_allocator_Handle_Script, allocator_traits_allocator_HeapObjectHeader_ptr,
    allocator_traits_allocator_InstructionOperand, allocator_traits_allocator_NumberFormatSpan,
    allocator_traits_allocator_RefTypeKind, allocator_traits_allocator_Tagged_Object,
    allocator_traits_allocator_WasmElemSegment, allocator_traits_allocator_WasmMemory,
    allocator_traits_allocator_WasmTable, allocator_traits_allocator_WasmTag, allocator_traits_allocator_f32,
    allocator_traits_allocator_i16, allocator_traits_allocator_i32, allocator_traits_allocator_i8_ptr,
    allocator_traits_allocator_string_view, allocator_traits_allocator_u32, allocator_traits_allocator_u8,
    allocator_traits_allocator_vector_u16, allocator_traits_allocator_vector_u8, allocator_traits_c793,
    allocator_traits_d040, allocator_traits_d942, allocator_traits_e2ee, allocator_traits_f64e, allocator_traits_fb7d,
};
use crate::src::copies::lib::__memory::construct_at::{
    __Cr___construct_at_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ref_42_9d5cd,
    __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1,
    __Cr___construct_at_u16_u16_ref_u16_ptr_u16_ptr_u16_ref_42_1a214,
    __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_cb0cb,
    __Cr___construct_at_u8_u8_ref_u8_ptr_u8_ptr_u8_ref_42_66bce, __construct_at_1d6a, __construct_at_3ca5,
    __construct_at_5f54, __construct_at_9e14, __construct_at_BasePage_ptr_7893, __construct_at_NormalPage_ptr_93c1,
    __construct_at_OpIndex_OpIndex_ref_OpIndex_ptr, __construct_at_Type_Type_ref_Type_ptr,
    __construct_at_const_i8_ptr_9d2f, __construct_at_d3d9, __construct_at_f32_f32_ref_f32_ptr,
    __construct_at_f64_f64_ref_f64_ptr, __construct_at_i16_i16_ref_i16_ptr, __construct_at_i32_i32_i32_ptr,
    __construct_at_i32_i32_ptr, __construct_at_isize_isize_isize_ptr, __construct_at_isize_isize_ref_isize_ptr,
    __construct_at_pair_i32_i32_255a, __construct_at_u32_u32_u32_ptr, __construct_at_usize_usize_ptr,
    __construct_at_usize_usize_usize_ptr, __construct_at_void_ptr_void_ptr_void_ptr_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase,
    unique_ptr_u8_array,
};
use crate::src::copies::lib::__tree::{
    __tree_node_InstructionOperand_void_ptr, __tree_node_OpIndex_void_ptr, __tree_node_i32_void_ptr,
    __tree_node_usize_void_ptr,
};
use crate::src::copies::lib::__utility::pair::{
    pair_const_i32_Constant, pair_const_i32_String16, pair_const_i32_i32, pair_const_string_i32,
    pair_const_u32_BranchHintMap, pair_const_u32_CompilationPriority, pair_const_u32_i32, pair_const_usize_i32,
    pair_usize_i32,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_Value, vector_i32};
use crate::src::copies::lib::array::{array_u8_16, array_u8_32, array_usize_4};
use crate::src::copies::lib::map::map_i32_i32;
use crate::src::copies::lib::set::set_i32;
use crate::src::copies::lib::tuple::{
    __Cr_tuple_i32_ref_2c637, __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_u32_ref_e6c8d,
    __Cr_tuple_usize_ref_70780, tuple_bool, tuple_i32, tuple_string_view_ref, tuple_u32,
};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{
    DirectHandleUnchecked_String_, Handle_FixedArray, Handle_HeapNumber, Handle_JSArray, Handle_JSFunction, Handle_Map,
    Handle_Name, Handle_Script, Handle_String_, Handle_WasmExportedFunction, Handle_WasmModuleObject,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::heap::StrongRootAllocator_usize;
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
use crate::src::regexp::regexp_nodes::Node;
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::copies::lib::__hash_table::{__hash_node_0dda, __hash_node_base_5ed9};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_4e6e, allocator_Symbol_ptr, allocator_TorqueMessage, allocator_a10f, allocator_aecf,
    allocator_vector_string,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c6, allocator_traits_342b, allocator_traits_allocator_Symbol_ptr,
    allocator_traits_allocator_TorqueMessage, allocator_traits_allocator_vector_string, allocator_traits_c916,
};
use crate::src::torque::copies::lib::__tree::__tree_node_c7d7;
use crate::src::torque::copies::lib::__utility::pair::{pair_const_string_JsonValue, pair_const_string_bool};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::utils::TorqueMessage;
use crate::src::utils::boxed_float::Float32;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, GenericKind, IndependentHeapType, ModuleTypeIndex, Nullability, RefTypeKind, ValueType,
};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module::{
    AddressType, WasmElemSegment, WasmElemSegment_ElementType, WasmElemSegment_Status, WasmMemory, WasmTable, WasmTag,
};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{
    RecyclingZoneAllocator_i32, ZoneAllocator_5546, ZoneAllocator_u32, ZoneIntAllocator,
};
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_const_void_ptr, allocator_eb02, allocator_shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_const_void_ptr, allocator_traits_d4f3, allocator_traits_fe66,
};
use crate::test_::common::copies::lib::__memory::construct_at::__construct_at_vector_u16_a8dc;
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__tree::__tree_node___value_type_i32_u32_void_ptr;
use crate::test_::common::copies::lib::__utility::pair::pair_const_i32_u32;
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_Handle_Name, allocator_TestPlatform, allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Handle_Name, allocator_traits_allocator_TestPlatform,
    allocator_traits_allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::base::smallmap_unittest::MoveOnlyType_usize;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::regalloc::register_allocator_unittest::ParameterType;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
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
use crate::test_::unittests::copies::include::v8_internal::{
    StrongRootAllocator___list_node_usize_void_ptr, StrongRootAllocator___tree_node_usize_void_ptr,
    internal_StrongRootAllocator_Wrapped_5e260,
};
use crate::test_::unittests::copies::include::v8_local_handle::LocalUnchecked_FixedArray;
use crate::test_::unittests::copies::lib::__hash_table::{
    __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d, __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
    __hash_node_3016, __hash_node_55b8, __hash_node_85c7, __hash_node_CanonicalTypeIndex_void_ptr,
    __hash_node_InlineCacheState_void_ptr, __hash_node_NodeType_void_ptr, __hash_node_base_0efd, __hash_node_base_1b82,
    __hash_node_base_4205, __hash_node_base_5825, __hash_node_base_6bce, __hash_node_base_8d7a, __hash_node_base_a077,
    __hash_node_base_b491, __hash_node_base_f396, __hash_node_base_f664, __hash_node_base_ff68,
    __hash_node_const_HeapEntry_ptr_void_ptr, __hash_node_const_i8_ptr_void_ptr, __hash_node_e83b,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_AlignedSpace_0b67f, __Cr_allocator_AlignedSpace_0f074, __Cr_allocator_AlignedSpace_36c80,
    __Cr_allocator_AlignedSpace_3cb66, __Cr_allocator_AlignedSpace_3edb0, __Cr_allocator_AlignedSpace_6a8d4,
    __Cr_allocator_AlignedSpace_a841a, __Cr_allocator_AlignedSpace_f7226, __Cr_allocator_Chunk_773b5,
    __Cr_allocator_Chunk_ad100, __Cr_allocator_IndexValue_31d6c, __Cr_allocator_IndexValue_47070,
    __Cr_allocator_InstantiationInfo_1058b, __Cr_allocator_InstantiationInfo_1c79e,
    __Cr_allocator_InstantiationInfo_2600a, __Cr_allocator_InstantiationInfo_272bc,
    __Cr_allocator_InstantiationInfo_2ca35, __Cr_allocator_InstantiationInfo_43040,
    __Cr_allocator_InstantiationInfo_4a470, __Cr_allocator_InstantiationInfo_4c001,
    __Cr_allocator_InstantiationInfo_4c1fc, __Cr_allocator_InstantiationInfo_4cebd,
    __Cr_allocator_InstantiationInfo_4d724, __Cr_allocator_InstantiationInfo_4e9d8,
    __Cr_allocator_InstantiationInfo_57bc6, __Cr_allocator_InstantiationInfo_60d85,
    __Cr_allocator_InstantiationInfo_6e622, __Cr_allocator_InstantiationInfo_6feea,
    __Cr_allocator_InstantiationInfo_77d43, __Cr_allocator_InstantiationInfo_8782a,
    __Cr_allocator_InstantiationInfo_9bea0, __Cr_allocator_InstantiationInfo_a0773,
    __Cr_allocator_InstantiationInfo_b09ba, __Cr_allocator_InstantiationInfo_b4e96,
    __Cr_allocator_InstantiationInfo_c0681, __Cr_allocator_InstantiationInfo_c19dc,
    __Cr_allocator_InstantiationInfo_c37ff, __Cr_allocator_InstantiationInfo_c462e,
    __Cr_allocator_InstantiationInfo_c6a93, __Cr_allocator_InstantiationInfo_ccda7,
    __Cr_allocator_InstantiationInfo_d04da, __Cr_allocator_InstantiationInfo_d342d,
    __Cr_allocator_InstantiationInfo_e6f6c, __Cr_allocator_InstantiationInfo_e7b66,
    __Cr_allocator_InstantiationInfo_f7089, __Cr_allocator_Lambda_20cc3, __Cr_allocator_Lambda_487b5,
    __Cr_allocator_Lambda_790e4, __Cr_allocator_Lambda_81981, __Cr_allocator_Lambda_8a9e9, __Cr_allocator_Lambda_90fbc,
    __Cr_allocator_Lambda_9a196, __Cr_allocator_Lambda_abe67, __Cr_allocator_Lambda_c4585, __Cr_allocator_Lambda_d9188,
    __Cr_allocator_Lambda_e9ee4, __Cr_allocator_Lambda_fa120, __Cr_allocator_Lambda_fb430, __Cr_allocator_Lambda_fea2d,
    __Cr_allocator_LeafNode_ptr_24e06, __Cr_allocator_LeafNode_ptr_30386, __Cr_allocator_LeafNode_ptr_44096,
    __Cr_allocator_LeafNode_ptr_d6e66, __Cr_allocator_LeafNode_ptr_e0ec2, __Cr_allocator_MockTaskRunner_70191,
    __Cr_allocator_MockTaskRunner_78e73, __Cr_allocator_MockTaskRunner_dc469, __Cr_allocator_MockTaskRunner_f73bf,
    __Cr_allocator_OnceAction_fn_01d1c, __Cr_allocator_OnceAction_fn_12dd2, __Cr_allocator_OnceAction_fn_545b0,
    __Cr_allocator_OnceAction_fn_55b5d, __Cr_allocator_OnceAction_fn_8c7c9, __Cr_allocator_OnceAction_fn_9b26a,
    __Cr_allocator_OnceAction_fn_9d6ef, __Cr_allocator_OnceAction_fn_c1490, __Cr_allocator_SharedOperator_da978,
    __Cr_allocator_SharedOperator_e1a16, __Cr_allocator_State_8f3d0, __Cr_allocator_TestCase_207b2,
    __Cr_allocator_TestCase_d66e8, __Cr_allocator_TestCase_db987, __Cr_allocator_TestCase_f53b5,
    __Cr_allocator_TestResolver_5deff, __Cr_allocator_TestResolver_e0773, __Cr_allocator_TestResolver_fa028,
    __Cr_allocator_TreeNodeBase_ptr_0f807, __Cr_allocator_TreeNodeBase_ptr_220a8,
    __Cr_allocator_TreeNodeBase_ptr_7697b, __Cr_allocator_TreeNodeBase_ptr_832df,
    __Cr_allocator_TreeNodeBase_ptr_84652, __Cr_allocator_Value_56af6, __Cr_allocator_Value_e93dc,
    __Cr_allocator_Wrapped_828e5, __Cr_allocator_Wrapped_b1da8, __Cr_allocator_shared_ptr_TestInfo_01699,
    __Cr_allocator_shared_ptr_TestInfo_03c28, __Cr_allocator_shared_ptr_TestInfo_094b5,
    __Cr_allocator_shared_ptr_TestInfo_0f17a, __Cr_allocator_shared_ptr_TestInfo_14141,
    __Cr_allocator_shared_ptr_TestInfo_1705b, __Cr_allocator_shared_ptr_TestInfo_1d3bc,
    __Cr_allocator_shared_ptr_TestInfo_1f10d, __Cr_allocator_shared_ptr_TestInfo_2511b,
    __Cr_allocator_shared_ptr_TestInfo_3478e, __Cr_allocator_shared_ptr_TestInfo_37044,
    __Cr_allocator_shared_ptr_TestInfo_41b81, __Cr_allocator_shared_ptr_TestInfo_4d600,
    __Cr_allocator_shared_ptr_TestInfo_57e34, __Cr_allocator_shared_ptr_TestInfo_584f1,
    __Cr_allocator_shared_ptr_TestInfo_5f218, __Cr_allocator_shared_ptr_TestInfo_626b4,
    __Cr_allocator_shared_ptr_TestInfo_69515, __Cr_allocator_shared_ptr_TestInfo_6a51f,
    __Cr_allocator_shared_ptr_TestInfo_6ce2e, __Cr_allocator_shared_ptr_TestInfo_77cfb,
    __Cr_allocator_shared_ptr_TestInfo_8ccd6, __Cr_allocator_shared_ptr_TestInfo_9aaa4,
    __Cr_allocator_shared_ptr_TestInfo_a593d, __Cr_allocator_shared_ptr_TestInfo_c9bd9,
    __Cr_allocator_shared_ptr_TestInfo_cb8e5, __Cr_allocator_shared_ptr_TestInfo_d9503,
    __Cr_allocator_shared_ptr_TestInfo_dd6b8, __Cr_allocator_shared_ptr_TestInfo_ded6c,
    __Cr_allocator_shared_ptr_TestInfo_e0e62, __Cr_allocator_shared_ptr_TestInfo_e90b8,
    __Cr_allocator_shared_ptr_TestInfo_f08de, __Cr_allocator_shared_ptr_TestInfo_fb6b8, allocator_02e1, allocator_0420,
    allocator_046f, allocator_07af, allocator_0b87, allocator_0c54, allocator_0c7a, allocator_0d14, allocator_0e19,
    allocator_0e9e, allocator_1011, allocator_1143, allocator_1172, allocator_11ad, allocator_154b, allocator_176d,
    allocator_17cc, allocator_1844, allocator_1975, allocator_1ae5, allocator_1c61, allocator_1c93, allocator_1d39,
    allocator_1dbf, allocator_1f0c, allocator_208e, allocator_2191, allocator_2225, allocator_2245, allocator_24fb,
    allocator_2503, allocator_2638, allocator_2903, allocator_2980, allocator_2981, allocator_29d9, allocator_2c53,
    allocator_2c6d, allocator_2d38, allocator_2d65, allocator_2d86, allocator_2ed2, allocator_329d, allocator_32cd,
    allocator_356a, allocator_369f, allocator_36b4, allocator_36cd, allocator_375c, allocator_39d9, allocator_3b40,
    allocator_3cba, allocator_3db1, allocator_3e41, allocator_3ee4, allocator_419f, allocator_45a4, allocator_4941,
    allocator_4abd, allocator_4b02, allocator_4b70, allocator_4c58, allocator_504b, allocator_514c, allocator_5206,
    allocator_5221, allocator_5241, allocator_5308, allocator_5354, allocator_5460, allocator_570f, allocator_5891,
    allocator_589b, allocator_5bcc, allocator_60f0, allocator_6132, allocator_6304, allocator_63d3, allocator_63ff,
    allocator_641b, allocator_6712, allocator_69e3, allocator_6ab5, allocator_6aba, allocator_6b8a, allocator_6cb4,
    allocator_6e22, allocator_6e99, allocator_7137, allocator_72b9, allocator_7444, allocator_750f, allocator_75ea,
    allocator_7622, allocator_767c, allocator_77ff, allocator_7986, allocator_7a9c, allocator_7c77, allocator_8197,
    allocator_8216, allocator_822b, allocator_8295, allocator_8319, allocator_8335, allocator_8405, allocator_8435,
    allocator_84fc, allocator_856a, allocator_856f, allocator_8671, allocator_8761, allocator_87bb, allocator_887d,
    allocator_88eb, allocator_894b, allocator_8b79, allocator_8ccc, allocator_910e, allocator_92fa, allocator_94d0,
    allocator_951f, allocator_9669, allocator_9aa3, allocator_9b15, allocator_9b88, allocator_9bb9, allocator_9c8f,
    allocator_9eac, allocator_9f39, allocator_ASTNode, allocator_ASTNode_ptr, allocator_AddOrSub128,
    allocator_AddState, allocator_AddressType, allocator_AlignedType_1, allocator_AlignedType_2,
    allocator_AllocatedOperand, allocator_Allocation, allocator_AnyInvocable_fn, allocator_ArchShuffle,
    allocator_ArrayType, allocator_BinaryOperation, allocator_Block, allocator_BlockCompletion, allocator_BoundedLoop,
    allocator_BoundedPartialLoop, allocator_BreakPoint, allocator_BreakpointValues, allocator_CompileResolver,
    allocator_CompileType, allocator_ConstantOperand, allocator_CopyableAny, allocator_DebugSideTableEntry,
    allocator_DefaultExportKind, allocator_DeleteCounter, allocator_DeleteNative, allocator_DictionaryEntry_string,
    allocator_DictionaryEntry_vector_i32, allocator_DictionaryEntry_vector_u16, allocator_DictionaryEntry_vector_u8,
    allocator_DirectHandleUnchecked_HeapNumber, allocator_DirectHandleUnchecked_JSObject, allocator_DriverActionKind,
    allocator_DriverActionSpec, allocator_Edge, allocator_EdgeKind, allocator_EdgeSpec, allocator_ElementAccess,
    allocator_ElementOfImplCorpusType, allocator_EmptyResolver, allocator_Entry, allocator_FeedbackSlot,
    allocator_FeedbackSource, allocator_FieldType, allocator_FilePathAndData, allocator_Flag, allocator_FlagAndName,
    allocator_Flags, allocator_Float32, allocator_Float32Type, allocator_Float64Type, allocator_Frame,
    allocator_FrameStateDescriptor_ptr, allocator_FrameStateDescriptor_ptr_ptr, allocator_FunctionId,
    allocator_FunctionType, allocator_FuzzBinopOp, allocator_FuzzExtMulPairwiseTree, allocator_FuzzTest,
    allocator_FuzzTest_ptr, allocator_GenerationLimit, allocator_GenericKind, allocator_Global_Function,
    allocator_Global_Module, allocator_GoldenCase, allocator_Handle_FixedArray, allocator_Handle_HeapNumber,
    allocator_Handle_JSArray, allocator_Handle_String_, allocator_Handle_WasmExportedFunction, allocator_IRObject,
    allocator_Input, allocator_Input_ptr, allocator_Inst, allocator_InstCond, allocator_Instruction_ptr,
    allocator_Instruction_ptr_ptr, allocator_InternalFieldData_ptr, allocator_Isolate_ptr, allocator_Job,
    allocator_LastEdgeAndCounter, allocator_LoadWithToInt64Extension, allocator_LocalUnchecked_FixedArray,
    allocator_Local_String_, allocator_Location, allocator_LoopData, allocator_MachInst2,
    allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_TryAbortResult_ref, allocator_Matcher_i32_ref, allocator_Matcher_string_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_MemoryAccess,
    allocator_MetricsRecorder, allocator_MicrotaskQueueTestConfig, allocator_MockForegroundTaskRunner,
    allocator_Module, allocator_ModuleGraphSpec, allocator_Node_ptr, allocator_NonTrivial_i32, allocator_Nullability,
    allocator_NumType, allocator_ObjectRequest, allocator_OldLimit, allocator_OnceImpl_usize,
    allocator_OneByteResource_ptr, allocator_OpKind, allocator_OverflowBinopOp, allocator_ParameterType,
    allocator_ParkedThread_ptr, allocator_PersistentMap_i32_i32, allocator_PositionTableEntry, allocator_Prefilter_ptr,
    allocator_PropertyDetails, allocator_PureOperator, allocator_RE2_ptr, allocator_RecursionGroup, allocator_RefType,
    allocator_Regexp_ptr, allocator_Register, allocator_RegisterTransfer, allocator_RuneRange,
    allocator_RunningThread_ptr, allocator_ScopeType, allocator_SegmentBase, allocator_Segment_ptr,
    allocator_SharedFlag, allocator_ShuffleWithZeroInput, allocator_Simd128, allocator_SnapshotScopeId,
    allocator_SnapshotSourceScopeData, allocator_SnapshotSourceScopeData_ptr, allocator_SourceModuleSpec,
    allocator_Splice, allocator_StackEntry, allocator_StateTransition, allocator_State_ptr, allocator_State_ptr_ptr,
    allocator_StmtSpec, allocator_StructType, allocator_SubType, allocator_SwizzleConstants,
    allocator_SyntheticModuleKind, allocator_Tagged_FixedArray, allocator_TestCaseData, allocator_TestClass1,
    allocator_ThenExportSpec, allocator_ThenSettleKind, allocator_Thread, allocator_ThreadId, allocator_Thread_ptr,
    allocator_TracedReferenceWrapper_ptr, allocator_TracedReference_Object, allocator_TrapHandlerStyle,
    allocator_TwoByteResource_ptr, allocator_UnrecognizedFlag, allocator_ValType, allocator_VariableDefinition,
    allocator_WalkState_Frag, allocator_WalkState_Frag_ptr, allocator_WalkState_Info_ptr,
    allocator_WalkState_Info_ptr_ptr, allocator_WalkState_Regexp_ptr, allocator_WalkState_Regexp_ptr_ptr,
    allocator_WalkState_bool, allocator_WalkState_bool_ptr, allocator_WalkState_i32, allocator_WalkState_i32_ptr,
    allocator_WasmCodePointer, allocator_WasmCodeRange, allocator_WasmModuleCompiled, allocator_WasmModuleDecoded,
    allocator_WasmModuleInstantiated, allocator_WasmOpcode, allocator_WasmValue, allocator_WithSharedManagedTag,
    allocator_Word32Type, allocator_Word64Type, allocator_WrapperKind, allocator_WriteBarrierKind,
    allocator_XMMRegister, allocator_YoungLimit, allocator___hash_node_NodeType_void_ptr,
    allocator___hash_node_OpIndex_void_ptr, allocator___list_node_CopyableAny_void_ptr,
    allocator___list_node_i32_void_ptr, allocator___list_node_tuple_i8_void_ptr, allocator___list_node_usize_void_ptr,
    allocator___tree_node_Node_ptr_void_ptr, allocator___tree_node_OpIndex_void_ptr,
    allocator___tree_node_RuneRange_void_ptr, allocator___tree_node_Tagged_Smi_void_ptr,
    allocator___tree_node_f32_void_ptr, allocator___tree_node_f64_void_ptr, allocator___tree_node_i16_void_ptr,
    allocator___tree_node_i64_void_ptr, allocator___tree_node_i8_void_ptr, allocator___tree_node_isize_void_ptr,
    allocator___tree_node_u16_void_ptr, allocator___tree_node_u64_void_ptr, allocator___tree_node_u8_void_ptr,
    allocator_a093, allocator_a283, allocator_a290, allocator_a590, allocator_a669, allocator_a6e7, allocator_ac17,
    allocator_aca7, allocator_af17, allocator_af58, allocator_array_Simd128_2, allocator_array_Simd128_3,
    allocator_array_Simd128_4, allocator_array_f32_16, allocator_array_f32_8, allocator_array_f64_8,
    allocator_array_i16_16, allocator_array_i32_4, allocator_array_i8_32, allocator_array_u16_16,
    allocator_array_u8_16, allocator_array_u8_32, allocator_array_usize_12, allocator_array_usize_4,
    allocator_array_usize_8, allocator_b34d, allocator_b431, allocator_b53f, allocator_b59d, allocator_b5bf,
    allocator_b739, allocator_b7cd, allocator_baf7, allocator_be29, allocator_be62, allocator_bedc, allocator_bf54,
    allocator_bf8c, allocator_c0b9, allocator_c204, allocator_c329, allocator_c60f, allocator_c6eb, allocator_c7f2,
    allocator_c820, allocator_c8d9, allocator_c995, allocator_cd9a, allocator_cdb2, allocator_ce71, allocator_cf61,
    allocator_cf8a, allocator_const_HeapGraphEdge_ptr, allocator_const_Operator_ptr, allocator_const_SubType_ptr,
    allocator_const_TestInfo_ptr, allocator_const_string_ptr, allocator_d23a, allocator_d288, allocator_d2f0,
    allocator_d56d, allocator_d5ef, allocator_d625, allocator_d62b, allocator_d7fb, allocator_d865, allocator_d9a9,
    allocator_dc00, allocator_dd0b, allocator_ddbe, allocator_dde4, allocator_ddf8, allocator_df2f, allocator_df65,
    allocator_e21a, allocator_e2ac, allocator_e324, allocator_e56d, allocator_e69c, allocator_e7a9, allocator_e7c9,
    allocator_e963, allocator_eac5, allocator_ed8e, allocator_eeef, allocator_ef4a, allocator_f0f8, allocator_f212,
    allocator_f4dd, allocator_f5e3, allocator_f83b, allocator_f876, allocator_f882, allocator_faa9, allocator_fdb8,
    allocator_i8, allocator_list_CopyableAny, allocator_list_ElementOfImplCorpusType, allocator_list_i32,
    allocator_list_tuple_i8, allocator_list_tuple_string_CopyableAny, allocator_map_i32_i32,
    allocator_map_string_Value, allocator_optional_ASTNode, allocator_optional_i32,
    allocator_pair_HeapObjectHeader_ptr_bool, allocator_pair_const_FastTypeIdType_fn,
    allocator_pair_const_Regexp_ptr_i32, allocator_pair_const_State_ptr_i32,
    allocator_pair_const_UseCounterFeature_i32, allocator_pair_const_i32_i32, allocator_pair_const_i8_ptr_const_i8_ptr,
    allocator_pair_const_string_pair_fn_fn, allocator_pair_const_usize_i32, allocator_pair_f64_usize,
    allocator_pair_fn_const_void_ptr, allocator_pair_string_ByteSize, allocator_pair_string_Regexp_ptr,
    allocator_pair_string_Value, allocator_pair_string_usize, allocator_pair_u32_string, allocator_pair_usize_i32,
    allocator_pair_vector_i32_vector_i32, allocator_set_i32, allocator_tuple_CopyableAny,
    allocator_tuple_CopyableAny_CopyableAny, allocator_tuple_ElementOfImplCorpusType,
    allocator_tuple_ElementOfImplCorpusType_u8, allocator_tuple_ModuleGraphSpec, allocator_tuple_ParameterType_i32,
    allocator_tuple_ValueType_SharedFlag, allocator_tuple_ValueType_bool_SharedFlag,
    allocator_tuple_WasmOpcode_Float32, allocator_tuple_WasmOpcode_Float32_Float32, allocator_tuple_array_i32_4,
    allocator_tuple_bool, allocator_tuple_bool_bool, allocator_tuple_const_i8_ptr_i32, allocator_tuple_f64,
    allocator_tuple_i32, allocator_tuple_i32_TestCaseData, allocator_tuple_i32_i32_tuple_i32,
    allocator_tuple_i32_i32_vector_u8, allocator_tuple_i32_i32_vector_u8_bool, allocator_tuple_i8,
    allocator_tuple_list_CopyableAny, allocator_tuple_list_i32_list_i32, allocator_tuple_set_i32_set_i32,
    allocator_tuple_string, allocator_tuple_string_CopyableAny, allocator_tuple_string_Flags_vector_u16,
    allocator_tuple_string_Flags_vector_u8, allocator_tuple_string_string, allocator_tuple_tuple_CopyableAny,
    allocator_tuple_u32, allocator_tuple_u8_ElementOfImplCorpusType, allocator_tuple_variant_Flag_Flag,
    allocator_tuple_vector_Module, allocator_tuple_vector_i32_i32, allocator_unique_ptr_CachedData,
    allocator_unique_ptr_ConsumeCodeCacheTask, allocator_unique_ptr_DeserializeThread,
    allocator_unique_ptr_InfiniteLooperThread, allocator_unique_ptr_MergeThread, allocator_unique_ptr_MutexTestThread,
    allocator_unique_ptr_i32, allocator_unique_ptr_u32, allocator_unique_ptr_u8_array, allocator_variant_Flag_Flag,
    allocator_variant_GenericKind_u32, allocator_variant_NumType_RefType, allocator_vector_DriverActionSpec,
    allocator_vector_Edge, allocator_vector_EdgeSpec, allocator_vector_FieldType, allocator_vector_FuzzBinopOp,
    allocator_vector_LastEdgeAndCounter, allocator_vector_Module, allocator_vector_RecursionGroup,
    allocator_vector_SourceModuleSpec, allocator_vector_StmtSpec, allocator_vector_SubType,
    allocator_vector_SyntheticModuleKind, allocator_vector_ValType, allocator_vector_Value, allocator_vector_bool,
};
use crate::test_::unittests::copies::lib::__memory::construct_at::{
    __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_1647a,
    __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_baa76,
    __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_8b48c,
    __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_c2df3,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_17822,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_201ad,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_3e758,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_46c18,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_48b81,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_4dbb7,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_7b663,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_8c229,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad1e6,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad254,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c51a9,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c6965,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c81e1,
    __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ef608,
    __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_1f997,
    __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_66b1b,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_00495,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_01a62,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_260a5,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_28481,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_296c7,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_2a00d,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_436e4,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_45f33,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_46d0c,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4a14f,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4e59b,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4f858,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_55b70,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_59c7a,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_5b95b,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_6cc9f,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_77fde,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_7b415,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_84242,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_86d2d,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_8ebe3,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9c111,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9ccf2,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9efa3,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ad9f5,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ae9f0,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_af519,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_bb76c,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c3d2f,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c8259,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_cbc4b,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_f6705,
    __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_fab2b,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_3c3d3,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_9f008,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_b720b,
    __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_ebf23,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_046b4,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_7fd67,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_8a93e,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a21f4,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a49ad,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_abc7a,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_d3c44,
    __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_e9a69, __Cr___destroy_at_TestCase_TestCase_ptr_57_4ef39,
    __Cr___destroy_at_TestCase_TestCase_ptr_57_51725, __Cr___destroy_at_TestCase_TestCase_ptr_57_b3dfc,
    __Cr___destroy_at_TestCase_TestCase_ptr_57_ca66f, __Cr___destroy_at_TestResolver_TestResolver_ptr_57_32757,
    __Cr___destroy_at_TestResolver_TestResolver_ptr_57_938c4, __Cr___destroy_at_TestResolver_TestResolver_ptr_57_c89f9,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_0259e,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_03922,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1a903,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1cec3,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_20f4b,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_243ad,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_24c4d,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_2e893,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3693f,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3e218,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3fd2d,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_412a0,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_49ddd,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4ac0e,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4e740,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_50246,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_6b103,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_7d5cd,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9a9e7,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9fb6d,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_a56cf,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_c885d,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ce472,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d0b09,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d5dae,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_db4f1,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_dfb7c,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e248b,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e8010,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ebddb,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ef75b,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3e92,
    __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3ef7, __construct_at_002a, __construct_at_0223,
    __construct_at_0242, __construct_at_02a7, __construct_at_02ed, __construct_at_03af, __construct_at_03e2,
    __construct_at_03e7, __construct_at_0407, __construct_at_0410, __construct_at_0528, __construct_at_05c4,
    __construct_at_05e4, __construct_at_06c5, __construct_at_0734, __construct_at_0886, __construct_at_08e2,
    __construct_at_094c, __construct_at_096c, __construct_at_0a1a, __construct_at_0a21, __construct_at_0b84,
    __construct_at_0baa, __construct_at_0bf0, __construct_at_0c99, __construct_at_0cee, __construct_at_0d4c,
    __construct_at_0d6e, __construct_at_0f16, __construct_at_100f, __construct_at_1012, __construct_at_104d,
    __construct_at_1191, __construct_at_1192, __construct_at_1196, __construct_at_13cd, __construct_at_14c6,
    __construct_at_14e7, __construct_at_168c, __construct_at_16d5, __construct_at_197a, __construct_at_1a23,
    __construct_at_1b7d, __construct_at_1bc1, __construct_at_1c1a, __construct_at_1c51, __construct_at_1cd6,
    __construct_at_1cd8, __construct_at_1dda, __construct_at_1e5e, __construct_at_1eb9, __construct_at_1ed7,
    __construct_at_1f2c, __construct_at_1fce, __construct_at_20c0, __construct_at_20e3, __construct_at_21a6,
    __construct_at_21bf, __construct_at_2294, __construct_at_22b6, __construct_at_23af, __construct_at_2420,
    __construct_at_2486, __construct_at_24e2, __construct_at_24e7, __construct_at_2592, __construct_at_25ba,
    __construct_at_25eb, __construct_at_25ed, __construct_at_2638, __construct_at_2670, __construct_at_268d,
    __construct_at_2695, __construct_at_27ba, __construct_at_27f4, __construct_at_28bc, __construct_at_28c4,
    __construct_at_2943, __construct_at_2aa4, __construct_at_2ad4, __construct_at_2b9a, __construct_at_2ba9,
    __construct_at_2c04, __construct_at_2d12, __construct_at_2d78, __construct_at_2f12, __construct_at_30a1,
    __construct_at_30dc, __construct_at_30f4, __construct_at_3104, __construct_at_317a, __construct_at_319a,
    __construct_at_323d, __construct_at_33e3, __construct_at_3476, __construct_at_3482, __construct_at_34af,
    __construct_at_34e0, __construct_at_354d, __construct_at_367b, __construct_at_3684, __construct_at_36a7,
    __construct_at_36e8, __construct_at_37a7, __construct_at_38c8, __construct_at_3918, __construct_at_3955,
    __construct_at_397b, __construct_at_3a94, __construct_at_3aa0, __construct_at_3b19, __construct_at_3b9e,
    __construct_at_3bbd, __construct_at_3c64, __construct_at_3cc1, __construct_at_3d4b, __construct_at_3db4,
    __construct_at_3e2d, __construct_at_3e42, __construct_at_3ecc, __construct_at_3fbc, __construct_at_3fce,
    __construct_at_4144, __construct_at_418a, __construct_at_41a3, __construct_at_42b0, __construct_at_433f,
    __construct_at_4382, __construct_at_4397, __construct_at_43e2, __construct_at_4427, __construct_at_4499,
    __construct_at_44b6, __construct_at_44ce, __construct_at_44f3, __construct_at_45bf, __construct_at_463d,
    __construct_at_4641, __construct_at_464e, __construct_at_4683, __construct_at_468a, __construct_at_46de,
    __construct_at_4711, __construct_at_4734, __construct_at_4773, __construct_at_496e, __construct_at_4a07,
    __construct_at_4ba2, __construct_at_4c03, __construct_at_4c10, __construct_at_4c5e, __construct_at_4dbf,
    __construct_at_4e06, __construct_at_4e5d, __construct_at_4f46, __construct_at_5053, __construct_at_5072,
    __construct_at_507a, __construct_at_5248, __construct_at_52ee, __construct_at_531e, __construct_at_5383,
    __construct_at_53cb, __construct_at_53f4, __construct_at_5638, __construct_at_5696, __construct_at_575e,
    __construct_at_581c, __construct_at_5848, __construct_at_58d5, __construct_at_58d6, __construct_at_5b0f,
    __construct_at_5b1c, __construct_at_5bbc, __construct_at_5bca, __construct_at_5e52, __construct_at_5e78,
    __construct_at_5f4e, __construct_at_5f8e, __construct_at_5fd2, __construct_at_5ffd, __construct_at_60b4,
    __construct_at_60fc, __construct_at_6195, __construct_at_627e, __construct_at_6284, __construct_at_6290,
    __construct_at_62e2, __construct_at_62f5, __construct_at_63bb, __construct_at_642a, __construct_at_6486,
    __construct_at_64e1, __construct_at_6535, __construct_at_6583, __construct_at_6590,
    __construct_at_6590_pair_362a_ptr, __construct_at_663c, __construct_at_66a4, __construct_at_66d8,
    __construct_at_671a, __construct_at_67cc, __construct_at_67cf, __construct_at_696a, __construct_at_6982,
    __construct_at_6b56, __construct_at_6bbd, __construct_at_6bcc, __construct_at_6c8e, __construct_at_6d0f,
    __construct_at_6d46, __construct_at_6d58, __construct_at_6d8f, __construct_at_6e50, __construct_at_6e8d,
    __construct_at_7031, __construct_at_7078, __construct_at_7099, __construct_at_70e9, __construct_at_71a5,
    __construct_at_71d6, __construct_at_72bf, __construct_at_7322, __construct_at_73d2, __construct_at_7413,
    __construct_at_7457, __construct_at_74eb, __construct_at_74f0, __construct_at_75e7, __construct_at_75fe,
    __construct_at_7827, __construct_at_7898, __construct_at_789d, __construct_at_7931, __construct_at_7937,
    __construct_at_79e9, __construct_at_7bf8, __construct_at_7c5d, __construct_at_7d7a, __construct_at_7f37,
    __construct_at_81c9, __construct_at_827e, __construct_at_8303, __construct_at_8316, __construct_at_831d,
    __construct_at_8382, __construct_at_83f2, __construct_at_8414, __construct_at_841f, __construct_at_842b,
    __construct_at_8460, __construct_at_84b1, __construct_at_84e0, __construct_at_8577, __construct_at_8744,
    __construct_at_8846, __construct_at_8866, __construct_at_886e, __construct_at_88aa, __construct_at_897c,
    __construct_at_89d9, __construct_at_8a59, __construct_at_8b70, __construct_at_8ba8, __construct_at_8c58,
    __construct_at_8ca2, __construct_at_8cb8, __construct_at_8cdc, __construct_at_8d1e, __construct_at_8e0e,
    __construct_at_8e46, __construct_at_909f, __construct_at_90eb, __construct_at_9150, __construct_at_91ee,
    __construct_at_936e, __construct_at_9476, __construct_at_95ed, __construct_at_97e4, __construct_at_985a,
    __construct_at_98df, __construct_at_9a04, __construct_at_9ab7, __construct_at_9dde, __construct_at_9dea,
    __construct_at_9dfa, __construct_at_9e79, __construct_at_9f1f, __construct_at_9f43,
    __construct_at_ASTNode_ASTNode_ASTNode_ptr, __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr,
    __construct_at_ASTNode_ptr_b4dd, __construct_at_AllocatedOperand_938b, __construct_at_Allocation_7a06,
    __construct_at_AnyInvocable_fn_d2d6, __construct_at_BlockCompletion_3f92, __construct_at_Block_Block_Block_ptr,
    __construct_at_Block_ptr_3fff, __construct_at_Block_usize_Block_ptr, __construct_at_BreakPoint_5e73,
    __construct_at_BreakpointValues_1a2a, __construct_at_CompileResolver_9b74, __construct_at_ConstantOperand_a382,
    __construct_at_CopyableAny_5543, __construct_at_CopyableAny_714f, __construct_at_DefaultJobState_1615,
    __construct_at_DefaultJobState_3764, __construct_at_DefaultJobState_47cb, __construct_at_DefaultJobState_5a13,
    __construct_at_DefaultJobState_76bd, __construct_at_DefaultJobState_e165, __construct_at_DefaultJobState_e7e6,
    __construct_at_DeleteCounter_9824, __construct_at_DeleteNative_DeleteNative_ptr,
    __construct_at_DriverActionSpec_7a9b, __construct_at_EdgeSpec_EdgeSpec_EdgeSpec_ptr,
    __construct_at_Edge_Edge_Edge_ptr, __construct_at_EmptyResolver_EmptyResolver_ptr,
    __construct_at_Entry_Entry_Entry_ptr, __construct_at_Entry_Entry_ptr, __construct_at_FeedbackSlot_01ca,
    __construct_at_FeedbackSource_1c74, __construct_at_FieldType_28d5, __construct_at_FieldType_34cd,
    __construct_at_FilePathAndData_6868, __construct_at_Flag_Flag_Flag_ptr, __construct_at_Frame_Frame_Frame_ptr,
    __construct_at_Frame_a8d9, __construct_at_FuzzBinopOp_6013, __construct_at_FuzzTest_48ef,
    __construct_at_FuzzTest_ptr_5ac3, __construct_at_FuzzTest_ptr_8915, __construct_at_Global_Function_d6ba,
    __construct_at_Global_Module_a2cf, __construct_at_Global_Module_b27f, __construct_at_GoldenCase_473d,
    __construct_at_GoldenCase_9923, __construct_at_Handle_JSArray_2199, __construct_at_Handle_JSArray_8944,
    __construct_at_Handle_Map_25cd, __construct_at_Handle_Name_e42d, __construct_at_Handle_Script_1aad,
    __construct_at_Handle_String__3c13, __construct_at_IRObject_3719, __construct_at_IRObject_IRObject_IRObject_ptr,
    __construct_at_IRObject_IRObject_ptr, __construct_at_IRObject_cad2, __construct_at_InlineCacheState_5b61,
    __construct_at_Input_Input_Input_ptr, __construct_at_Input_ptr_7ed6, __construct_at_Input_ptr_eee6,
    __construct_at_InstCond_InstCond_ptr, __construct_at_Inst_Inst_ptr, __construct_at_Instruction_ptr_edb9,
    __construct_at_Isolate_ptr_a2b7, __construct_at_JumpTablePatcher_61f6, __construct_at_JumpTableRunner_38a2,
    __construct_at_Local_String__49f0, __construct_at_Location_Location_Location_ptr, __construct_at_LoopData_efd0,
    __construct_at_Matcher_Node_ptr_3d90, __construct_at_Matcher_Node_ptr_94a8, __construct_at_Matcher_i32_ref_3620,
    __construct_at_Matcher_u16_ref_a8f5, __construct_at_Matcher_u32_ref_9553, __construct_at_Matcher_u8_ref_3995,
    __construct_at_MetricsRecorder_129b, __construct_at_MockTaskRunner_134a, __construct_at_MockTaskRunner_6b5d,
    __construct_at_MockTaskRunner_aabd, __construct_at_MockTaskRunner_ade5, __construct_at_Module_Module_Module_ptr,
    __construct_at_NodeType_0905, __construct_at_Node_ptr_8fbc, __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr,
    __construct_at_ObjectRequest_320f, __construct_at_OnceAction_fn_0b9f, __construct_at_OnceAction_fn_2554,
    __construct_at_OnceAction_fn_5f6d, __construct_at_OnceAction_fn_9110, __construct_at_OnceAction_fn_bdac,
    __construct_at_OnceAction_fn_cc48, __construct_at_OnceAction_fn_dd4f, __construct_at_OnceAction_fn_efe6,
    __construct_at_OnceImpl_usize_a179, __construct_at_ParkedThread_ptr_dbd8, __construct_at_Prefilter_ptr_2286,
    __construct_at_Prefilter_ptr_986b, __construct_at_Prefilter_ptr_Prefilter_ptr_ptr,
    __construct_at_PropertyDetails_5f97, __construct_at_RE2_ptr_RE2_ptr_ref_RE2_ptr_ptr,
    __construct_at_RecursionGroup_067b, __construct_at_RecursionGroup_991e, __construct_at_RefTypeKind_d453,
    __construct_at_Regexp_ptr_Regexp_ptr_ptr, __construct_at_Regexp_ptr_c291, __construct_at_RegisterTransfer_f7fa,
    __construct_at_Register_Register_Register_ptr, __construct_at_RuneRange_03a4, __construct_at_RuneRange_3159,
    __construct_at_ScopeType_887a, __construct_at_SegmentBase_4d5d, __construct_at_Segment_ptr_5e16,
    __construct_at_SnapshotData_0c39, __construct_at_SnapshotData_aa49, __construct_at_SnapshotData_ac17,
    __construct_at_SnapshotData_ptr_30ca, __construct_at_SnapshotData_ptr_860e, __construct_at_SnapshotData_ptr_8d35,
    __construct_at_SnapshotData_ptr_ae00, __construct_at_SnapshotData_ptr_cce8, __construct_at_SnapshotData_ptr_d84b,
    __construct_at_SnapshotScopeId_d61d, __construct_at_SourceModuleSpec_954c, __construct_at_Splice_d7b1,
    __construct_at_StackEntry_a912, __construct_at_StateTransition_610e, __construct_at_StateTransition_b91a,
    __construct_at_State_State_State_ptr, __construct_at_State_State_ptr, __construct_at_State_State_ref_State_ptr,
    __construct_at_State_ptr_2f68, __construct_at_State_ptr_fe8a, __construct_at_State_ptr_ptr_da43,
    __construct_at_State_ptr_ptr_e584, __construct_at_StmtSpec_StmtSpec_StmtSpec_ptr,
    __construct_at_SubType_SubType_SubType_ptr, __construct_at_SubType_SubType_ref_SubType_ptr,
    __construct_at_Tagged_Smi_435a, __construct_at_TestCaseData_adfb, __construct_at_TestCase_87c3,
    __construct_at_TestCase_96ad, __construct_at_TestCase_b07d, __construct_at_TestCase_caad,
    __construct_at_TestClass1_TestClass1_ptr, __construct_at_TestPlatform_3ba7, __construct_at_TestResolver_8c6c,
    __construct_at_TestResolver_TestResolver_ptr, __construct_at_TestResolver_e700, __construct_at_ThreadId_a079,
    __construct_at_Thread_Thread_ptr, __construct_at_Thread_ptr_6df7, __construct_at_Thread_ptr_a19b,
    __construct_at_Type_Type_Type_ptr, __construct_at_ValType_ValType_ValType_ptr,
    __construct_at_ValType_ValType_ref_ValType_ptr, __construct_at_Value_Value_ref_Value_ptr,
    __construct_at_WalkState_Frag_c849, __construct_at_WalkState_bool_494b, __construct_at_WalkState_i32_b48c,
    __construct_at_WasmCodePointer_8b05, __construct_at_WasmElemSegment_4d19, __construct_at_WasmElemSegment_5193,
    __construct_at_WasmMemory_f6fb, __construct_at_WasmTable_1b75, __construct_at_WasmTag_8de6,
    __construct_at_Wrapped_Wrapped_ptr, __construct_at_XMMRegister_9a33, __construct_at_a135, __construct_at_a154,
    __construct_at_a176, __construct_at_a222, __construct_at_a235, __construct_at_a298, __construct_at_a3d2,
    __construct_at_a4a2, __construct_at_a625, __construct_at_a6af, __construct_at_a708, __construct_at_a853,
    __construct_at_a897, __construct_at_aa3b, __construct_at_aa95, __construct_at_ab8a, __construct_at_abef,
    __construct_at_ace6, __construct_at_ae30, __construct_at_ae3b, __construct_at_array_i32_4_aa3c,
    __construct_at_array_u8_16_3114, __construct_at_b03a, __construct_at_b07e, __construct_at_b0d0,
    __construct_at_b0ed, __construct_at_b108, __construct_at_b139, __construct_at_b1fe, __construct_at_b245,
    __construct_at_b333, __construct_at_b368, __construct_at_b441, __construct_at_b5bd, __construct_at_b673,
    __construct_at_b67a, __construct_at_b69e, __construct_at_b6ed, __construct_at_b755, __construct_at_b799,
    __construct_at_b886, __construct_at_b939, __construct_at_b9c3, __construct_at_ba1e, __construct_at_ba81,
    __construct_at_ba88, __construct_at_bb40, __construct_at_bb80, __construct_at_bbc0, __construct_at_bcb0,
    __construct_at_bd12, __construct_at_bd70, __construct_at_bdfe, __construct_at_be10, __construct_at_be26,
    __construct_at_be2d, __construct_at_be2e, __construct_at_be91, __construct_at_bee4, __construct_at_bf46,
    __construct_at_bf56, __construct_at_bfdc, __construct_at_c02f, __construct_at_c03a, __construct_at_c03d,
    __construct_at_c073, __construct_at_c0ad, __construct_at_c0e5, __construct_at_c144, __construct_at_c24c,
    __construct_at_c256, __construct_at_c313, __construct_at_c34a, __construct_at_c36b, __construct_at_c3ac,
    __construct_at_c406, __construct_at_c5ab, __construct_at_c66d, __construct_at_c6d5, __construct_at_c6d6,
    __construct_at_c735, __construct_at_c745, __construct_at_c756, __construct_at_c7a7, __construct_at_c7ad,
    __construct_at_c7e3, __construct_at_c8f6, __construct_at_cad0, __construct_at_cae4, __construct_at_cb9d,
    __construct_at_cbb9, __construct_at_ccae, __construct_at_ccaf, __construct_at_cdbf, __construct_at_cdd9,
    __construct_at_ce0a, __construct_at_cef6, __construct_at_cf38, __construct_at_cffc,
    __construct_at_const_string_ptr_fec5, __construct_at_const_void_ptr_4902, __construct_at_d045, __construct_at_d11b,
    __construct_at_d16b, __construct_at_d17f, __construct_at_d216, __construct_at_d29e, __construct_at_d342,
    __construct_at_d3b8, __construct_at_d43f, __construct_at_d4e4, __construct_at_d59a, __construct_at_d686,
    __construct_at_d6fa, __construct_at_d772, __construct_at_d773, __construct_at_d948, __construct_at_d9b1,
    __construct_at_d9e2, __construct_at_d9fd, __construct_at_da99, __construct_at_dac3, __construct_at_db42,
    __construct_at_dc28, __construct_at_dcd9, __construct_at_dced, __construct_at_dd64, __construct_at_dd81,
    __construct_at_de13, __construct_at_de57, __construct_at_dede, __construct_at_df13, __construct_at_df5f,
    __construct_at_dfa6, __construct_at_dff1, __construct_at_e02a, __construct_at_e1a6, __construct_at_e1bf,
    __construct_at_e1f4, __construct_at_e296, __construct_at_e29f, __construct_at_e32f, __construct_at_e330,
    __construct_at_e37b, __construct_at_e3b4, __construct_at_e43f, __construct_at_e4d1, __construct_at_e4e9,
    __construct_at_e5d5, __construct_at_e66e, __construct_at_e6a7, __construct_at_e705, __construct_at_e73a,
    __construct_at_e93a, __construct_at_e99f, __construct_at_ea4b, __construct_at_ec01, __construct_at_ec3d,
    __construct_at_ec54, __construct_at_ec59, __construct_at_ecc8, __construct_at_ecf7, __construct_at_ed96,
    __construct_at_eda1, __construct_at_edcb, __construct_at_ee11, __construct_at_ee47, __construct_at_eee7,
    __construct_at_ef9a, __construct_at_f02c, __construct_at_f055, __construct_at_f088, __construct_at_f0a4,
    __construct_at_f149, __construct_at_f216, __construct_at_f363, __construct_at_f3c2, __construct_at_f4e0,
    __construct_at_f5a0, __construct_at_f62c, __construct_at_f6e6, __construct_at_f701, __construct_at_f773,
    __construct_at_f776, __construct_at_f7cb, __construct_at_f864, __construct_at_f8f2, __construct_at_faa8,
    __construct_at_fb07, __construct_at_fb67, __construct_at_fb7b, __construct_at_fbee, __construct_at_fc5e,
    __construct_at_fd3f, __construct_at_fe13, __construct_at_fe76, __construct_at_febd, __construct_at_ff3c,
    __construct_at_ff57, __construct_at_i16_i16_i16_ptr, __construct_at_i32_u32_ref_i32_ptr,
    __construct_at_i64_i64_ref_i64_ptr, __construct_at_i8_i8_ref_i8_ptr, __construct_at_i8_ptr_i8_ptr_ptr,
    __construct_at_i8_u8_ref_i8_ptr, __construct_at_list_CopyableAny_d636, __construct_at_list_CopyableAny_d657,
    __construct_at_list_i32_c99a, __construct_at_list_i32_list_i32_list_i32_ptr, __construct_at_list_tuple_i8_3136,
    __construct_at_list_tuple_i8_5756, __construct_at_map_i32_i32_1b3f, __construct_at_map_i32_i32_map_i32_i32_ptr,
    __construct_at_optional_ASTNode_dcd5, __construct_at_optional_i32_optional_i32_ptr,
    __construct_at_pair_f64_usize_2736, __construct_at_pair_f64_usize_8380, __construct_at_pair_i32_i32_f153,
    __construct_at_pair_u32_string_7e62, __construct_at_pair_usize_i32_8518, __construct_at_pair_usize_i32_873c,
    __construct_at_pair_usize_i32_8cf1, __construct_at_string_i8_ptr_ref_string_ptr, __construct_at_string_view_3334,
    __construct_at_string_view_string_view_ptr, __construct_at_tuple_bool_bool_e22f, __construct_at_tuple_bool_eada,
    __construct_at_tuple_bool_f9d7, __construct_at_tuple_f64_b5b5, __construct_at_tuple_f64_da15,
    __construct_at_tuple_i32_2d22, __construct_at_tuple_i32_f242, __construct_at_tuple_i8_df9b,
    __construct_at_tuple_i8_tuple_i8_tuple_i8_ptr, __construct_at_tuple_string_4be1, __construct_at_tuple_string_5ab0,
    __construct_at_tuple_string_8358, __construct_at_tuple_u32_a918, __construct_at_tuple_u32_b9c8,
    __construct_at_u32_i32_ref_u32_ptr, __construct_at_u64_u64_ref_u64_ptr, __construct_at_unique_ptr_u32_c425,
    __construct_at_vector_Edge_7b2c, __construct_at_vector_Edge_bde4, __construct_at_vector_bool_e42c,
    __construct_at_vector_i32_1986, __construct_at_vector_i32_be61, __construct_at_vector_i32_vector_i32_ptr,
    __construct_at_vector_string_1d82, __construct_at_vector_u16_6391, __destroy_at_012c, __destroy_at_0690,
    __destroy_at_0c31, __destroy_at_0e2d, __destroy_at_1ab3, __destroy_at_1b4f, __destroy_at_1d73, __destroy_at_21a5,
    __destroy_at_230f, __destroy_at_2386, __destroy_at_2687, __destroy_at_2e85, __destroy_at_2ffe, __destroy_at_3026,
    __destroy_at_34ba, __destroy_at_370e, __destroy_at_3ad6, __destroy_at_3f29, __destroy_at_42fc, __destroy_at_48e5,
    __destroy_at_4a10, __destroy_at_4c7b, __destroy_at_4e15, __destroy_at_4e28, __destroy_at_5442, __destroy_at_60bb,
    __destroy_at_62c3, __destroy_at_6a78, __destroy_at_6b47, __destroy_at_6dbe, __destroy_at_7dcd, __destroy_at_81d5,
    __destroy_at_8557, __destroy_at_8a86, __destroy_at_8ac7, __destroy_at_8db9, __destroy_at_911c, __destroy_at_91d1,
    __destroy_at_947c, __destroy_at_94a2, __destroy_at_94c0, __destroy_at_ASTNode, __destroy_at_AnyInvocable_fn,
    __destroy_at_Block, __destroy_at_BreakPoint, __destroy_at_BreakpointValues, __destroy_at_Chunk,
    __destroy_at_CompileResolver, __destroy_at_CopyableAny, __destroy_at_DebugSideTableEntry,
    __destroy_at_DeleteCounter, __destroy_at_DictionaryEntry_string, __destroy_at_DictionaryEntry_vector_i32,
    __destroy_at_DictionaryEntry_vector_u16, __destroy_at_DictionaryEntry_vector_u8, __destroy_at_EmptyResolver,
    __destroy_at_Entry, __destroy_at_FilePathAndData, __destroy_at_Frame, __destroy_at_FunctionType,
    __destroy_at_Global_Function, __destroy_at_Global_Module, __destroy_at_GoldenCase, __destroy_at_IRObject,
    __destroy_at_Input, __destroy_at_JumpTablePatcher, __destroy_at_JumpTableRunner,
    __destroy_at_Matcher_BasicBlock_ptr_ref, __destroy_at_Matcher_Node_ptr, __destroy_at_Matcher_Node_ptr_ref,
    __destroy_at_Matcher_TryAbortResult_ref, __destroy_at_Matcher_i32_ref, __destroy_at_Matcher_string_ref,
    __destroy_at_Matcher_u16_ref, __destroy_at_Matcher_u32_ref, __destroy_at_Matcher_u8_ref,
    __destroy_at_MetricsRecorder, __destroy_at_Module, __destroy_at_ModuleGraphSpec, __destroy_at_OnceImpl_usize,
    __destroy_at_RecursionGroup, __destroy_at_SnapshotSourceScopeData, __destroy_at_SourceModuleSpec,
    __destroy_at_State, __destroy_at_StateTransition, __destroy_at_StructType, __destroy_at_SubType,
    __destroy_at_ThreadWithNewIsolate, __destroy_at_TorqueMessage, __destroy_at_UnrecognizedFlag, __destroy_at_Value,
    __destroy_at_VariableDefinition, __destroy_at_a1ab, __destroy_at_a2bd, __destroy_at_a363, __destroy_at_a45d,
    __destroy_at_a8e2, __destroy_at_ab42, __destroy_at_afc9, __destroy_at_b38c, __destroy_at_b521, __destroy_at_b893,
    __destroy_at_b925, __destroy_at_c274, __destroy_at_c3d3, __destroy_at_c5bd, __destroy_at_c93c, __destroy_at_cf42,
    __destroy_at_d043, __destroy_at_d078, __destroy_at_d7b7, __destroy_at_db2b, __destroy_at_e333, __destroy_at_e3c5,
    __destroy_at_e4f0, __destroy_at_e747, __destroy_at_ef49, __destroy_at_efb4, __destroy_at_f36d, __destroy_at_f540,
    __destroy_at_fa1b, __destroy_at_fff4, __destroy_at_list_CopyableAny, __destroy_at_list_ElementOfImplCorpusType,
    __destroy_at_list_i32, __destroy_at_list_tuple_i8, __destroy_at_list_tuple_string_CopyableAny,
    __destroy_at_map_i32_i32, __destroy_at_map_string_Value, __destroy_at_optional_ASTNode,
    __destroy_at_pair_const_CrashKeyId_string, __destroy_at_pair_const_i32_string,
    __destroy_at_pair_const_string_CachedKey, __destroy_at_pair_const_string_ExportSnapshot,
    __destroy_at_pair_const_string_Global_Module, __destroy_at_pair_const_string_Value,
    __destroy_at_pair_const_string_pair_fn_fn, __destroy_at_pair_const_usize_string,
    __destroy_at_pair_i32_vector_ASTNode_ptr, __destroy_at_pair_string_ByteSize, __destroy_at_pair_string_Regexp_ptr,
    __destroy_at_pair_string_Value, __destroy_at_pair_string_pair_fn_fn, __destroy_at_pair_string_usize,
    __destroy_at_pair_u32_string, __destroy_at_pair_unique_ptr_Task_TimeTicks, __destroy_at_pair_vector_i32_vector_i32,
    __destroy_at_set_i32, __destroy_at_tuple_CopyableAny, __destroy_at_tuple_CopyableAny_CopyableAny,
    __destroy_at_tuple_ModuleGraphSpec, __destroy_at_tuple_i32_i32_vector_u8,
    __destroy_at_tuple_i32_i32_vector_u8_bool, __destroy_at_tuple_list_CopyableAny,
    __destroy_at_tuple_list_i32_list_i32, __destroy_at_tuple_set_i32_set_i32, __destroy_at_tuple_string,
    __destroy_at_tuple_string_CopyableAny, __destroy_at_tuple_string_Flags_vector_u16,
    __destroy_at_tuple_string_Flags_vector_u8, __destroy_at_tuple_string_string, __destroy_at_tuple_tuple_CopyableAny,
    __destroy_at_tuple_vector_Module, __destroy_at_tuple_vector_i32_i32, __destroy_at_unique_ptr_CachedData,
    __destroy_at_unique_ptr_ConsumeCodeCacheTask, __destroy_at_unique_ptr_DeserializeThread,
    __destroy_at_unique_ptr_InfiniteLooperThread, __destroy_at_unique_ptr_MergeThread,
    __destroy_at_unique_ptr_MutexTestThread, __destroy_at_unique_ptr_u32, __destroy_at_unique_ptr_u8_array,
    __destroy_at_vector_DriverActionSpec, __destroy_at_vector_Edge, __destroy_at_vector_EdgeSpec,
    __destroy_at_vector_FieldType, __destroy_at_vector_FuzzBinopOp, __destroy_at_vector_LastEdgeAndCounter,
    __destroy_at_vector_Module, __destroy_at_vector_RecursionGroup, __destroy_at_vector_SourceModuleSpec,
    __destroy_at_vector_StmtSpec, __destroy_at_vector_SubType, __destroy_at_vector_SyntheticModuleKind,
    __destroy_at_vector_ValType, __destroy_at_vector_Value, __destroy_at_vector_bool,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
    __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715, __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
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
    __shared_ptr_emplace_1b76, __shared_ptr_emplace_2e6a, __shared_ptr_emplace_33cf, __shared_ptr_emplace_4d27,
    __shared_ptr_emplace_5a6a, __shared_ptr_emplace_88de, __shared_ptr_emplace_8bbb, __shared_ptr_emplace_9193,
    __shared_ptr_emplace_CompileResolver_b6fb, __shared_ptr_emplace_DeleteCounter_22f4,
    __shared_ptr_emplace_DeleteNative_c9db, __shared_ptr_emplace_EmptyResolver_1b3a,
    __shared_ptr_emplace_MetricsRecorder_be78, __shared_ptr_emplace_MockTaskRunner_605d,
    __shared_ptr_emplace_MockTaskRunner_68a3, __shared_ptr_emplace_MockTaskRunner_a44e,
    __shared_ptr_emplace_MockTaskRunner_f6a6, __shared_ptr_emplace_OnceAction_fn_1cdc,
    __shared_ptr_emplace_OnceAction_fn_1e17, __shared_ptr_emplace_OnceAction_fn_3e31,
    __shared_ptr_emplace_OnceAction_fn_61c0, __shared_ptr_emplace_OnceAction_fn_6654,
    __shared_ptr_emplace_OnceAction_fn_c866, __shared_ptr_emplace_OnceAction_fn_d780,
    __shared_ptr_emplace_OnceAction_fn_e0c9, __shared_ptr_emplace_OnceImpl_usize_97bf,
    __shared_ptr_emplace_TestResolver_8383, __shared_ptr_emplace_TestResolver_86cc,
    __shared_ptr_emplace_TestResolver_e693, __shared_ptr_emplace_b5db, __shared_ptr_emplace_e102,
    __shared_ptr_emplace_f34a, __shared_ptr_emplace_tuple_bool_bool_299d,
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
    __tree_node_977d, __tree_node_BasePage_ptr_void_ptr, __tree_node_Node_ptr_void_ptr,
    __tree_node_NormalPage_ptr_void_ptr, __tree_node_PositionTableEntry_void_ptr, __tree_node_RuneRange_void_ptr,
    __tree_node_Tagged_Smi_void_ptr, __tree_node___value_type_Key_Key_void_ptr,
    __tree_node___value_type_i32_string_void_ptr, __tree_node___value_type_usize_bool_void_ptr, __tree_node_b088,
    __tree_node_caf4, __tree_node_ce73, __tree_node_const_NotAssignable_ptr_void_ptr, __tree_node_d46e,
    __tree_node_dc66, __tree_node_e372, __tree_node_e37d, __tree_node_f32_void_ptr, __tree_node_f348,
    __tree_node_f64_void_ptr, __tree_node_fee5, __tree_node_i16_void_ptr, __tree_node_i64_void_ptr,
    __tree_node_i8_void_ptr, __tree_node_isize_void_ptr, __tree_node_u16_void_ptr, __tree_node_u64_void_ptr,
    __tree_node_u8_void_ptr,
};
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
    __Cr_vector_Value_e452e, vector_AllocatedOperand, vector_ConstantOperand, vector_DriverActionSpec, vector_Edge,
    vector_EdgeSpec, vector_FieldType, vector_FuzzBinopOp, vector_LastEdgeAndCounter, vector_Module,
    vector_RecursionGroup, vector_SourceModuleSpec, vector_StmtSpec, vector_SubType, vector_SyntheticModuleKind,
    vector_ValType,
};
use crate::test_::unittests::copies::lib::array::{
    array_Simd128_2, array_Simd128_3, array_Simd128_4, array_f32_16, array_f32_8, array_f64_8, array_i16_16,
    array_i8_32, array_u16_16, array_usize_12, array_usize_8,
};
use crate::test_::unittests::copies::lib::list::{
    __list_node_261e, __list_node_3656, __list_node_3af6, __list_node_4eab, __list_node_6b16, __list_node_6e62,
    __list_node_CopyableAny_void_ptr, __list_node_ElementOfImplCorpusType_void_ptr,
    __list_node_JumpTablePatcher_void_ptr, __list_node_JumpTableRunner_void_ptr,
    __list_node_ThreadWithNewIsolate_void_ptr, __list_node_a585, __list_node_ba5d, __list_node_cdb3, __list_node_df83,
    __list_node_ff9f, __list_node_i32_void_ptr, __list_node_tuple_i8_void_ptr, __list_node_usize_void_ptr, list_24c3,
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::test_::unittests::copies::lib::map::map_string_Value;
use crate::test_::unittests::copies::lib::tuple::{
    tuple_016c, tuple_07ea, tuple_1705, tuple_225c, tuple_292b, tuple_44cc, tuple_4b37, tuple_59c5, tuple_59d1,
    tuple_5abf, tuple_5bd2, tuple_7018, tuple_7caf, tuple_8356, tuple_8365, tuple_8723,
    tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny, tuple_CopyableAny_7dda, tuple_CopyableAny_CopyableAny,
    tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType, tuple_ElementOfImplCorpusType_u8, tuple_Key_ref,
    tuple_MachineRepresentation_ref, tuple_ModuleGraphSpec, tuple_ParameterType_i32, tuple_ShuffleKey_ref,
    tuple_Type_ref, tuple_UseCounterFeature_ref, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag,
    tuple_WasmOpcode_25df, tuple_WasmOpcode_7741, tuple_WasmOpcode_913c, tuple_WasmOpcode_Float32,
    tuple_WasmOpcode_Float32_Float32, tuple_WasmOpcode_ca5a, tuple_a178, tuple_array_Simd128_4_a123, tuple_array_i32_4,
    tuple_b38f, tuple_bool_bool, tuple_c20e, tuple_ce01, tuple_cefd, tuple_const_i8_ptr_i32, tuple_d5eb, tuple_d73d,
    tuple_e895, tuple_f64, tuple_f893, tuple_fff1, tuple_fn_ref_fn_ref, tuple_i32_TestCaseData,
    tuple_i32_i32_tuple_i32, tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_i8, tuple_list_CopyableAny,
    tuple_list_i32_list_i32, tuple_list_tuple_string_CopyableAny, tuple_set_i32_set_i32, tuple_string,
    tuple_string_CopyableAny, tuple_string_Flags_vector_u16, tuple_string_Flags_vector_u8, tuple_string_string,
    tuple_tuple_CopyableAny, tuple_tuple_ElementOfImplCorpusType, tuple_u8_ElementOfImplCorpusType,
    tuple_variant_Flag_Flag, tuple_vector_Module, tuple_vector_i32_i32,
};
use crate::test_::unittests::copies::lib::variant::{
    variant_00fe, variant_09ab, variant_1f78, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_Flag_Flag,
    variant_FunctionType_a37b, variant_GenericKind_u32, variant_NumType_RefType, variant_d3fa, variant_e1d0,
    variant_ede0, variant_i8_ElementOfImplCorpusType,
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
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData, RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
    RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr, RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
    RecyclingZoneAllocator___list_node_i32_void_ptr, RecyclingZoneAllocator___tree_node_i32_void_ptr,
    RecyclingZoneAllocator_d769, RecyclingZoneAllocator_ef76, ZoneAllocator_5bdf,
    ZoneAllocator___list_node_i32_void_ptr, internal_RecyclingZoneAllocator_SnapshotData_afc60,
    internal_RecyclingZoneAllocator_SnapshotData_c3ea9, internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d, internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
    internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
};
use crate::test_::unittests::copies::test_::common::collector::Collector_i32_Chunk;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    AlignedType_1, AlignedType_2,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_BasicBlock_ptr_ref, Matcher_Node_ptr, Matcher_Node_ptr_ref, Matcher_TryAbortResult_ref, Matcher_f37d,
    Matcher_i32_ref, Matcher_u16_ref, Matcher_u32_ref, Matcher_u8_ref,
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
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::heap_unittest::{
    DeleteNative, HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
    HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
    Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
};
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::memory_measurement_unittest::MockTaskRunner;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::heap::strong_root_allocator_unittest::{
    StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped,
    StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
};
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
use crate::test_::unittests::wasm::compilation_cache_unittest::TestResolver;
use crate::test_::unittests::wasm::jump_table_assembler_unittest::{JumpTablePatcher, JumpTableRunner};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::simd_cross_compiler_determinism_fuzztest::{FuzzBinopOp, FuzzExtMulPairwiseTree};
use crate::test_::unittests::wasm::streaming_compilation_unittest::{
    CompilationState, MockPlatform_MockJobHandle, MockPlatform_MockTaskRunner,
};
use crate::test_::unittests::wasm::streaming_decoder_unittest::EmptyResolver;
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{
    ArrayType, FieldType, FunctionType, Module, NumType, RecursionGroup, RefType, StructType, SubType, ValType,
};
use crate::test_::unittests::wasm::wasm_breakpoints_unittest::{
    BreakHandler_BreakPoint, CollectValuesBreakHandler_BreakpointValues,
};
use crate::test_::unittests::wasm::wasm_compile_module::WasmCompileHelper_TestResolver;
use crate::test_::unittests::wasm::wasm_metrics_unittest::{CompilationStatus, CompileResolver, MetricsRecorder};
use crate::test_::unittests::wasm::wasm_shared_engine_unittest::{
    ThreadWithNewIsolate, WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
};
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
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
    MatcherDescriberInterface, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::inspector_protocol::crdtp::cbor_test::{
    EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
};
use crate::third_party::re2::src::re2::bitstate::Job;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::{NFA_AddState, NFA_Thread};
use crate::third_party::re2::src::re2::onepass::InstCond;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::Prefilter;
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};
use crate::third_party::re2::src::re2::walker::{
    WalkState_Frag, WalkState_Info_ptr, WalkState_Regexp_ptr, WalkState_bool, WalkState_i32,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Chunk_e572a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_2406f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_22b2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_f22b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_5fd26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_34722 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_aeb85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_e81a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_88cc5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_cc5df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_c3131 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_649e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_7be8f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_3cb38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Lambda_f72e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_212ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_a8904 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_19c1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_ce619 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_38224 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_2e40c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_26597 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_AlignedSpace_f875d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenerationLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Value_3ba48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LastEdgeAndCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OldLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestCase_b58d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestCase_a5565 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestCase_768a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestCase_02173 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Wrapped_9b602 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Wrapped_973ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_YoungLimit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AnyInvocable_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_UnrecognizedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AlignedType_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AlignedType_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_string_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e15f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_TestInfo_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1065 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_30c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Operator_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_SubType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Block {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Allocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d598 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ec2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a6a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_911e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9ff2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8099 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d8e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_03d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d740 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_08d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a3f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f0ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d9bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FilePathAndData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FuzzTest_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FuzzTest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Input_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Input {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StateTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_State {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ASTNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_IRObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_State_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_State_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Frame {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_InstCond {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Job {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AddState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Thread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Thread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Prefilter_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Inst {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RE2_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RuneRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_IndexValue_ce9a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_IndexValue_2810d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Splice {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_bool_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_Frag_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_Frag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_Info_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_Info_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9094 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WalkState_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_76c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5448 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e350 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0f2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5f42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4135 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_395e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9ce5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_81fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_61b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8100 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_85af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_786e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0a76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4c15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_23e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d780 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d845 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e1ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5c54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4b7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0501 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7c2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ae81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f7d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5ed0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_02c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ecc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_39c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b894 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_819a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ddd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_edd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a8cc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ed03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_f1b3_cf1b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8600 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e009 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8403 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1386 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6f41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3b36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d584 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_54bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5961 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c451 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b6f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d0ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ea18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_797b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b9f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_dc1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8c77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_76c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_691e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3432 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6563 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b4f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_40c9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_233c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_402f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6373 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_bc3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b14a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_31a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4989 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1673 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5387 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b4df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6824 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_92be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_16b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5b9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_525b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3816 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d0fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5f1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2bea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_37a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_139a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4f5f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c27a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1e05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4cf6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2887 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3aa8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4c40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4ef9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9393 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c2ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2c66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d9f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1ab6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4f89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b033 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_087d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4237 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_21a6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_72bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_60d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e333 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_92f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3ac8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_289a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7139 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1842 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d581 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9089 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_382c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9a8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3b62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_20f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7925 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_55f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9b20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2ebf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_43be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1b3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f050 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_69af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4776 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e4ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2da6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_41ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_87e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f046 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0a22 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4bd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_25f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d12e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_dd06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_f64_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_f32_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_f32_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_i16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_i8_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_u8_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_usize_12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_usize_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_usize_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_u16_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_Simd128_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_Simd128_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_array_Simd128_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ae3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_list_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_list_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_03e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8be0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f6d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f3f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6c13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6738 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d844 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_010a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_093e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7a50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_map_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_map_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_optional_ASTNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_optional_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b1ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3b17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_const_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a09b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7214 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cfce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_const_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4953 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0ce9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c72b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_f64_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0eb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f717 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_089f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_Regexp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_ByteSize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4dcf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8c8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_u32_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_usize_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a888 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_fn_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_bool_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_const_i8_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f9ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c6ee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c2ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7765 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a6b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_802f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4b9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c2b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9f84 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ecd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f7e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_356e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_24e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c93b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1aef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c21a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fdee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7082 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_i32_TestCaseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_array_i32_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b12f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_list_CopyableAny {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2800 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_453f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_00ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a4e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7e6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b670 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_058e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ff4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_set_i32_set_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8f5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_string_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_da38 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cbbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d037 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f319 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6c44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_f702_ff702 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1ab5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7b2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_450d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_89aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3276 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_74ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b623 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_vector_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_40bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_tuple_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4ef2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_dc33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_44ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_bc71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8407 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_57b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_52ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_21d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c8dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4b2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_f702_df702 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a665 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_43a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_u8_array {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0caa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_MergeThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_CachedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e705 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8cbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_66da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0af8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1331 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_44d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_610d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9488 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ca40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e258 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4ba0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a5fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d86a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7982 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a75e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fc9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b355 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_871c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ff94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7d3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ce48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_732b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9370 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6ccf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4df1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a7eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_variant_Flag_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e46a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c1a2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ae7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Value {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7df7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Edge {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3a17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_f1b3_4f1b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0724 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_ValType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_i32_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e9ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_string_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_u8_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_u32_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_u16_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_867a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_07c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Matcher_Node_ptr_ref {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_a5e62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_551fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_39ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_2695a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_51569 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4c9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_75a5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_OnceAction_fn_054af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_be760 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_edb87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_0fb12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_89f48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_579d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_06398 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_5eb46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_def7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_5a05c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_90ced {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_30dd2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_7491c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_cac51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_040f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_b4a39 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_b4343 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_51c2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_e14cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_92613 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_cb277 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_26d92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_f0682 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_ad493 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_2b189 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_1ee71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_f333a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_62fdd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_3ec31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_InstantiationInfo_a31a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OnceImpl_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DefaultExportKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DriverActionKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DriverActionSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EdgeKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EdgeSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ModuleGraphSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OpKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SourceModuleSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StmtSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SyntheticModuleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ThenExportSpec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ThenSettleKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WrapperKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Global_Function {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Global_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Local_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TracedReference_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_876c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NonTrivial_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Flags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ThreadId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestClass1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Location {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ScopeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DeleteNative {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ObjectRequest {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4dbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_MockTaskRunner_93998 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SnapshotScopeId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ee15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d8ef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_59b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_VariableDefinition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Chunk_c9432 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DeleteCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0b82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c704 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FeedbackSlot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FlagAndName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Float32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Handle_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Handle_HeapNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Handle_JSArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Handle_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_caf0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cbb7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3717 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ParkedThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PositionTableEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PropertyDetails {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Register {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RunningThread_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FunctionId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Segment_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SegmentBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Simd128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Tagged_FixedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_Value_c15c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmCodePointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WithSharedManagedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_XMMRegister {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ParameterType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AllocatedOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ConstantOperand {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0e09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_aade {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Instruction_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Instruction_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BlockCompletion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LoopData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PersistentMap_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WriteBarrierKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_SharedOperator_196dc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_SharedOperator_c2041 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_PureOperator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BinaryOperation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3d68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MachInst2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MemoryAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AddOrSub128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ArchShuffle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BoundedLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BoundedPartialLoop {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Float32Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Float64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OverflowBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ShuffleWithZeroInput {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SwizzleConstants {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Word32Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Word64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RegisterTransfer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GoldenCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TestCaseData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StackEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_LeafNode_ptr_9237b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TreeNodeBase_ptr_76a17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_LeafNode_ptr_82762 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TreeNodeBase_ptr_84839 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_LeafNode_ptr_80c5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TreeNodeBase_ptr_7bf7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_LeafNode_ptr_576b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TreeNodeBase_ptr_bae00 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_LeafNode_ptr_c3bb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TreeNodeBase_ptr_6f37e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_MockTaskRunner_f4245 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Flag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_InternalFieldData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_OneByteResource_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TwoByteResource_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BreakPoint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BreakpointValues {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CompileResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DebugSideTableEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_MockTaskRunner_abf78 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_MockTaskRunner_9e78e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestResolver_9e8ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestResolver_a7f2c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_AddressType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_CompileType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EmptyResolver {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FuzzBinopOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FuzzExtMulPairwiseTree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenericKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MetricsRecorder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Nullability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TrapHandlerStyle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmCodeRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_allocator_traits_allocator_TestResolver_ddbe2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmOpcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FieldType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_FunctionType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NumType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RecursionGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RefType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SubType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ValType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmModuleCompiled {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmModuleDecoded {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_WasmModuleInstantiated {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_442b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b004 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4d20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cd1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_aa98 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c2ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6fa0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4450 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9dc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e613 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c018 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_bf4c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_440b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_5345 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_StrongRootAllocator_Wrapped {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_056b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_eeed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ZoneIntAllocator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7d93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_431e {
    pub _empty: u8,
}

impl __Cr_allocator_traits_allocator_AlignedSpace_19c1b {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_6a8d4,
        __n: usize,
    ) -> *mut FlagOps_optional_string_AlignedSpace {
        __Cr_allocator_AlignedSpace_6a8d4::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_38224 {
    #[inline]
    pub unsafe fn allocate(__a: *mut __Cr_allocator_AlignedSpace_f7226, __n: usize) -> *mut FlagOps_usize_AlignedSpace {
        __Cr_allocator_AlignedSpace_f7226::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_f875d {
    #[inline]
    pub unsafe fn allocate(__a: *mut __Cr_allocator_AlignedSpace_a841a, __n: usize) -> *mut FlagOps_bool_AlignedSpace {
        __Cr_allocator_AlignedSpace_a841a::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_212ce {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_3edb0,
        __n: usize,
    ) -> *mut FlagOps_optional_bool_AlignedSpace {
        __Cr_allocator_AlignedSpace_3edb0::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_26597 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_0f074,
        __n: usize,
    ) -> *mut FlagOps_TimeBudgetType_AlignedSpace {
        __Cr_allocator_AlignedSpace_0f074::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_a8904 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_36c80,
        __n: usize,
    ) -> *mut FlagOps_optional_usize_AlignedSpace {
        __Cr_allocator_AlignedSpace_36c80::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_ce619 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_3cb66,
        __n: usize,
    ) -> *mut FlagOps_string_AlignedSpace {
        __Cr_allocator_AlignedSpace_3cb66::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_2e40c {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut __Cr_allocator_AlignedSpace_0b67f,
        __n: usize,
    ) -> *mut FlagOps_Duration_AlignedSpace {
        __Cr_allocator_AlignedSpace_0b67f::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_AlignedType_1, __n: usize) -> *mut AlignedType_1 {
        allocator_AlignedType_1::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_AlignedType_2, __n: usize) -> *mut AlignedType_2 {
        allocator_AlignedType_2::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_FuzzTest {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_FuzzTest, __n: usize) -> *mut FuzzTest {
        allocator_FuzzTest::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Input {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Input, __n: usize) -> *mut FuzzTestFuzzerImpl_Input {
        allocator_Input::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_State_ptr {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_State_ptr, __n: usize) -> *mut *mut DFA_State {
        allocator_State_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_InstCond {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_InstCond, __n: usize) -> *mut InstCond {
        allocator_InstCond::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Thread {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Thread, __n: usize) -> *mut NFA_Thread {
        allocator_Thread::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_WalkState_bool, __n: usize) -> *mut WalkState_bool {
        allocator_WalkState_bool::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_WalkState_i32, __n: usize) -> *mut WalkState_i32 {
        allocator_WalkState_i32::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_WalkState_Frag, __n: usize) -> *mut WalkState_Frag {
        allocator_WalkState_Frag::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_WalkState_Info_ptr, __n: usize) -> *mut WalkState_Info_ptr {
        allocator_WalkState_Info_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_WalkState_Regexp_ptr, __n: usize) -> *mut WalkState_Regexp_ptr {
        allocator_WalkState_Regexp_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_76c9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3ee4, __n: usize) -> *mut __hash_node_const_i8_ptr_void_ptr {
        allocator_3ee4::allocate(__a, __n)
    }
}

impl allocator_traits_5448 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c995, __n: usize) -> *mut __hash_node_const_HeapEntry_ptr_void_ptr {
        allocator_c995::allocate(__a, __n)
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_a10f_ref_usize_84ff8(
        __a: *mut allocator_a10f,
        __n: usize,
    ) -> *mut __hash_node_0dda {
        allocator_a10f::__Cr_allocate_usize_bbdb6(__a, __n)
    }
}

impl allocator_traits_e350 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5354, __n: usize) -> *mut __hash_node_e83b {
        allocator_5354::allocate(__a, __n)
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_9476_ref_usize_5f4ea(
        __a: *mut allocator_9476,
        __n: usize,
    ) -> *mut __hash_node_5ff8 {
        allocator_9476::__Cr_allocate_usize_4d269(__a, __n)
    }
}

impl allocator_traits_0f2d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1011, __n: usize) -> *mut __hash_node_55b8 {
        allocator_1011::allocate(__a, __n)
    }
}

impl allocator_traits_5f42 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9b15, __n: usize) -> *mut __hash_node_3016 {
        allocator_9b15::allocate(__a, __n)
    }
}

impl allocator_traits_4135 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ac17, __n: usize) -> *mut __hash_node_85c7 {
        allocator_ac17::allocate(__a, __n)
    }
}

impl allocator_traits_395e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5241, __n: usize) -> *mut __hash_node_InlineCacheState_void_ptr {
        allocator_5241::allocate(__a, __n)
    }
}

impl allocator_traits_9ce5 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_OpIndex_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_OpIndex_void_ptr {
        allocator___hash_node_OpIndex_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_81fa {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_NodeType_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_NodeType_void_ptr {
        allocator___hash_node_NodeType_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_61b7 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_bf54,
        __n: usize,
    ) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d {
        allocator_bf54::allocate(__a, __n)
    }
}

impl allocator_traits_8100 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_e69c,
        __n: usize,
    ) -> *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294 {
        allocator_e69c::allocate(__a, __n)
    }
}

impl allocator_traits_85af {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_29d9, __n: usize) -> *mut __hash_node_CanonicalTypeIndex_void_ptr {
        allocator_29d9::allocate(__a, __n)
    }
}

impl allocator_traits_786e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_af58, __n: usize) -> *mut *mut __hash_node_base_a077 {
        allocator_af58::allocate(__a, __n)
    }
}

impl allocator_traits_0a76 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_887d, __n: usize) -> *mut *mut __hash_node_base_f664 {
        allocator_887d::allocate(__a, __n)
    }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_aecf_ref_usize_a5c1a(
        __a: *mut allocator_aecf,
        __n: usize,
    ) -> *mut *mut __hash_node_base_5ed9 {
        allocator_aecf::__Cr_allocate_usize_6a980(__a, __n)
    }
}

impl allocator_traits_4c15 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7444, __n: usize) -> *mut *mut __hash_node_base_ff68 {
        allocator_7444::allocate(__a, __n)
    }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_adf1_ref_usize_b46ba(
        __a: *mut allocator_adf1,
        __n: usize,
    ) -> *mut *mut __hash_node_base_5e66 {
        allocator_adf1::__Cr_allocate_usize_6cb21(__a, __n)
    }
}

impl allocator_traits_23e3 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f83b, __n: usize) -> *mut *mut __hash_node_base_1b82 {
        allocator_f83b::allocate(__a, __n)
    }
}

impl allocator_traits_d780 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1172, __n: usize) -> *mut *mut __hash_node_base_0efd {
        allocator_1172::allocate(__a, __n)
    }
}

impl allocator_traits_d845 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9eac, __n: usize) -> *mut *mut __hash_node_base_6bce {
        allocator_9eac::allocate(__a, __n)
    }
}

impl allocator_traits_e1ac {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ddbe, __n: usize) -> *mut *mut __hash_node_base_5825 {
        allocator_ddbe::allocate(__a, __n)
    }
}

impl allocator_traits_5c54 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_69e3,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr {
        allocator_69e3::allocate(__a, __n)
    }
}

impl allocator_traits_4b7f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f4dd, __n: usize) -> *mut *mut __hash_node_base_4205 {
        allocator_f4dd::allocate(__a, __n)
    }
}

impl allocator_traits_7c2d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_951f, __n: usize) -> *mut *mut __hash_node_base_b491 {
        allocator_951f::allocate(__a, __n)
    }
}

impl allocator_traits_0501 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_63ff, __n: usize) -> *mut *mut __hash_node_base_8d7a {
        allocator_63ff::allocate(__a, __n)
    }
}

impl allocator_traits_ae81 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_02e1, __n: usize) -> *mut *mut __hash_node_base_f396 {
        allocator_02e1::allocate(__a, __n)
    }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___list_node_CopyableAny_void_ptr,
        __n: usize,
    ) -> *mut __list_node_CopyableAny_void_ptr {
        allocator___list_node_CopyableAny_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_5ed0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_dd0b, __n: usize) -> *mut __list_node_ElementOfImplCorpusType_void_ptr {
        allocator_dd0b::allocate(__a, __n)
    }
}

impl allocator_traits_02c3 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___list_node_i32_void_ptr, __n: usize) -> *mut __list_node_i32_void_ptr {
        allocator___list_node_i32_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_ecc9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5206, __n: usize) -> *mut __list_node_261e {
        allocator_5206::allocate(__a, __n)
    }
}

impl allocator_traits_39c4 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___list_node_tuple_i8_void_ptr,
        __n: usize,
    ) -> *mut __list_node_tuple_i8_void_ptr {
        allocator___list_node_tuple_i8_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_b894 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2903, __n: usize) -> *mut __list_node_6b16 {
        allocator_2903::allocate(__a, __n)
    }
}

impl allocator_traits_819a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6b8a, __n: usize) -> *mut __list_node_ba5d {
        allocator_6b8a::allocate(__a, __n)
    }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_92fa, __n: usize) -> *mut __list_node_4eab {
        allocator_92fa::allocate(__a, __n)
    }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_bf8c, __n: usize) -> *mut __list_node_df83 {
        allocator_bf8c::allocate(__a, __n)
    }
}

impl allocator_traits_a8cc {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_822b, __n: usize) -> *mut __list_node_3af6 {
        allocator_822b::allocate(__a, __n)
    }
}

impl allocator_traits_ed03 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0b87, __n: usize) -> *mut __list_node_3656 {
        allocator_0b87::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5221, __n: usize) -> *mut __list_node_ff9f {
        allocator_5221::allocate(__a, __n)
    }
}

impl allocator_traits_8600 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6304, __n: usize) -> *mut __list_node_6e62 {
        allocator_6304::allocate(__a, __n)
    }
}

impl allocator_traits_e009 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2d38, __n: usize) -> *mut __list_node_a585 {
        allocator_2d38::allocate(__a, __n)
    }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_514c, __n: usize) -> *mut __list_node_cdb3 {
        allocator_514c::allocate(__a, __n)
    }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_750f, __n: usize) -> *mut __list_node_JumpTablePatcher_void_ptr {
        allocator_750f::allocate(__a, __n)
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_be29, __n: usize) -> *mut __list_node_JumpTableRunner_void_ptr {
        allocator_be29::allocate(__a, __n)
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8b79, __n: usize) -> *mut __list_node_ThreadWithNewIsolate_void_ptr {
        allocator_8b79::allocate(__a, __n)
    }
}

impl allocator_traits_54bc {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_5460,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b {
        allocator_5460::allocate(__a, __n)
    }
}

impl allocator_traits_5961 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_9aa3,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2 {
        allocator_9aa3::allocate(__a, __n)
    }
}

impl allocator_traits_c451 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_2638,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178 {
        allocator_2638::allocate(__a, __n)
    }
}

impl allocator_traits_b6f3 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_9c8f,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe {
        allocator_9c8f::allocate(__a, __n)
    }
}

impl allocator_traits_d0ed {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_d865,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc {
        allocator_d865::allocate(__a, __n)
    }
}

impl allocator_traits_ea18 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_af17,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9 {
        allocator_af17::allocate(__a, __n)
    }
}

impl allocator_traits_797b {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_f0f8,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715 {
        allocator_f0f8::allocate(__a, __n)
    }
}

impl allocator_traits_b9f6 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_2d86,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0 {
        allocator_2d86::allocate(__a, __n)
    }
}

impl allocator_traits_dc1e {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_df2f,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c {
        allocator_df2f::allocate(__a, __n)
    }
}

impl allocator_traits_8c77 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_d2f0,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779 {
        allocator_d2f0::allocate(__a, __n)
    }
}

impl allocator_traits_76c6 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_2245,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7 {
        allocator_2245::allocate(__a, __n)
    }
}

impl allocator_traits_691e {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_3b40,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df {
        allocator_3b40::allocate(__a, __n)
    }
}

impl allocator_traits_3432 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_1d39,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd {
        allocator_1d39::allocate(__a, __n)
    }
}

impl allocator_traits_6563 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator_a283,
        __n: usize,
    ) -> *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004 {
        allocator_a283::allocate(__a, __n)
    }
}

impl allocator_traits_b4f9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_17cc, __n: usize) -> *mut __shared_ptr_emplace_tuple_bool_bool_299d {
        allocator_17cc::allocate(__a, __n)
    }
}

impl allocator_traits_40c9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_208e, __n: usize) -> *mut __shared_ptr_emplace_1b76 {
        allocator_208e::allocate(__a, __n)
    }
}

impl allocator_traits_233c {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_baf7, __n: usize) -> *mut __shared_ptr_emplace_b5db {
        allocator_baf7::allocate(__a, __n)
    }
}

impl allocator_traits_402f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c6eb, __n: usize) -> *mut __shared_ptr_emplace_4d27 {
        allocator_c6eb::allocate(__a, __n)
    }
}

impl allocator_traits_6373 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_be62, __n: usize) -> *mut __shared_ptr_emplace_8bbb {
        allocator_be62::allocate(__a, __n)
    }
}

impl allocator_traits_bc3b {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0c7a, __n: usize) -> *mut __shared_ptr_emplace_f34a {
        allocator_0c7a::allocate(__a, __n)
    }
}

impl allocator_traits_b14a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4abd, __n: usize) -> *mut __shared_ptr_emplace_33cf {
        allocator_4abd::allocate(__a, __n)
    }
}

impl allocator_traits_31a6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6aba, __n: usize) -> *mut __shared_ptr_emplace_9193 {
        allocator_6aba::allocate(__a, __n)
    }
}

impl allocator_traits_4989 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_046f, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_61c0 {
        allocator_046f::allocate(__a, __n)
    }
}

impl allocator_traits_1673 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6132, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_3e31 {
        allocator_6132::allocate(__a, __n)
    }
}

impl allocator_traits_5387 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_eeef, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_6654 {
        allocator_eeef::allocate(__a, __n)
    }
}

impl allocator_traits_b4df {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1ae5, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_e0c9 {
        allocator_1ae5::allocate(__a, __n)
    }
}

impl allocator_traits_6824 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7986, __n: usize) -> *mut __shared_ptr_emplace_88de {
        allocator_7986::allocate(__a, __n)
    }
}

impl allocator_traits_92be {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_641b, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_1cdc {
        allocator_641b::allocate(__a, __n)
    }
}

impl allocator_traits_16b3 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6e22, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_c866 {
        allocator_6e22::allocate(__a, __n)
    }
}

impl allocator_traits_5b9b {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b5bf, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_d780 {
        allocator_b5bf::allocate(__a, __n)
    }
}

impl allocator_traits_525b {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_767c, __n: usize) -> *mut __shared_ptr_emplace_5a6a {
        allocator_767c::allocate(__a, __n)
    }
}

impl allocator_traits_3816 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e2ac, __n: usize) -> *mut __shared_ptr_emplace_OnceAction_fn_1e17 {
        allocator_e2ac::allocate(__a, __n)
    }
}

impl allocator_traits_d0fa {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4c58, __n: usize) -> *mut __shared_ptr_emplace_OnceImpl_usize_97bf {
        allocator_4c58::allocate(__a, __n)
    }
}

impl allocator_traits_5f1b {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3cba, __n: usize) -> *mut __shared_ptr_emplace_DeleteNative_c9db {
        allocator_3cba::allocate(__a, __n)
    }
}

impl allocator_traits_2bea {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_fdb8, __n: usize) -> *mut __shared_ptr_emplace_e102 {
        allocator_fdb8::allocate(__a, __n)
    }
}

impl allocator_traits_37a4 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5bcc, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_f6a6 {
        allocator_5bcc::allocate(__a, __n)
    }
}

impl allocator_traits_139a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b431, __n: usize) -> *mut __shared_ptr_emplace_DeleteCounter_22f4 {
        allocator_b431::allocate(__a, __n)
    }
}

impl allocator_traits_4f5f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_45a4, __n: usize) -> *mut __shared_ptr_emplace_2e6a {
        allocator_45a4::allocate(__a, __n)
    }
}

impl allocator_traits_c27a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b53f, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_605d {
        allocator_b53f::allocate(__a, __n)
    }
}

impl allocator_traits_1e05 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f212, __n: usize) -> *mut __shared_ptr_emplace_CompileResolver_b6fb {
        allocator_f212::allocate(__a, __n)
    }
}

impl allocator_traits_2887 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9669, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_a44e {
        allocator_9669::allocate(__a, __n)
    }
}

impl allocator_traits_4cf6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f5e3, __n: usize) -> *mut __shared_ptr_emplace_MockTaskRunner_68a3 {
        allocator_f5e3::allocate(__a, __n)
    }
}

impl allocator_traits_3aa8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1844, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_86cc {
        allocator_1844::allocate(__a, __n)
    }
}

impl allocator_traits_4c40 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2191, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_e693 {
        allocator_2191::allocate(__a, __n)
    }
}

impl allocator_traits_4ef9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c329, __n: usize) -> *mut __shared_ptr_emplace_EmptyResolver_1b3a {
        allocator_c329::allocate(__a, __n)
    }
}

impl allocator_traits_9393 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8335, __n: usize) -> *mut __shared_ptr_emplace_MetricsRecorder_be78 {
        allocator_8335::allocate(__a, __n)
    }
}

impl allocator_traits_c2ce {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6712, __n: usize) -> *mut __shared_ptr_emplace_TestResolver_8383 {
        allocator_6712::allocate(__a, __n)
    }
}

impl allocator_traits_2c66 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_7a9c, __n: usize) -> *mut __tree_node_e37d {
        allocator_7a9c::allocate(__a, __n)
    }
}

impl allocator_traits_d9f6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_154b, __n: usize) -> *mut __tree_node_2327 {
        allocator_154b::allocate(__a, __n)
    }
}

impl allocator_traits_1ab6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0d14, __n: usize) -> *mut __tree_node_const_NotAssignable_ptr_void_ptr {
        allocator_0d14::allocate(__a, __n)
    }
}

impl allocator_traits_4f89 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1c61, __n: usize) -> *mut __tree_node_BasePage_ptr_void_ptr {
        allocator_1c61::allocate(__a, __n)
    }
}

impl allocator_traits_b033 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_f64_void_ptr, __n: usize) -> *mut __tree_node_f64_void_ptr {
        allocator___tree_node_f64_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_087d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_f32_void_ptr, __n: usize) -> *mut __tree_node_f32_void_ptr {
        allocator___tree_node_f32_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_4237 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_i64_void_ptr, __n: usize) -> *mut __tree_node_i64_void_ptr {
        allocator___tree_node_i64_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_21a6 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_isize_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_isize_void_ptr {
        allocator___tree_node_isize_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_72bf {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_RuneRange_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_RuneRange_void_ptr {
        allocator___tree_node_RuneRange_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_60d7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_i16_void_ptr, __n: usize) -> *mut __tree_node_i16_void_ptr {
        allocator___tree_node_i16_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_e333 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_i8_void_ptr, __n: usize) -> *mut __tree_node_i8_void_ptr {
        allocator___tree_node_i8_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_a763 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_d23a, __n: usize) -> *mut __tree_node___value_type_i32_string_void_ptr {
        allocator_d23a::allocate(__a, __n)
    }
}

impl allocator_traits_3ac8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e7c9, __n: usize) -> *mut __tree_node_d46e {
        allocator_e7c9::allocate(__a, __n)
    }
}

impl allocator_traits_289a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8295, __n: usize) -> *mut __tree_node_24d6 {
        allocator_8295::allocate(__a, __n)
    }
}

impl allocator_traits_7139 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c204, __n: usize) -> *mut __tree_node_caf4 {
        allocator_c204::allocate(__a, __n)
    }
}

impl allocator_traits_1842 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0e9e, __n: usize) -> *mut __tree_node_54d3 {
        allocator_0e9e::allocate(__a, __n)
    }
}

impl allocator_traits_5ee9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_856a, __n: usize) -> *mut __tree_node_40e4 {
        allocator_856a::allocate(__a, __n)
    }
}

impl allocator_traits_d581 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c820, __n: usize) -> *mut __tree_node_f348 {
        allocator_c820::allocate(__a, __n)
    }
}

impl allocator_traits_9089 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_176d, __n: usize) -> *mut __tree_node_e372 {
        allocator_176d::allocate(__a, __n)
    }
}

impl allocator_traits_382c {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3e41, __n: usize) -> *mut __tree_node_7ddf {
        allocator_3e41::allocate(__a, __n)
    }
}

impl allocator_traits_9a8d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5891, __n: usize) -> *mut __tree_node_8d84 {
        allocator_5891::allocate(__a, __n)
    }
}

impl allocator_traits_3b62 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f882, __n: usize) -> *mut __tree_node_977d {
        allocator_f882::allocate(__a, __n)
    }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_4e6e_ref_usize_53198(
        __a: *mut allocator_4e6e,
        __n: usize,
    ) -> *mut __tree_node_c7d7 {
        allocator_4e6e::__Cr_allocate_usize_e6781(__a, __n)
    }
}

impl allocator_traits_20f0 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_36cd, __n: usize) -> *mut __tree_node_ce73 {
        allocator_36cd::allocate(__a, __n)
    }
}

impl allocator_traits_7925 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8435, __n: usize) -> *mut __tree_node___value_type_usize_bool_void_ptr {
        allocator_8435::allocate(__a, __n)
    }
}

impl allocator_traits_55f2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_94d0, __n: usize) -> *mut __tree_node_1750 {
        allocator_94d0::allocate(__a, __n)
    }
}

impl allocator_traits_9b20 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_88eb, __n: usize) -> *mut __tree_node_b088 {
        allocator_88eb::allocate(__a, __n)
    }
}

impl allocator_traits_2ebf {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2c6d, __n: usize) -> *mut __tree_node_dc66 {
        allocator_2c6d::allocate(__a, __n)
    }
}

impl allocator_traits_43be {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ef4a, __n: usize) -> *mut __tree_node_1bd3 {
        allocator_ef4a::allocate(__a, __n)
    }
}

impl allocator_traits_1b3c {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_87bb, __n: usize) -> *mut __tree_node_0594 {
        allocator_87bb::allocate(__a, __n)
    }
}

impl allocator_traits_f050 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6e99, __n: usize) -> *mut __tree_node_5996 {
        allocator_6e99::allocate(__a, __n)
    }
}

impl allocator_traits_69af {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_910e, __n: usize) -> *mut __tree_node_4573 {
        allocator_910e::allocate(__a, __n)
    }
}

impl allocator_traits_4776 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_0e19, __n: usize) -> *mut __tree_node___value_type_Key_Key_void_ptr {
        allocator_0e19::allocate(__a, __n)
    }
}

impl allocator_traits_e4ce {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e324, __n: usize) -> *mut __tree_node_3c58 {
        allocator_e324::allocate(__a, __n)
    }
}

impl allocator_traits_2da6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_u8_void_ptr, __n: usize) -> *mut __tree_node_u8_void_ptr {
        allocator___tree_node_u8_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_41ab {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_u64_void_ptr, __n: usize) -> *mut __tree_node_u64_void_ptr {
        allocator___tree_node_u64_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_87e7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator___tree_node_u16_void_ptr, __n: usize) -> *mut __tree_node_u16_void_ptr {
        allocator___tree_node_u16_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_f046 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b59d, __n: usize) -> *mut __tree_node_NormalPage_ptr_void_ptr {
        allocator_b59d::allocate(__a, __n)
    }
}

impl allocator_traits_0a22 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b7cd, __n: usize) -> *mut __tree_node_PositionTableEntry_void_ptr {
        allocator_b7cd::allocate(__a, __n)
    }
}

impl allocator_traits_4bd9 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_Tagged_Smi_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_Tagged_Smi_void_ptr {
        allocator___tree_node_Tagged_Smi_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_25f8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_570f, __n: usize) -> *mut __tree_node_InstructionOperand_void_ptr {
        allocator_570f::allocate(__a, __n)
    }
}

impl allocator_traits_d12e {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_OpIndex_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_OpIndex_void_ptr {
        allocator___tree_node_OpIndex_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_dd06 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_Node_ptr_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_Node_ptr_void_ptr {
        allocator___tree_node_Node_ptr_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_string_view {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_string_view, __n: usize) -> *mut string_view {
        allocator_string_view::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_u8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_u8, __n: usize) -> *mut u8 { allocator_u8::allocate(__a, __n) }
}

impl allocator_traits_aade {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_FrameStateDescriptor_ptr, __n: usize) -> *mut *mut FrameStateDescriptor {
        allocator_FrameStateDescriptor_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Instruction_ptr, __n: usize) -> *mut *mut Instruction {
        allocator_Instruction_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_442b {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut RecyclingZoneAllocator___list_node_i32_void_ptr,
        __n: usize,
    ) -> *mut __list_node_i32_void_ptr {
        RecyclingZoneAllocator___list_node_i32_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_b004 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_i32_void_ptr {
        RecyclingZoneAllocator___tree_node_i32_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_cd1c {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60,
        __n: usize,
    ) -> *mut SnapshotTable_bool_KeyData_SnapshotData {
        internal_RecyclingZoneAllocator_SnapshotData_afc60::allocate(__a, __n)
    }
}

impl allocator_traits_c2ff {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
        __n: usize,
    ) -> *mut SnapshotTable_i32_Data_SnapshotData {
        internal_RecyclingZoneAllocator_SnapshotData_c6dd6::allocate(__a, __n)
    }
}

impl allocator_traits_4450 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
        __n: usize,
    ) -> *mut SnapshotTable_i32_SnapshotData {
        internal_RecyclingZoneAllocator_SnapshotData_c3ea9::allocate(__a, __n)
    }
}

impl allocator_traits_e613 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
        __n: usize,
    ) -> *mut SnapshotTableEntry_bool_KeyData {
        RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData::allocate(__a, __n)
    }
}

impl allocator_traits_bf4c {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
        __n: usize,
    ) -> *mut SnapshotTableEntry_i32_Data {
        RecyclingZoneAllocator_SnapshotTableEntry_i32_Data::allocate(__a, __n)
    }
}

impl allocator_traits_5345 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
        __n: usize,
    ) -> *mut SnapshotTableEntry_i32_NoKeyData {
        RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData::allocate(__a, __n)
    }
}

impl allocator_traits_056b {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut StrongRootAllocator___list_node_usize_void_ptr,
        __n: usize,
    ) -> *mut __list_node_usize_void_ptr {
        allocator___list_node_usize_void_ptr::allocate(__a as *mut allocator___list_node_usize_void_ptr, __n)
    }
}

impl allocator_traits_eeed {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut StrongRootAllocator___tree_node_usize_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_usize_void_ptr {
        allocator___tree_node_usize_void_ptr::allocate(__a as *mut allocator___tree_node_usize_void_ptr, __n)
    }
}

impl allocator_traits_7d93 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut ZoneAllocator___list_node_i32_void_ptr,
        __n: usize,
    ) -> *mut __list_node_i32_void_ptr {
        ZoneAllocator___list_node_i32_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_431e {
    #[inline]
    pub unsafe fn allocate(__a: *mut ZoneAllocator_5bdf, __n: usize) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        ZoneAllocator_5bdf::allocate(__a, __n)
    }
}

impl __Cr_allocator_traits_allocator_Chunk_e572a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Chunk_773b5, __p: *mut ChunkSource_Chunk, __n: usize) {
        __Cr_allocator_Chunk_773b5::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_19c1b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_6a8d4,
        __p: *mut FlagOps_optional_string_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_6a8d4::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_38224 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_f7226,
        __p: *mut FlagOps_usize_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_f7226::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_f875d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_a841a,
        __p: *mut FlagOps_bool_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_a841a::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_212ce {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_3edb0,
        __p: *mut FlagOps_optional_bool_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_3edb0::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_26597 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_0f074,
        __p: *mut FlagOps_TimeBudgetType_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_0f074::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_a8904 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_36c80,
        __p: *mut FlagOps_optional_usize_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_36c80::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_ce619 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_3cb66,
        __p: *mut FlagOps_string_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_3cb66::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_2e40c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_AlignedSpace_0b67f,
        __p: *mut FlagOps_Duration_AlignedSpace,
        __n: usize,
    ) {
        __Cr_allocator_AlignedSpace_0b67f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenerationLimit {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_GenerationLimit,
        __p: *mut Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit,
        __n: usize,
    ) {
        allocator_GenerationLimit::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Value_3ba48 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Value_56af6, __p: *mut Value, __n: usize) {
        __Cr_allocator_Value_56af6::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_LastEdgeAndCounter,
        __p: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
        __n: usize,
    ) {
        allocator_LastEdgeAndCounter::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OldLimit {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_OldLimit,
        __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit,
        __n: usize,
    ) {
        allocator_OldLimit::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_02173 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_TestCase_f53b5,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr_allocator_TestCase_f53b5::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_768a2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_TestCase_db987,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr_allocator_TestCase_db987::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_a5565 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_TestCase_207b2,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr_allocator_TestCase_207b2::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_b58d1 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_TestCase_d66e8,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __n: usize,
    ) {
        __Cr_allocator_TestCase_d66e8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_YoungLimit {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_YoungLimit,
        __p: *mut HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit,
        __n: usize,
    ) {
        allocator_YoungLimit::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AnyInvocable_fn, __p: *mut absl_AnyInvocable_fn_1c00c, __n: usize) {
        allocator_AnyInvocable_fn::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_UnrecognizedFlag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_UnrecognizedFlag, __p: *mut UnrecognizedFlag, __n: usize) {
        allocator_UnrecognizedFlag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AlignedType_1, __p: *mut AlignedType_1, __n: usize) {
        allocator_AlignedType_1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AlignedType_2, __p: *mut AlignedType_2, __n: usize) {
        allocator_AlignedType_2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_string_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_string_ptr, __p: *mut *const string, __n: usize) {
        allocator_const_string_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e15f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_504b, __p: *mut *const MatcherDescriberInterface, __n: usize) {
        allocator_504b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_TestInfo_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_TestInfo_ptr, __p: *mut *const TestInfo, __n: usize) {
        allocator_const_TestInfo_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1065 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_894b, __p: *mut *const SnapshotSourceScopeData, __n: usize) {
        allocator_894b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_30c9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_HeapGraphEdge_ptr, __p: *mut *const HeapGraphEdge, __n: usize) {
        allocator_const_HeapGraphEdge_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Operator_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Operator_ptr, __p: *mut *const Operator, __n: usize) {
        allocator_const_Operator_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_SubType_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_SubType_ptr, __p: *mut *const SubType, __n: usize) {
        allocator_const_SubType_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Block {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Block, __p: *mut Block, __n: usize) {
        allocator_Block::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Allocation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Allocation, __p: *mut TestAllocationSampler_Allocation, __n: usize) {
        allocator_Allocation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d598 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_375c, __p: *mut BasicCrossThreadPersistent_GCed_69a7, __n: usize) {
        allocator_375c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ec2e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3db1, __p: *mut BasicCrossThreadPersistent_GCed_e4e9, __n: usize) {
        allocator_3db1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a6a0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cf8a, __p: *mut BasicMember_GCed_50b4, __n: usize) {
        allocator_cf8a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_911e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_ce71,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        __n: usize,
    ) {
        allocator_ce71::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9ff2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_75ea,
        __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        __n: usize,
    ) {
        allocator_75ea::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8099 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e21a, __p: *mut BasicPersistent_GCed_131072_161b, __n: usize) {
        allocator_e21a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d8e0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_8671,
        __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
        __n: usize,
    ) {
        allocator_8671::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_03d6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_9b88,
        __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy,
        __n: usize,
    ) {
        allocator_9b88::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d740 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_77ff, __p: *mut BasicPersistent_EphemeronKey_9f7d, __n: usize) {
        allocator_77ff::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_HeapObjectHeader_ptr, __p: *mut *mut HeapObjectHeader, __n: usize) {
        allocator_HeapObjectHeader_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_CopyableAny, __p: *mut CopyableAny, __n: usize) {
        allocator_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DictionaryEntry_string, __p: *mut DictionaryEntry_string, __n: usize) {
        allocator_DictionaryEntry_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_08d8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DictionaryEntry_vector_i32,
        __p: *mut DictionaryEntry_vector_i32,
        __n: usize,
    ) {
        allocator_DictionaryEntry_vector_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DictionaryEntry_vector_u8,
        __p: *mut DictionaryEntry_vector_u8,
        __n: usize,
    ) {
        allocator_DictionaryEntry_vector_u8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f0ef {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DictionaryEntry_vector_u16,
        __p: *mut DictionaryEntry_vector_u16,
        __n: usize,
    ) {
        allocator_DictionaryEntry_vector_u16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d9bd {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_ElementOfImplCorpusType,
        __p: *mut ElementOfImplCorpusType,
        __n: usize,
    ) {
        allocator_ElementOfImplCorpusType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FilePathAndData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FilePathAndData, __p: *mut FilePathAndData, __n: usize) {
        allocator_FilePathAndData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FuzzTest_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FuzzTest_ptr, __p: *mut *mut FuzzTest, __n: usize) {
        allocator_FuzzTest_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FuzzTest {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FuzzTest, __p: *mut FuzzTest, __n: usize) {
        allocator_FuzzTest::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Input_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Input_ptr, __p: *mut *mut FuzzTestFuzzerImpl_Input, __n: usize) {
        allocator_Input_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Input {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Input, __p: *mut FuzzTestFuzzerImpl_Input, __n: usize) {
        allocator_Input::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Edge {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Edge, __p: *mut RegexpDFA_Edge, __n: usize) {
        allocator_Edge::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StateTransition {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_StateTransition,
        __p: *mut RegexpDFA_State_StateTransition,
        __n: usize,
    ) {
        allocator_StateTransition::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_State {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_State_8f3d0, __p: *mut RegexpDFA_State, __n: usize) {
        __Cr_allocator_State_8f3d0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ASTNode_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ASTNode_ptr, __p: *mut *mut ASTNode, __n: usize) {
        allocator_ASTNode_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ASTNode {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ASTNode, __p: *mut ASTNode, __n: usize) {
        allocator_ASTNode::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_IRObject {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_IRObject, __p: *mut IRObject, __n: usize) {
        allocator_IRObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_State_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_State_ptr_ptr, __p: *mut *mut *mut DFA_State, __n: usize) {
        allocator_State_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_State_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_State_ptr, __p: *mut *mut DFA_State, __n: usize) {
        allocator_State_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Frame {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Frame, __p: *mut Frame, __n: usize) {
        allocator_Frame::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_InstCond {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_InstCond, __p: *mut InstCond, __n: usize) {
        allocator_InstCond::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Thread_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Thread_ptr, __p: *mut *mut NFA_Thread, __n: usize) {
        allocator_Thread_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Thread {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Thread, __p: *mut NFA_Thread, __n: usize) {
        allocator_Thread::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Prefilter_ptr, __p: *mut *mut Prefilter, __n: usize) {
        allocator_Prefilter_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Entry, __p: *mut PrefilterTree_Entry, __n: usize) {
        allocator_Entry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Inst {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Inst, __p: *mut Prog_Inst, __n: usize) {
        allocator_Inst::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RE2_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RE2_ptr, __p: *mut *mut RE2, __n: usize) {
        allocator_RE2_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Regexp_ptr, __p: *mut *mut Regexp, __n: usize) {
        allocator_Regexp_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RuneRange {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RuneRange, __p: *mut RuneRange, __n: usize) {
        allocator_RuneRange::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Splice {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Splice, __p: *mut Splice, __n: usize) {
        allocator_Splice::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_bool_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_bool_ptr, __p: *mut *mut WalkState_bool, __n: usize) {
        allocator_WalkState_bool_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_bool, __p: *mut WalkState_bool, __n: usize) {
        allocator_WalkState_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_i32_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_i32_ptr, __p: *mut *mut WalkState_i32, __n: usize) {
        allocator_WalkState_i32_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_i32, __p: *mut WalkState_i32, __n: usize) {
        allocator_WalkState_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_Frag_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_Frag_ptr, __p: *mut *mut WalkState_Frag, __n: usize) {
        allocator_WalkState_Frag_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_Frag, __p: *mut WalkState_Frag, __n: usize) {
        allocator_WalkState_Frag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_WalkState_Info_ptr_ptr,
        __p: *mut *mut WalkState_Info_ptr,
        __n: usize,
    ) {
        allocator_WalkState_Info_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_Info_ptr, __p: *mut WalkState_Info_ptr, __n: usize) {
        allocator_WalkState_Info_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9094 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_WalkState_Regexp_ptr_ptr,
        __p: *mut *mut WalkState_Regexp_ptr,
        __n: usize,
    ) {
        allocator_WalkState_Regexp_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WalkState_Regexp_ptr, __p: *mut WalkState_Regexp_ptr, __n: usize) {
        allocator_WalkState_Regexp_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_i8, __p: *mut i8, __n: usize) {
        allocator_i8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_76c9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3ee4, __p: *mut __hash_node_const_i8_ptr_void_ptr, __n: usize) {
        allocator_3ee4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5448 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c995, __p: *mut __hash_node_const_HeapEntry_ptr_void_ptr, __n: usize) {
        allocator_c995::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e350 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5354, __p: *mut __hash_node_e83b, __n: usize) {
        allocator_5354::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0f2d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1011, __p: *mut __hash_node_55b8, __n: usize) {
        allocator_1011::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5f42 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9b15, __p: *mut __hash_node_3016, __n: usize) {
        allocator_9b15::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4135 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ac17, __p: *mut __hash_node_85c7, __n: usize) {
        allocator_ac17::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_395e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5241, __p: *mut __hash_node_InlineCacheState_void_ptr, __n: usize) {
        allocator_5241::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9ce5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_OpIndex_void_ptr,
        __p: *mut __hash_node_OpIndex_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_OpIndex_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_81fa {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_NodeType_void_ptr,
        __p: *mut __hash_node_NodeType_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_NodeType_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_61b7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_bf54,
        __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d,
        __n: usize,
    ) {
        allocator_bf54::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8100 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_e69c,
        __p: *mut __Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294,
        __n: usize,
    ) {
        allocator_e69c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_85af {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_29d9, __p: *mut __hash_node_CanonicalTypeIndex_void_ptr, __n: usize) {
        allocator_29d9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_786e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_af58, __p: *mut *mut __hash_node_base_a077, __n: usize) {
        allocator_af58::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0a76 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_887d, __p: *mut *mut __hash_node_base_f664, __n: usize) {
        allocator_887d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_aecf_ref___hash_node_base_5ed9_ptr_pt_c61b3(
        __a: *mut allocator_aecf,
        __p: *mut *mut __hash_node_base_5ed9,
        __n: usize,
    ) {
        allocator_aecf::__Cr_deallocate___hash_node_base_5ed9_ptr_ptr_usize_24873(__a, __p, __n);
    }
}

impl allocator_traits_4c15 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7444, __p: *mut *mut __hash_node_base_ff68, __n: usize) {
        allocator_7444::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_23e3 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f83b, __p: *mut *mut __hash_node_base_1b82, __n: usize) {
        allocator_f83b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d780 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1172, __p: *mut *mut __hash_node_base_0efd, __n: usize) {
        allocator_1172::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d845 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9eac, __p: *mut *mut __hash_node_base_6bce, __n: usize) {
        allocator_9eac::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e1ac {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ddbe, __p: *mut *mut __hash_node_base_5825, __n: usize) {
        allocator_ddbe::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5c54 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_69e3,
        __p: *mut *mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr,
        __n: usize,
    ) {
        allocator_69e3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4b7f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f4dd, __p: *mut *mut __hash_node_base_4205, __n: usize) {
        allocator_f4dd::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7c2d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_951f, __p: *mut *mut __hash_node_base_b491, __n: usize) {
        allocator_951f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0501 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_63ff, __p: *mut *mut __hash_node_base_8d7a, __n: usize) {
        allocator_63ff::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ae81 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_02e1, __p: *mut *mut __hash_node_base_f396, __n: usize) {
        allocator_02e1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_CopyableAny_void_ptr,
        __p: *mut __list_node_CopyableAny_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_CopyableAny_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5ed0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_dd0b,
        __p: *mut __list_node_ElementOfImplCorpusType_void_ptr,
        __n: usize,
    ) {
        allocator_dd0b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_02c3 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_i32_void_ptr,
        __p: *mut __list_node_i32_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_i32_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ecc9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5206, __p: *mut __list_node_261e, __n: usize) {
        allocator_5206::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_39c4 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_tuple_i8_void_ptr,
        __p: *mut __list_node_tuple_i8_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_tuple_i8_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b894 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2903, __p: *mut __list_node_6b16, __n: usize) {
        allocator_2903::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_819a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6b8a, __p: *mut __list_node_ba5d, __n: usize) {
        allocator_6b8a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_92fa, __p: *mut __list_node_4eab, __n: usize) {
        allocator_92fa::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_bf8c, __p: *mut __list_node_df83, __n: usize) {
        allocator_bf8c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a8cc {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_822b, __p: *mut __list_node_3af6, __n: usize) {
        allocator_822b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ed03 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0b87, __p: *mut __list_node_3656, __n: usize) {
        allocator_0b87::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5221, __p: *mut __list_node_ff9f, __n: usize) {
        allocator_5221::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8600 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6304, __p: *mut __list_node_6e62, __n: usize) {
        allocator_6304::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e009 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2d38, __p: *mut __list_node_a585, __n: usize) {
        allocator_2d38::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_514c, __p: *mut __list_node_cdb3, __n: usize) {
        allocator_514c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_750f, __p: *mut __list_node_JumpTablePatcher_void_ptr, __n: usize) {
        allocator_750f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_be29, __p: *mut __list_node_JumpTableRunner_void_ptr, __n: usize) {
        allocator_be29::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_8b79,
        __p: *mut __list_node_ThreadWithNewIsolate_void_ptr,
        __n: usize,
    ) {
        allocator_8b79::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_54bc {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_5460,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b,
        __n: usize,
    ) {
        allocator_5460::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5961 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_9aa3,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2,
        __n: usize,
    ) {
        allocator_9aa3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c451 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_2638,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178,
        __n: usize,
    ) {
        allocator_2638::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b6f3 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_9c8f,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe,
        __n: usize,
    ) {
        allocator_9c8f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d0ed {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_d865,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc,
        __n: usize,
    ) {
        allocator_d865::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ea18 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_af17,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9,
        __n: usize,
    ) {
        allocator_af17::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_797b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_f0f8,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715,
        __n: usize,
    ) {
        allocator_f0f8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b9f6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_2d86,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0,
        __n: usize,
    ) {
        allocator_2d86::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_dc1e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_df2f,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c,
        __n: usize,
    ) {
        allocator_df2f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8c77 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_d2f0,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779,
        __n: usize,
    ) {
        allocator_d2f0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_76c6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_2245,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7,
        __n: usize,
    ) {
        allocator_2245::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_691e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_3b40,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df,
        __n: usize,
    ) {
        allocator_3b40::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3432 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_1d39,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd,
        __n: usize,
    ) {
        allocator_1d39::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6563 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_a283,
        __p: *mut __Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004,
        __n: usize,
    ) {
        allocator_a283::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b4f9 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_17cc,
        __p: *mut __shared_ptr_emplace_tuple_bool_bool_299d,
        __n: usize,
    ) {
        allocator_17cc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_40c9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_208e, __p: *mut __shared_ptr_emplace_1b76, __n: usize) {
        allocator_208e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_233c {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_baf7, __p: *mut __shared_ptr_emplace_b5db, __n: usize) {
        allocator_baf7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_402f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c6eb, __p: *mut __shared_ptr_emplace_4d27, __n: usize) {
        allocator_c6eb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6373 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_be62, __p: *mut __shared_ptr_emplace_8bbb, __n: usize) {
        allocator_be62::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_bc3b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0c7a, __p: *mut __shared_ptr_emplace_f34a, __n: usize) {
        allocator_0c7a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b14a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4abd, __p: *mut __shared_ptr_emplace_33cf, __n: usize) {
        allocator_4abd::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_31a6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6aba, __p: *mut __shared_ptr_emplace_9193, __n: usize) {
        allocator_6aba::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4989 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_046f, __p: *mut __shared_ptr_emplace_OnceAction_fn_61c0, __n: usize) {
        allocator_046f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1673 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6132, __p: *mut __shared_ptr_emplace_OnceAction_fn_3e31, __n: usize) {
        allocator_6132::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5387 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_eeef, __p: *mut __shared_ptr_emplace_OnceAction_fn_6654, __n: usize) {
        allocator_eeef::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b4df {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1ae5, __p: *mut __shared_ptr_emplace_OnceAction_fn_e0c9, __n: usize) {
        allocator_1ae5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6824 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7986, __p: *mut __shared_ptr_emplace_88de, __n: usize) {
        allocator_7986::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_92be {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_641b, __p: *mut __shared_ptr_emplace_OnceAction_fn_1cdc, __n: usize) {
        allocator_641b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_16b3 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6e22, __p: *mut __shared_ptr_emplace_OnceAction_fn_c866, __n: usize) {
        allocator_6e22::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5b9b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b5bf, __p: *mut __shared_ptr_emplace_OnceAction_fn_d780, __n: usize) {
        allocator_b5bf::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_525b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_767c, __p: *mut __shared_ptr_emplace_5a6a, __n: usize) {
        allocator_767c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3816 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e2ac, __p: *mut __shared_ptr_emplace_OnceAction_fn_1e17, __n: usize) {
        allocator_e2ac::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d0fa {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4c58, __p: *mut __shared_ptr_emplace_OnceImpl_usize_97bf, __n: usize) {
        allocator_4c58::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5f1b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3cba, __p: *mut __shared_ptr_emplace_DeleteNative_c9db, __n: usize) {
        allocator_3cba::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2bea {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_fdb8, __p: *mut __shared_ptr_emplace_e102, __n: usize) {
        allocator_fdb8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_37a4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5bcc, __p: *mut __shared_ptr_emplace_MockTaskRunner_f6a6, __n: usize) {
        allocator_5bcc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_139a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b431, __p: *mut __shared_ptr_emplace_DeleteCounter_22f4, __n: usize) {
        allocator_b431::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4f5f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_45a4, __p: *mut __shared_ptr_emplace_2e6a, __n: usize) {
        allocator_45a4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c27a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b53f, __p: *mut __shared_ptr_emplace_MockTaskRunner_605d, __n: usize) {
        allocator_b53f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1e05 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_f212,
        __p: *mut __shared_ptr_emplace_CompileResolver_b6fb,
        __n: usize,
    ) {
        allocator_f212::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2887 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9669, __p: *mut __shared_ptr_emplace_MockTaskRunner_a44e, __n: usize) {
        allocator_9669::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4cf6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f5e3, __p: *mut __shared_ptr_emplace_MockTaskRunner_68a3, __n: usize) {
        allocator_f5e3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3aa8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1844, __p: *mut __shared_ptr_emplace_TestResolver_86cc, __n: usize) {
        allocator_1844::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4c40 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2191, __p: *mut __shared_ptr_emplace_TestResolver_e693, __n: usize) {
        allocator_2191::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4ef9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c329, __p: *mut __shared_ptr_emplace_EmptyResolver_1b3a, __n: usize) {
        allocator_c329::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9393 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_8335,
        __p: *mut __shared_ptr_emplace_MetricsRecorder_be78,
        __n: usize,
    ) {
        allocator_8335::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c2ce {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6712, __p: *mut __shared_ptr_emplace_TestResolver_8383, __n: usize) {
        allocator_6712::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2c66 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7a9c, __p: *mut __tree_node_e37d, __n: usize) {
        allocator_7a9c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d9f6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_154b, __p: *mut __tree_node_2327, __n: usize) {
        allocator_154b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1ab6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_0d14,
        __p: *mut __tree_node_const_NotAssignable_ptr_void_ptr,
        __n: usize,
    ) {
        allocator_0d14::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4f89 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1c61, __p: *mut __tree_node_BasePage_ptr_void_ptr, __n: usize) {
        allocator_1c61::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b033 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_f64_void_ptr,
        __p: *mut __tree_node_f64_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_f64_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_087d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_f32_void_ptr,
        __p: *mut __tree_node_f32_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_f32_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4237 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_i64_void_ptr,
        __p: *mut __tree_node_i64_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_i64_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_21a6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_isize_void_ptr,
        __p: *mut __tree_node_isize_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_isize_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_72bf {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_RuneRange_void_ptr,
        __p: *mut __tree_node_RuneRange_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_RuneRange_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_60d7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_i16_void_ptr,
        __p: *mut __tree_node_i16_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_i16_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e333 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_i8_void_ptr,
        __p: *mut __tree_node_i8_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_i8_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_92f1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a093, __p: *mut __tree_node_fee5, __n: usize) {
        allocator_a093::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a763 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_d23a,
        __p: *mut __tree_node___value_type_i32_string_void_ptr,
        __n: usize,
    ) {
        allocator_d23a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3ac8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e7c9, __p: *mut __tree_node_d46e, __n: usize) {
        allocator_e7c9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_289a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8295, __p: *mut __tree_node_24d6, __n: usize) {
        allocator_8295::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7139 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c204, __p: *mut __tree_node_caf4, __n: usize) {
        allocator_c204::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1842 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0e9e, __p: *mut __tree_node_54d3, __n: usize) {
        allocator_0e9e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5ee9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_856a, __p: *mut __tree_node_40e4, __n: usize) {
        allocator_856a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d581 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c820, __p: *mut __tree_node_f348, __n: usize) {
        allocator_c820::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9089 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_176d, __p: *mut __tree_node_e372, __n: usize) {
        allocator_176d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_382c {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3e41, __p: *mut __tree_node_7ddf, __n: usize) {
        allocator_3e41::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9a8d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5891, __p: *mut __tree_node_8d84, __n: usize) {
        allocator_5891::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3b62 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f882, __p: *mut __tree_node_977d, __n: usize) {
        allocator_f882::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_20f0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_36cd, __p: *mut __tree_node_ce73, __n: usize) {
        allocator_36cd::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7925 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_8435,
        __p: *mut __tree_node___value_type_usize_bool_void_ptr,
        __n: usize,
    ) {
        allocator_8435::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_55f2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_94d0, __p: *mut __tree_node_1750, __n: usize) {
        allocator_94d0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9b20 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_88eb, __p: *mut __tree_node_b088, __n: usize) {
        allocator_88eb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2ebf {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2c6d, __p: *mut __tree_node_dc66, __n: usize) {
        allocator_2c6d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_43be {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ef4a, __p: *mut __tree_node_1bd3, __n: usize) {
        allocator_ef4a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1b3c {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_87bb, __p: *mut __tree_node_0594, __n: usize) {
        allocator_87bb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f050 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6e99, __p: *mut __tree_node_5996, __n: usize) {
        allocator_6e99::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_69af {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_910e, __p: *mut __tree_node_4573, __n: usize) {
        allocator_910e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4776 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_0e19,
        __p: *mut __tree_node___value_type_Key_Key_void_ptr,
        __n: usize,
    ) {
        allocator_0e19::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e4ce {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e324, __p: *mut __tree_node_3c58, __n: usize) {
        allocator_e324::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2da6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_u8_void_ptr,
        __p: *mut __tree_node_u8_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_u8_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_41ab {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_u64_void_ptr,
        __p: *mut __tree_node_u64_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_u64_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_87e7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_u16_void_ptr,
        __p: *mut __tree_node_u16_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_u16_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f046 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b59d, __p: *mut __tree_node_NormalPage_ptr_void_ptr, __n: usize) {
        allocator_b59d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0a22 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b7cd, __p: *mut __tree_node_PositionTableEntry_void_ptr, __n: usize) {
        allocator_b7cd::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4bd9 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_Tagged_Smi_void_ptr,
        __p: *mut __tree_node_Tagged_Smi_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_Tagged_Smi_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_25f8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_570f, __p: *mut __tree_node_InstructionOperand_void_ptr, __n: usize) {
        allocator_570f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d12e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_OpIndex_void_ptr,
        __p: *mut __tree_node_OpIndex_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_OpIndex_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_dd06 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_Node_ptr_void_ptr,
        __p: *mut __tree_node_Node_ptr_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_Node_ptr_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_f64_8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_f64_8, __p: *mut array_f64_8, __n: usize) {
        allocator_array_f64_8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_f32_16 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_f32_16, __p: *mut array_f32_16, __n: usize) {
        allocator_array_f32_16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_f32_8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_f32_8, __p: *mut array_f32_8, __n: usize) {
        allocator_array_f32_8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_i32_4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_i32_4, __p: *mut array_i32_4, __n: usize) {
        allocator_array_i32_4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_i16_16 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_i16_16, __p: *mut array_i16_16, __n: usize) {
        allocator_array_i16_16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_i8_32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_i8_32, __p: *mut array_i8_32, __n: usize) {
        allocator_array_i8_32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_u8_16 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_u8_16, __p: *mut array_u8_16, __n: usize) {
        allocator_array_u8_16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_u8_32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_u8_32, __p: *mut array_u8_32, __n: usize) {
        allocator_array_u8_32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_usize_12 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_usize_12, __p: *mut array_usize_12, __n: usize) {
        allocator_array_usize_12::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_usize_4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_usize_4, __p: *mut array_usize_4, __n: usize) {
        allocator_array_usize_4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_usize_8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_usize_8, __p: *mut array_usize_8, __n: usize) {
        allocator_array_usize_8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_u16_16 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_u16_16, __p: *mut array_u16_16, __n: usize) {
        allocator_array_u16_16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_Simd128_2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_Simd128_2, __p: *mut array_Simd128_2, __n: usize) {
        allocator_array_Simd128_2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_Simd128_3 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_Simd128_3, __p: *mut array_Simd128_3, __n: usize) {
        allocator_array_Simd128_3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_array_Simd128_4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_array_Simd128_4, __p: *mut array_Simd128_4, __n: usize) {
        allocator_array_Simd128_4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_list_CopyableAny, __p: *mut list_CopyableAny, __n: usize) {
        allocator_list_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ae3e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_list_ElementOfImplCorpusType,
        __p: *mut list_ElementOfImplCorpusType,
        __n: usize,
    ) {
        allocator_list_ElementOfImplCorpusType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_list_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_list_i32, __p: *mut list_i32, __n: usize) {
        allocator_list_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_list_tuple_i8, __p: *mut list_tuple_i8, __n: usize) {
        allocator_list_tuple_i8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_03e2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5308, __p: *mut list_db77, __n: usize) {
        allocator_5308::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8be0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8761, __p: *mut list_tuple_ElementOfImplCorpusType_u8, __n: usize) {
        allocator_8761::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f6d8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1143, __p: *mut list_6dd3, __n: usize) {
        allocator_1143::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f3f2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_list_tuple_string_CopyableAny,
        __p: *mut list_tuple_string_CopyableAny,
        __n: usize,
    ) {
        allocator_list_tuple_string_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6c13 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a590, __p: *mut list_ff33, __n: usize) {
        allocator_a590::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6738 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cf61, __p: *mut list_98dd, __n: usize) {
        allocator_cf61::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d844 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8216, __p: *mut list_c7b7, __n: usize) {
        allocator_8216::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_010a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_eac5, __p: *mut list_c801, __n: usize) {
        allocator_eac5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_093e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b34d, __p: *mut list_tuple_u8_ElementOfImplCorpusType, __n: usize) {
        allocator_b34d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7a50 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d288, __p: *mut list_24c3, __n: usize) {
        allocator_d288::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_map_i32_i32, __p: *mut map_i32_i32, __n: usize) {
        allocator_map_i32_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_map_string_Value {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_map_string_Value, __p: *mut map_string_Value, __n: usize) {
        allocator_map_string_Value::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_optional_ASTNode, __p: *mut optional_ASTNode, __n: usize) {
        allocator_optional_ASTNode::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_optional_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_optional_i32, __p: *mut optional_i32, __n: usize) {
        allocator_optional_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3b17 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_const_i8_ptr_const_i8_ptr,
        __p: *mut pair_const_i8_ptr_const_i8_ptr,
        __n: usize,
    ) {
        allocator_pair_const_i8_ptr_const_i8_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4953 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_const_UseCounterFeature_i32,
        __p: *mut pair_const_UseCounterFeature_i32,
        __n: usize,
    ) {
        allocator_pair_const_UseCounterFeature_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c72b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_HeapObjectHeader_ptr_bool,
        __p: *mut pair_HeapObjectHeader_ptr_bool,
        __n: usize,
    ) {
        allocator_pair_HeapObjectHeader_ptr_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_f64_usize, __p: *mut pair_f64_usize, __n: usize) {
        allocator_pair_f64_usize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_089f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8197, __p: *mut pair_span_const_u8_9d38, __n: usize) {
        allocator_8197::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_Value {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_Value, __p: *mut pair_string_Value, __n: usize) {
        allocator_pair_string_Value::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_Regexp_ptr, __p: *mut pair_string_Regexp_ptr, __n: usize) {
        allocator_pair_string_Regexp_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_usize {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_usize, __p: *mut pair_string_usize, __n: usize) {
        allocator_pair_string_usize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_ByteSize, __p: *mut pair_string_ByteSize, __n: usize) {
        allocator_pair_string_ByteSize::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4dcf {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_vector_i32_vector_i32,
        __p: *mut pair_vector_i32_vector_i32,
        __n: usize,
    ) {
        allocator_pair_vector_i32_vector_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8c8a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_faa9, __p: *mut pair_3bd7, __n: usize) {
        allocator_faa9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_u32_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_u32_string, __p: *mut pair_u32_string, __n: usize) {
        allocator_pair_u32_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_usize_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_usize_i32, __p: *mut pair_usize_i32, __n: usize) {
        allocator_pair_usize_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a888 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0420, __p: *mut pair_LocationOperand_LocationOperand, __n: usize) {
        allocator_0420::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_fn_const_void_ptr, __p: *mut pair_fn_const_void_ptr, __n: usize) {
        allocator_pair_fn_const_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_set_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_set_i32, __p: *mut set_i32, __n: usize) {
        allocator_set_i32::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_8ccd6,
        __p: *mut __Cr_shared_ptr_TestInfo_32115,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_8ccd6::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_e90b8,
        __p: *mut __Cr_shared_ptr_TestInfo_48e9b,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_e90b8::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_3478e,
        __p: *mut __Cr_shared_ptr_TestInfo_a4087,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_3478e::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_4d600,
        __p: *mut __Cr_shared_ptr_TestInfo_ace03,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_4d600::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_1705b,
        __p: *mut __Cr_shared_ptr_TestInfo_e1c50,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_1705b::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_1f10d,
        __p: *mut __Cr_shared_ptr_TestInfo_e090a,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_1f10d::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_41b81,
        __p: *mut __Cr_shared_ptr_TestInfo_70141,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_41b81::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_a593d,
        __p: *mut __Cr_shared_ptr_TestInfo_d1edd,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_a593d::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_584f1,
        __p: *mut __Cr_shared_ptr_TestInfo_dd7a5,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_584f1::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_6a51f,
        __p: *mut __Cr_shared_ptr_TestInfo_292c7,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_6a51f::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_cb8e5,
        __p: *mut __Cr_shared_ptr_TestInfo_b1149,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_cb8e5::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_57e34,
        __p: *mut __Cr_shared_ptr_TestInfo_58c94,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_57e34::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_2511b,
        __p: *mut __Cr_shared_ptr_TestInfo_47978,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_2511b::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_9aaa4,
        __p: *mut __Cr_shared_ptr_TestInfo_a4fb9,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_9aaa4::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_094b5,
        __p: *mut __Cr_shared_ptr_TestInfo_8fbc1,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_094b5::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_6ce2e,
        __p: *mut __Cr_shared_ptr_TestInfo_acf37,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_6ce2e::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_14141,
        __p: *mut __Cr_shared_ptr_TestInfo_e733f,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_14141::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_1d3bc,
        __p: *mut __Cr_shared_ptr_TestInfo_906d9,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_1d3bc::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_69515,
        __p: *mut __Cr_shared_ptr_TestInfo_36875,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_69515::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_77cfb,
        __p: *mut __Cr_shared_ptr_TestInfo_ac99e,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_77cfb::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_ded6c,
        __p: *mut __Cr_shared_ptr_TestInfo_d00de,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_ded6c::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_f08de,
        __p: *mut __Cr_shared_ptr_TestInfo_03b8b,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_f08de::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_03c28,
        __p: *mut __Cr_shared_ptr_TestInfo_f29e3,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_03c28::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_626b4,
        __p: *mut __Cr_shared_ptr_TestInfo_01db1,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_626b4::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_dd6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_26190,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_dd6b8::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_c9bd9,
        __p: *mut __Cr_shared_ptr_TestInfo_99cfa,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_c9bd9::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_01699,
        __p: *mut __Cr_shared_ptr_TestInfo_9a36f,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_01699::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_d9503,
        __p: *mut __Cr_shared_ptr_TestInfo_89a4d,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_d9503::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_e0e62,
        __p: *mut __Cr_shared_ptr_TestInfo_22a01,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_e0e62::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_fb6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_b693c,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_fb6b8::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_5f218,
        __p: *mut __Cr_shared_ptr_TestInfo_42626,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_5f218::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_0f17a,
        __p: *mut __Cr_shared_ptr_TestInfo_4a05c,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_0f17a::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_shared_ptr_TestInfo_37044,
        __p: *mut __Cr_shared_ptr_TestInfo_012c5,
        __n: usize,
    ) {
        __Cr_allocator_shared_ptr_TestInfo_37044::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_bool {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_bool, __p: *mut tuple_bool, __n: usize) {
        allocator_tuple_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_i8, __p: *mut tuple_i8, __n: usize) {
        allocator_tuple_i8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_const_i8_ptr_i32, __p: *mut tuple_const_i8_ptr_i32, __n: usize) {
        allocator_tuple_const_i8_ptr_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_f64 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_f64, __p: *mut tuple_f64, __n: usize) {
        allocator_tuple_f64::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f9ec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_df65, __p: *mut tuple_CopyableAny_7dda, __n: usize) {
        allocator_df65::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c6ee {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_0c54, __p: *mut tuple_CopyableAny_aefe, __n: usize) {
        allocator_0c54::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c2ef {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_CopyableAny_CopyableAny,
        __p: *mut tuple_CopyableAny_CopyableAny,
        __n: usize,
    ) {
        allocator_tuple_CopyableAny_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_CopyableAny, __p: *mut tuple_CopyableAny, __n: usize) {
        allocator_tuple_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7765 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a6e7, __p: *mut tuple_b38f, __n: usize) {
        allocator_a6e7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a6b7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cd9a, __p: *mut tuple_1705, __n: usize) {
        allocator_cd9a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_802f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d5ef, __p: *mut tuple_c20e, __n: usize) {
        allocator_d5ef::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4b9e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b739, __p: *mut tuple_5abf, __n: usize) {
        allocator_b739::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c2b1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7c77, __p: *mut tuple_8723, __n: usize) {
        allocator_7c77::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9f84 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2225, __p: *mut tuple_59c5, __n: usize) {
        allocator_2225::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ecd2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2503, __p: *mut tuple_cefd, __n: usize) {
        allocator_2503::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f7e8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_36b4, __p: *mut tuple_225c, __n: usize) {
        allocator_36b4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_356e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_7137, __p: *mut tuple_292b, __n: usize) {
        allocator_7137::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_24e9 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_ElementOfImplCorpusType_u8,
        __p: *mut tuple_ElementOfImplCorpusType_u8,
        __n: usize,
    ) {
        allocator_tuple_ElementOfImplCorpusType_u8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c93b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_ElementOfImplCorpusType,
        __p: *mut tuple_ElementOfImplCorpusType,
        __n: usize,
    ) {
        allocator_tuple_ElementOfImplCorpusType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1aef {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_dc00, __p: *mut tuple_ASTNode_CopyableAny_CopyableAny, __n: usize) {
        allocator_dc00::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c21a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_i32_i32_tuple_i32,
        __p: *mut tuple_i32_i32_tuple_i32,
        __n: usize,
    ) {
        allocator_tuple_i32_i32_tuple_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fdee {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_i32_i32_vector_u8_bool,
        __p: *mut tuple_i32_i32_vector_u8_bool,
        __n: usize,
    ) {
        allocator_tuple_i32_i32_vector_u8_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7082 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_i32_i32_vector_u8,
        __p: *mut tuple_i32_i32_vector_u8,
        __n: usize,
    ) {
        allocator_tuple_i32_i32_vector_u8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_i32, __p: *mut tuple_i32, __n: usize) {
        allocator_tuple_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_array_i32_4, __p: *mut tuple_array_i32_4, __n: usize) {
        allocator_tuple_array_i32_4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b12f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d62b, __p: *mut tuple_array_Simd128_4_a123, __n: usize) {
        allocator_d62b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_list_CopyableAny, __p: *mut tuple_list_CopyableAny, __n: usize) {
        allocator_tuple_list_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2800 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_list_i32_list_i32,
        __p: *mut tuple_list_i32_list_i32,
        __n: usize,
    ) {
        allocator_tuple_list_i32_list_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_453f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d7fb, __p: *mut tuple_fff1, __n: usize) {
        allocator_d7fb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_24fb, __p: *mut tuple_list_tuple_string_CopyableAny, __n: usize) {
        allocator_24fb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a4e9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_dde4, __p: *mut tuple_4b37, __n: usize) {
        allocator_dde4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7e6f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_07af, __p: *mut tuple_7018, __n: usize) {
        allocator_07af::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1f0c, __p: *mut tuple_a178, __n: usize) {
        allocator_1f0c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_058e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4b70, __p: *mut tuple_5bd2, __n: usize) {
        allocator_4b70::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_63d3, __p: *mut tuple_44cc, __n: usize) {
        allocator_63d3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_set_i32_set_i32, __p: *mut tuple_set_i32_set_i32, __n: usize) {
        allocator_tuple_set_i32_set_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8f5b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_string_CopyableAny,
        __p: *mut tuple_string_CopyableAny,
        __n: usize,
    ) {
        allocator_tuple_string_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_string_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_string_string, __p: *mut tuple_string_string, __n: usize) {
        allocator_tuple_string_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_da38 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_string_Flags_vector_u8,
        __p: *mut tuple_string_Flags_vector_u8,
        __n: usize,
    ) {
        allocator_tuple_string_Flags_vector_u8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cbbc {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_string_Flags_vector_u16,
        __p: *mut tuple_string_Flags_vector_u16,
        __n: usize,
    ) {
        allocator_tuple_string_Flags_vector_u16::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_string, __p: *mut tuple_string, __n: usize) {
        allocator_tuple_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d037 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2c53, __p: *mut tuple_8356, __n: usize) {
        allocator_2c53::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f319 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_tuple_CopyableAny,
        __p: *mut tuple_tuple_CopyableAny,
        __n: usize,
    ) {
        allocator_tuple_tuple_CopyableAny::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6c44 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_419f, __p: *mut tuple_tuple_ElementOfImplCorpusType, __n: usize) {
        allocator_419f::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_f702_ff702 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2ed2, __p: *mut tuple_59d1, __n: usize) {
        allocator_2ed2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1ab5 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2980, __p: *mut tuple_07ea, __n: usize) {
        allocator_2980::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7b2e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_356a, __p: *mut tuple_e895, __n: usize) {
        allocator_356a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_450d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_72b9, __p: *mut tuple_7caf, __n: usize) {
        allocator_72b9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_89aa {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_11ad, __p: *mut tuple_8365, __n: usize) {
        allocator_11ad::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cdb2, __p: *mut tuple_d73d, __n: usize) {
        allocator_cdb2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_74ff {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d625, __p: *mut tuple_f893, __n: usize) {
        allocator_d625::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b623 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_variant_Flag_Flag,
        __p: *mut tuple_variant_Flag_Flag,
        __n: usize,
    ) {
        allocator_tuple_variant_Flag_Flag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_vector_i32_i32, __p: *mut tuple_vector_i32_i32, __n: usize) {
        allocator_tuple_vector_i32_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_vector_Module {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_vector_Module, __p: *mut tuple_vector_Module, __n: usize) {
        allocator_tuple_vector_Module::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_40bb {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_u8_ElementOfImplCorpusType,
        __p: *mut tuple_u8_ElementOfImplCorpusType,
        __n: usize,
    ) {
        allocator_tuple_u8_ElementOfImplCorpusType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_u32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_u32, __p: *mut tuple_u32, __n: usize) {
        allocator_tuple_u32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_tuple_ModuleGraphSpec, __p: *mut tuple_ModuleGraphSpec, __n: usize) {
        allocator_tuple_ModuleGraphSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_52ba {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9bb9, __p: *mut tuple_WasmOpcode_7741, __n: usize) {
        allocator_9bb9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_21d7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_WasmOpcode_Float32_Float32,
        __p: *mut tuple_WasmOpcode_Float32_Float32,
        __n: usize,
    ) {
        allocator_tuple_WasmOpcode_Float32_Float32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c8dc {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_tuple_WasmOpcode_Float32,
        __p: *mut tuple_WasmOpcode_Float32,
        __n: usize,
    ) {
        allocator_tuple_WasmOpcode_Float32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4b2b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8319, __p: *mut tuple_WasmOpcode_ca5a, __n: usize) {
        allocator_8319::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_f702_df702 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ddf8, __p: *mut tuple_WasmOpcode_913c, __n: usize) {
        allocator_ddf8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a665 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_369f, __p: *mut tuple_WasmOpcode_25df, __n: usize) {
        allocator_369f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_43a1 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_MutexTestThread,
        __p: *mut unique_ptr_MutexTestThread,
        __n: usize,
    ) {
        allocator_unique_ptr_MutexTestThread::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_u8_array, __p: *mut unique_ptr_u8_array, __n: usize) {
        allocator_unique_ptr_u8_array::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_u32, __p: *mut unique_ptr_u32, __n: usize) {
        allocator_unique_ptr_u32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0caa {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_DeserializeThread,
        __p: *mut unique_ptr_DeserializeThread,
        __n: usize,
    ) {
        allocator_unique_ptr_DeserializeThread::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_MergeThread, __p: *mut unique_ptr_MergeThread, __n: usize) {
        allocator_unique_ptr_MergeThread::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_CachedData, __p: *mut unique_ptr_CachedData, __n: usize) {
        allocator_unique_ptr_CachedData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e705 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_ConsumeCodeCacheTask,
        __p: *mut unique_ptr_ConsumeCodeCacheTask,
        __n: usize,
    ) {
        allocator_unique_ptr_ConsumeCodeCacheTask::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8cbf {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a669, __p: *mut unique_ptr_ConcurrentAllocationThread, __n: usize) {
        allocator_a669::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_66da {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1dbf, __p: *mut unique_ptr_IdentityMapOnClientThread, __n: usize) {
        allocator_1dbf::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0af8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_InfiniteLooperThread,
        __p: *mut unique_ptr_InfiniteLooperThread,
        __n: usize,
    ) {
        allocator_unique_ptr_InfiniteLooperThread::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1331 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1c93, __p: *mut unique_ptr_9903, __n: usize) {
        allocator_1c93::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_44d4 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_bedc,
        __p: *mut unique_ptr_SharedFixedArrayAllocationThread,
        __n: usize,
    ) {
        allocator_bedc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_610d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2981, __p: *mut unique_ptr_c5fa, __n: usize) {
        allocator_2981::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9488 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_329d,
        __p: *mut unique_ptr_SharedMapSpaceAllocationThread,
        __n: usize,
    ) {
        allocator_329d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ca40 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_589b,
        __p: *mut unique_ptr_SharedOldSpaceAllocationThread,
        __n: usize,
    ) {
        allocator_589b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e258 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d9a9, __p: *mut unique_ptr_6b6d, __n: usize) {
        allocator_d9a9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4ba0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e56d, __p: *mut unique_ptr_c1d7, __n: usize) {
        allocator_e56d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a5fb {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ed8e, __p: *mut unique_ptr_b3bc, __n: usize) {
        allocator_ed8e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d86a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c60f, __p: *mut unique_ptr_TestingAssemblerBuffer, __n: usize) {
        allocator_c60f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7982 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c7f2, __p: *mut unique_ptr_IsolateAllocatingThread, __n: usize) {
        allocator_c7f2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a75e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8ccc, __p: *mut variant_i8_ElementOfImplCorpusType, __n: usize) {
        allocator_8ccc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fc9a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_32cd, __p: *mut variant_CopyableAny_dc04, __n: usize) {
        allocator_32cd::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b355 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a290, __p: *mut variant_CopyableAny_f486, __n: usize) {
        allocator_a290::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_871c {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6ab5, __p: *mut variant_ede0, __n: usize) {
        allocator_6ab5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ff94 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_39d9, __p: *mut variant_ElementOfImplCorpusType_i32, __n: usize) {
        allocator_39d9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7d3b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_aca7, __p: *mut variant_d3fa, __n: usize) {
        allocator_aca7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ce48 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c0b9, __p: *mut variant_e1d0, __n: usize) {
        allocator_c0b9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_732b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e7a9, __p: *mut variant_ElementOfImplCorpusType_u32, __n: usize) {
        allocator_e7a9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9370 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d56d, __p: *mut variant_09ab, __n: usize) {
        allocator_d56d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6ccf {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_856f, __p: *mut variant_00fe, __n: usize) {
        allocator_856f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4df1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1975, __p: *mut variant_37e9, __n: usize) {
        allocator_1975::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a7eb {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f876, __p: *mut variant_1f78, __n: usize) {
        allocator_f876::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_variant_Flag_Flag, __p: *mut variant_Flag_Flag, __n: usize) {
        allocator_variant_Flag_Flag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e46a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_variant_GenericKind_u32,
        __p: *mut variant_GenericKind_u32,
        __n: usize,
    ) {
        allocator_variant_GenericKind_u32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c1a2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4b02, __p: *mut variant_FunctionType_a37b, __n: usize) {
        allocator_4b02::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ae7e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_variant_NumType_RefType,
        __p: *mut variant_NumType_RefType,
        __n: usize,
    ) {
        allocator_variant_NumType_RefType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Value {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Value, __p: *mut __Cr_vector_Value_e452e, __n: usize) {
        allocator_vector_Value::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7df7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_vector_LastEdgeAndCounter,
        __p: *mut vector_LastEdgeAndCounter,
        __n: usize,
    ) {
        allocator_vector_LastEdgeAndCounter::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_bool {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_bool, __p: *mut vector_bool, __n: usize) {
        allocator_vector_bool::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Edge {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Edge, __p: *mut vector_Edge, __n: usize) {
        allocator_vector_Edge::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3a17 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_vector_DriverActionSpec,
        __p: *mut vector_DriverActionSpec,
        __n: usize,
    ) {
        allocator_vector_DriverActionSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_EdgeSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_EdgeSpec, __p: *mut vector_EdgeSpec, __n: usize) {
        allocator_vector_EdgeSpec::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_f1b3_4f1b3 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_vector_SourceModuleSpec,
        __p: *mut vector_SourceModuleSpec,
        __n: usize,
    ) {
        allocator_vector_SourceModuleSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_StmtSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_StmtSpec, __p: *mut vector_StmtSpec, __n: usize) {
        allocator_vector_StmtSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0724 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_vector_SyntheticModuleKind,
        __p: *mut vector_SyntheticModuleKind,
        __n: usize,
    ) {
        allocator_vector_SyntheticModuleKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_FuzzBinopOp, __p: *mut vector_FuzzBinopOp, __n: usize) {
        allocator_vector_FuzzBinopOp::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_FieldType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_FieldType, __p: *mut vector_FieldType, __n: usize) {
        allocator_vector_FieldType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Module {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Module, __p: *mut vector_Module, __n: usize) {
        allocator_vector_Module::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_RecursionGroup {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_RecursionGroup, __p: *mut vector_RecursionGroup, __n: usize) {
        allocator_vector_RecursionGroup::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_SubType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_SubType, __p: *mut vector_SubType, __n: usize) {
        allocator_vector_SubType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_ValType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_ValType, __p: *mut vector_ValType, __n: usize) {
        allocator_vector_ValType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_i32_ref, __p: *mut Matcher_i32_ref, __n: usize) {
        allocator_Matcher_i32_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e9ea {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6cb4, __p: *mut Matcher_f37d, __n: usize) {
        allocator_6cb4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_string_ref, __p: *mut Matcher_string_ref, __n: usize) {
        allocator_Matcher_string_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_u8_ref, __p: *mut Matcher_u8_ref, __n: usize) {
        allocator_Matcher_u8_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_u32_ref, __p: *mut Matcher_u32_ref, __n: usize) {
        allocator_Matcher_u32_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_u16_ref, __p: *mut Matcher_u16_ref, __n: usize) {
        allocator_Matcher_u16_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_867a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Matcher_TryAbortResult_ref,
        __p: *mut Matcher_TryAbortResult_ref,
        __n: usize,
    ) {
        allocator_Matcher_TryAbortResult_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_07c6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Matcher_BasicBlock_ptr_ref,
        __p: *mut Matcher_BasicBlock_ptr_ref,
        __n: usize,
    ) {
        allocator_Matcher_BasicBlock_ptr_ref::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_Node_ptr, __p: *mut Matcher_Node_ptr, __n: usize) {
        allocator_Matcher_Node_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Matcher_Node_ptr_ref, __p: *mut Matcher_Node_ptr_ref, __n: usize) {
        allocator_Matcher_Node_ptr_ref::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_be760 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_1058b,
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_1058b::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_edb87 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_f7089,
        __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_f7089::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_0fb12 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_c6a93,
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_c6a93::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4c001,
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4c001::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_89f48 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_d342d,
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_d342d::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_a0773,
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_a0773::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_579d5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4d724,
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4d724::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_06398 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_77d43,
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_77d43::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5eb46 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4a470,
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4a470::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_def7f {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_d04da,
        __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_d04da::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5a05c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4c1fc,
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4c1fc::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_90ced {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_c19dc,
        __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_c19dc::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_30dd2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_c462e,
        __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_c462e::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_7491c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_c37ff,
        __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_c37ff::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cac51 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_b4e96,
        __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_b4e96::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_040f5 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_1c79e,
        __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_1c79e::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4a39 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_57bc6,
        __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_57bc6::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4343 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_6feea,
        __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_6feea::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_51c2b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_8782a,
        __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_8782a::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_e14cb {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_e7b66,
        __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_e7b66::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_272bc,
        __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_272bc::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_92613 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_c0681,
        __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_c0681::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_2ca35,
        __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_2ca35::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cb277 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_b09ba,
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_b09ba::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_26d92 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_2600a,
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_2600a::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f0682 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_ccda7,
        __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_ccda7::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_ad493 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_9bea0,
        __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_9bea0::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_2b189 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4cebd,
        __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4cebd::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_1ee71 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_6e622,
        __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_6e622::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f333a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_60d85,
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_60d85::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_62fdd {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_e6f6c,
        __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_e6f6c::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_3ec31 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_4e9d8,
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_4e9d8::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_a31a8 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_InstantiationInfo_43040,
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __n: usize,
    ) {
        __Cr_allocator_InstantiationInfo_43040::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DefaultExportKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DefaultExportKind, __p: *mut DefaultExportKind, __n: usize) {
        allocator_DefaultExportKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DriverActionKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DriverActionKind, __p: *mut DriverActionKind, __n: usize) {
        allocator_DriverActionKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DriverActionSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DriverActionSpec, __p: *mut DriverActionSpec, __n: usize) {
        allocator_DriverActionSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EdgeKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EdgeKind, __p: *mut EdgeKind, __n: usize) {
        allocator_EdgeKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EdgeSpec, __p: *mut EdgeSpec, __n: usize) {
        allocator_EdgeSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ModuleGraphSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ModuleGraphSpec, __p: *mut ModuleGraphSpec, __n: usize) {
        allocator_ModuleGraphSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OpKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_OpKind, __p: *mut OpKind, __n: usize) {
        allocator_OpKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SourceModuleSpec, __p: *mut SourceModuleSpec, __n: usize) {
        allocator_SourceModuleSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StmtSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_StmtSpec, __p: *mut StmtSpec, __n: usize) {
        allocator_StmtSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SyntheticModuleKind, __p: *mut SyntheticModuleKind, __n: usize) {
        allocator_SyntheticModuleKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ThenExportSpec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ThenExportSpec, __p: *mut ThenExportSpec, __n: usize) {
        allocator_ThenExportSpec::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ThenSettleKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ThenSettleKind, __p: *mut ThenSettleKind, __n: usize) {
        allocator_ThenSettleKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WrapperKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WrapperKind, __p: *mut WrapperKind, __n: usize) {
        allocator_WrapperKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Global_Function {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Global_Function, __p: *mut Global_Function, __n: usize) {
        allocator_Global_Function::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Global_Module {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Global_Module, __p: *mut Global_Module, __n: usize) {
        allocator_Global_Module::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Isolate_ptr, __p: *mut *mut Isolate, __n: usize) {
        allocator_Isolate_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Local_String_ {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Local_String_, __p: *mut Local_String_, __n: usize) {
        allocator_Local_String_::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TracedReference_Object, __p: *mut TracedReference_Object, __n: usize) {
        allocator_TracedReference_Object::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Flags {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Flags, __p: *mut Flags, __n: usize) {
        allocator_Flags::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SharedFlag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SharedFlag, __p: *mut SharedFlag, __n: usize) {
        allocator_SharedFlag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ThreadId {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ThreadId, __p: *mut ThreadId, __n: usize) {
        allocator_ThreadId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestClass1 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestClass1, __p: *mut TestClass1, __n: usize) {
        allocator_TestClass1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Location {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Location, __p: *mut Location, __n: usize) {
        allocator_Location::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ScopeType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ScopeType, __p: *mut ScopeIterator_ScopeType, __n: usize) {
        allocator_ScopeType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ObjectRequest {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_ObjectRequest,
        __p: *mut InnerPointerResolutionTest_ObjectRequest,
        __n: usize,
    ) {
        allocator_ObjectRequest::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SnapshotScopeId, __p: *mut SnapshotScopeId, __n: usize) {
        allocator_SnapshotScopeId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ee15 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_SnapshotSourceScopeData_ptr,
        __p: *mut *mut SnapshotSourceScopeData,
        __n: usize,
    ) {
        allocator_SnapshotSourceScopeData_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d8ef {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_SnapshotSourceScopeData,
        __p: *mut SnapshotSourceScopeData,
        __n: usize,
    ) {
        allocator_SnapshotSourceScopeData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_59b6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_TracedReferenceWrapper_ptr,
        __p: *mut *mut TracedReferenceWrapper,
        __n: usize,
    ) {
        allocator_TracedReferenceWrapper_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_VariableDefinition {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_VariableDefinition, __p: *mut VariableDefinition, __n: usize) {
        allocator_VariableDefinition::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Chunk_c9432 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Chunk_ad100, __p: *mut Collector_i32_Chunk, __n: usize) {
        __Cr_allocator_Chunk_ad100::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0b82 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DirectHandleUnchecked_HeapNumber,
        __p: *mut DirectHandleUnchecked_HeapNumber,
        __n: usize,
    ) {
        allocator_DirectHandleUnchecked_HeapNumber::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c704 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_DirectHandleUnchecked_JSObject,
        __p: *mut DirectHandleUnchecked_JSObject,
        __n: usize,
    ) {
        allocator_DirectHandleUnchecked_JSObject::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FeedbackSlot {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FeedbackSlot, __p: *mut FeedbackSlot, __n: usize) {
        allocator_FeedbackSlot::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FlagAndName {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FlagAndName, __p: *mut FlagAndName, __n: usize) {
        allocator_FlagAndName::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Float32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Float32, __p: *mut Float32, __n: usize) {
        allocator_Float32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_FixedArray {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_FixedArray, __p: *mut Handle_FixedArray, __n: usize) {
        allocator_Handle_FixedArray::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_HeapNumber {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_HeapNumber, __p: *mut Handle_HeapNumber, __n: usize) {
        allocator_Handle_HeapNumber::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_JSArray, __p: *mut Handle_JSArray, __n: usize) {
        allocator_Handle_JSArray::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_Map {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_Map, __p: *mut Handle_Map, __n: usize) {
        allocator_Handle_Map::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Handle_String_ {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Handle_String_, __p: *mut Handle_String_, __n: usize) {
        allocator_Handle_String_::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_caf0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Handle_WasmExportedFunction,
        __p: *mut Handle_WasmExportedFunction,
        __n: usize,
    ) {
        allocator_Handle_WasmExportedFunction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cbb7 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_LocalUnchecked_FixedArray,
        __p: *mut LocalUnchecked_FixedArray,
        __n: usize,
    ) {
        allocator_LocalUnchecked_FixedArray::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3717 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_MicrotaskQueueTestConfig,
        __p: *mut MicrotaskQueueTestConfig,
        __n: usize,
    ) {
        allocator_MicrotaskQueueTestConfig::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ParkedThread_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ParkedThread_ptr, __p: *mut *mut ParkedThread, __n: usize) {
        allocator_ParkedThread_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PositionTableEntry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PositionTableEntry, __p: *mut PositionTableEntry, __n: usize) {
        allocator_PositionTableEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PropertyDetails {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PropertyDetails, __p: *mut PropertyDetails, __n: usize) {
        allocator_PropertyDetails::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Register {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Register, __p: *mut Register, __n: usize) {
        allocator_Register::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RunningThread_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RunningThread_ptr, __p: *mut *mut RunningThread, __n: usize) {
        allocator_RunningThread_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FunctionId {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FunctionId, __p: *mut Runtime_FunctionId, __n: usize) {
        allocator_FunctionId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Segment_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Segment_ptr, __p: *mut *mut Segment, __n: usize) {
        allocator_Segment_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SegmentBase {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SegmentBase, __p: *mut SegmentedTableBase_SegmentBase, __n: usize) {
        allocator_SegmentBase::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Simd128 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Simd128, __p: *mut Simd128, __n: usize) {
        allocator_Simd128::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Tagged_FixedArray {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Tagged_FixedArray, __p: *mut Tagged_FixedArray, __n: usize) {
        allocator_Tagged_FixedArray::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Value_c15c0 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_Value_e93dc, __p: *mut Token_Value, __n: usize) {
        __Cr_allocator_Value_e93dc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmCodePointer {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmCodePointer, __p: *mut WasmCodePointer, __n: usize) {
        allocator_WasmCodePointer::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_XMMRegister {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_XMMRegister, __p: *mut XMMRegister, __n: usize) {
        allocator_XMMRegister::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ParameterType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ParameterType, __p: *mut ParameterType, __n: usize) {
        allocator_ParameterType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AllocatedOperand, __p: *mut AllocatedOperand, __n: usize) {
        allocator_AllocatedOperand::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ConstantOperand {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ConstantOperand, __p: *mut ConstantOperand, __n: usize) {
        allocator_ConstantOperand::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ElementAccess {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ElementAccess, __p: *mut ElementAccess, __n: usize) {
        allocator_ElementAccess::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FeedbackSource {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FeedbackSource, __p: *mut FeedbackSource, __n: usize) {
        allocator_FeedbackSource::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0e09 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_FrameStateDescriptor_ptr_ptr,
        __p: *mut *mut *mut FrameStateDescriptor,
        __n: usize,
    ) {
        allocator_FrameStateDescriptor_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_aade {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_FrameStateDescriptor_ptr,
        __p: *mut *mut FrameStateDescriptor,
        __n: usize,
    ) {
        allocator_FrameStateDescriptor_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Instruction_ptr_ptr, __p: *mut *mut *mut Instruction, __n: usize) {
        allocator_Instruction_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Instruction_ptr, __p: *mut *mut Instruction, __n: usize) {
        allocator_Instruction_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_InstructionOperand {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_InstructionOperand, __p: *mut InstructionOperand, __n: usize) {
        allocator_InstructionOperand::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BlockCompletion {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_BlockCompletion,
        __p: *mut InstructionSequenceTest_BlockCompletion,
        __n: usize,
    ) {
        allocator_BlockCompletion::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_LoopData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_LoopData, __p: *mut InstructionSequenceTest_LoopData, __n: usize) {
        allocator_LoopData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PersistentMap_i32_i32, __p: *mut PersistentMap_i32_i32, __n: usize) {
        allocator_PersistentMap_i32_i32::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WriteBarrierKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WriteBarrierKind, __p: *mut WriteBarrierKind, __n: usize) {
        allocator_WriteBarrierKind::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_SharedOperator_196dc {
    #[inline]
    pub unsafe fn deallocate(__a: *mut __Cr_allocator_SharedOperator_e1a16, __p: *mut SharedOperator, __n: usize) {
        __Cr_allocator_SharedOperator_e1a16::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_SharedOperator_c2041 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_SharedOperator_da978,
        __p: *mut crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
        __n: usize,
    ) {
        __Cr_allocator_SharedOperator_da978::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_PureOperator {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_PureOperator, __p: *mut PureOperator, __n: usize) {
        allocator_PureOperator::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BinaryOperation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BinaryOperation, __p: *mut BinaryOperation, __n: usize) {
        allocator_BinaryOperation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3d68 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_LoadWithToInt64Extension,
        __p: *mut LoadWithToInt64Extension,
        __n: usize,
    ) {
        allocator_LoadWithToInt64Extension::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_MachInst2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_MachInst2, __p: *mut MachInst2, __n: usize) {
        allocator_MachInst2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_MemoryAccess {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_MemoryAccess, __p: *mut MemoryAccess, __n: usize) {
        allocator_MemoryAccess::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AddOrSub128 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AddOrSub128, __p: *mut AddOrSub128, __n: usize) {
        allocator_AddOrSub128::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ArchShuffle {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ArchShuffle, __p: *mut ArchShuffle, __n: usize) {
        allocator_ArchShuffle::deallocate(__a, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Block_ptr_aba34 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut __Cr_allocator_Block_ptr_8552e,
        __p: *mut *mut crate::src::compiler::turboshaft::graph::Block,
        __n: usize,
    ) {
        __Cr_allocator_Block_ptr_8552e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BoundedLoop {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BoundedLoop, __p: *mut BoundedLoop, __n: usize) {
        allocator_BoundedLoop::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BoundedPartialLoop {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BoundedPartialLoop, __p: *mut BoundedPartialLoop, __n: usize) {
        allocator_BoundedPartialLoop::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Float32Type {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Float32Type, __p: *mut Float32Type, __n: usize) {
        allocator_Float32Type::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Float64Type {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Float64Type, __p: *mut Float64Type, __n: usize) {
        allocator_Float64Type::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OverflowBinopOp {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_OverflowBinopOp, __p: *mut OverflowBinopOp, __n: usize) {
        allocator_OverflowBinopOp::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ShuffleWithZeroInput {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ShuffleWithZeroInput, __p: *mut ShuffleWithZeroInput, __n: usize) {
        allocator_ShuffleWithZeroInput::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SwizzleConstants {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SwizzleConstants, __p: *mut SwizzleConstants, __n: usize) {
        allocator_SwizzleConstants::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Word32Type {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Word32Type, __p: *mut Word32Type, __n: usize) {
        allocator_Word32Type::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Word64Type {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Word64Type, __p: *mut Word64Type, __n: usize) {
        allocator_Word64Type::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RegisterTransfer {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_RegisterTransfer,
        __p: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
        __n: usize,
    ) {
        allocator_RegisterTransfer::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GoldenCase {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GoldenCase, __p: *mut GoldenCase, __n: usize) {
        allocator_GoldenCase::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TestCaseData {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TestCaseData, __p: *mut TestCaseData, __n: usize) {
        allocator_TestCaseData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StackEntry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_StackEntry, __p: *mut HAMT_i32_i32_Iterator__StackEntry, __n: usize) {
        allocator_StackEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Flag {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Flag, __p: *mut Flag, __n: usize) {
        allocator_Flag::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Node_ptr, __p: *mut *mut Node, __n: usize) {
        allocator_Node_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_InternalFieldData_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_InternalFieldData_ptr, __p: *mut *mut InternalFieldData, __n: usize) {
        allocator_InternalFieldData_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_OneByteResource_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_OneByteResource_ptr, __p: *mut *mut OneByteResource, __n: usize) {
        allocator_OneByteResource_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TwoByteResource_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TwoByteResource_ptr, __p: *mut *mut TwoByteResource, __n: usize) {
        allocator_TwoByteResource_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_TorqueMessage_ref_TorqueMessage_ptr_u_bac8e(
        __a: *mut allocator_TorqueMessage,
        __p: *mut TorqueMessage,
        __n: usize,
    ) {
        allocator_TorqueMessage::__Cr_deallocate_TorqueMessage_ptr_usize_f2ff4(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BreakPoint {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BreakPoint, __p: *mut BreakHandler_BreakPoint, __n: usize) {
        allocator_BreakPoint::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BreakpointValues {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_BreakpointValues,
        __p: *mut CollectValuesBreakHandler_BreakpointValues,
        __n: usize,
    ) {
        allocator_BreakpointValues::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DebugSideTableEntry, __p: *mut DebugSideTableEntry, __n: usize) {
        allocator_DebugSideTableEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_AddressType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_AddressType, __p: *mut AddressType, __n: usize) {
        allocator_AddressType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_CompileType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_CompileType, __p: *mut CompileType, __n: usize) {
        allocator_CompileType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FuzzBinopOp {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FuzzBinopOp, __p: *mut FuzzBinopOp, __n: usize) {
        allocator_FuzzBinopOp::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FuzzExtMulPairwiseTree, __p: *mut FuzzExtMulPairwiseTree, __n: usize) {
        allocator_FuzzExtMulPairwiseTree::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenericKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GenericKind, __p: *mut GenericKind, __n: usize) {
        allocator_GenericKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Nullability {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Nullability, __p: *mut Nullability, __n: usize) {
        allocator_Nullability::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TrapHandlerStyle {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TrapHandlerStyle, __p: *mut TrapHandlerStyle, __n: usize) {
        allocator_TrapHandlerStyle::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmCodeRange {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmCodeRange, __p: *mut WasmCodeRange, __n: usize) {
        allocator_WasmCodeRange::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmOpcode {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmOpcode, __p: *mut WasmOpcode, __n: usize) {
        allocator_WasmOpcode::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmValue {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmValue, __p: *mut WasmValue, __n: usize) {
        allocator_WasmValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ArrayType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ArrayType, __p: *mut ArrayType, __n: usize) {
        allocator_ArrayType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FieldType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FieldType, __p: *mut FieldType, __n: usize) {
        allocator_FieldType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_FunctionType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_FunctionType, __p: *mut FunctionType, __n: usize) {
        allocator_FunctionType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Module {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Module, __p: *mut Module, __n: usize) {
        allocator_Module::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_NumType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_NumType, __p: *mut NumType, __n: usize) {
        allocator_NumType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RecursionGroup {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RecursionGroup, __p: *mut RecursionGroup, __n: usize) {
        allocator_RecursionGroup::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RefType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RefType, __p: *mut RefType, __n: usize) {
        allocator_RefType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StructType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_StructType, __p: *mut StructType, __n: usize) {
        allocator_StructType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SubType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SubType, __p: *mut SubType, __n: usize) {
        allocator_SubType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ValType {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ValType, __p: *mut ValType, __n: usize) {
        allocator_ValType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmModuleCompiled {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmModuleCompiled, __p: *mut WasmModuleCompiled, __n: usize) {
        allocator_WasmModuleCompiled::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmModuleDecoded {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmModuleDecoded, __p: *mut WasmModuleDecoded, __n: usize) {
        allocator_WasmModuleDecoded::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_WasmModuleInstantiated, __p: *mut WasmModuleInstantiated, __n: usize) {
        allocator_WasmModuleInstantiated::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_442b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator___list_node_i32_void_ptr,
        __p: *mut __list_node_i32_void_ptr,
        __n: usize,
    ) {
        RecyclingZoneAllocator___list_node_i32_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b004 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
        __p: *mut __tree_node_i32_void_ptr,
        __n: usize,
    ) {
        RecyclingZoneAllocator___tree_node_i32_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4d20 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
        __p: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cd1c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60,
        __p: *mut SnapshotTable_bool_KeyData_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_afc60::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_aa98 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
        __p: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c2ff {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
        __p: *mut SnapshotTable_i32_Data_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_c6dd6::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6fa0 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d,
        __p: *mut *mut SnapshotTable_i32_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4450 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
        __p: *mut SnapshotTable_i32_SnapshotData,
        __n: usize,
    ) {
        internal_RecyclingZoneAllocator_SnapshotData_c3ea9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9dc6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_d769,
        __p: *mut *mut SnapshotTableEntry_bool_KeyData,
        __n: usize,
    ) {
        RecyclingZoneAllocator_d769::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e613 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
        __p: *mut SnapshotTableEntry_bool_KeyData,
        __n: usize,
    ) {
        RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c018 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
        __p: *mut *mut SnapshotTableEntry_i32_Data,
        __n: usize,
    ) {
        RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_bf4c {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
        __p: *mut SnapshotTableEntry_i32_Data,
        __n: usize,
    ) {
        RecyclingZoneAllocator_SnapshotTableEntry_i32_Data::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_440b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_ef76,
        __p: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __n: usize,
    ) {
        RecyclingZoneAllocator_ef76::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_5345 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
        __p: *mut SnapshotTableEntry_i32_NoKeyData,
        __n: usize,
    ) {
        RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_StrongRootAllocator_Wrapped {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut internal_StrongRootAllocator_Wrapped_5e260,
        __p: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
        __n: usize,
    ) {
        __Cr_allocator_Wrapped_b1da8::deallocate(__a as *mut __Cr_allocator_Wrapped_b1da8, __p, __n);
    }
}

impl allocator_traits_056b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut StrongRootAllocator___list_node_usize_void_ptr,
        __p: *mut __list_node_usize_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_usize_void_ptr::deallocate(__a as *mut allocator___list_node_usize_void_ptr, __p, __n);
    }
}

impl allocator_traits_eeed {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut StrongRootAllocator___tree_node_usize_void_ptr,
        __p: *mut __tree_node_usize_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_usize_void_ptr::deallocate(__a as *mut allocator___tree_node_usize_void_ptr, __p, __n);
    }
}

impl __Cr_allocator_traits_allocator_Chunk_e572a {
    #[inline]
    pub unsafe fn construct_Chunk_Chunk_0(
        p1: __Cr_allocator_Chunk_773b5,
        __p: *mut ChunkSource_Chunk,
        __args: ChunkSource_Chunk,
    ) {
        __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_1647a(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_2406f {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_9a196,
        __p: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
        __args: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_3e758(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_22b2f {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_c4585,
        __p: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
        __args: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_8c229(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_f22b6 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_20cc3,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ef608(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_5fd26 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_487b5,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c81e1(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_34722 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_8a9e9,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad254(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_aeb85 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_90fbc,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c51a9(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_e81a1 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_abe67,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_4dbb7(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_88cc5 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_fea2d,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_ad1e6(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_cc5df {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_81981,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_17822(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_c3131 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_e9ee4,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_201ad(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_649e7 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_790e4,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_48b81(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_7be8f {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_d9188,
        __p: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        __args: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_46c18(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_3cb38 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_fb430,
        __p: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_7b663(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Lambda_f72e0 {
    #[inline]
    pub unsafe fn construct_Lambda_Lambda_0(
        p1: __Cr_allocator_Lambda_fa120,
        __p: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        __args: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) {
        __Cr___construct_at_Lambda_Lambda_Lambda_ptr_Lambda_ptr_Lambda_ref_42_c6965(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Value_3ba48 {
    #[inline]
    pub unsafe fn construct_Value_Value_0(p1: __Cr_allocator_Value_56af6, __p: *mut Value, __args: *mut Value) {
        __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_66b1b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Value_Value_ref_0(p1: __Cr_allocator_Value_56af6, __p: *mut Value, __args: *const Value) {
        __construct_at_Value_Value_ref_Value_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn construct_LastEdgeAndCounter_0(
        p1: allocator_LastEdgeAndCounter,
        __p: *mut RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter,
    ) {
        __construct_at_7322(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_02173 {
    #[inline]
    pub unsafe fn construct_TestCase_TestCase_ref_0(
        p1: __Cr_allocator_TestCase_f53b5,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_96ad(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_768a2 {
    #[inline]
    pub unsafe fn construct_TestCase_TestCase_ref_0(
        p1: __Cr_allocator_TestCase_db987,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_87c3(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_a5565 {
    #[inline]
    pub unsafe fn construct_TestCase_TestCase_ref_0(
        p1: __Cr_allocator_TestCase_207b2,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_caad(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_b58d1 {
    #[inline]
    pub unsafe fn construct_TestCase_TestCase_ref_0(
        p1: __Cr_allocator_TestCase_d66e8,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
        __args: *const EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __construct_at_TestCase_b07d(__p, __args);
    }
}

impl allocator_traits_allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn construct_AnyInvocable_fn_a905(
        p1: allocator_AnyInvocable_fn,
        __p: *mut absl_AnyInvocable_fn_1c00c,
        __args: *mut absl_AnyInvocable_fn_1c00c,
    ) {
        __construct_at_AnyInvocable_fn_d2d6(__p, __args);
    }
}

impl allocator_traits_allocator_i8_ptr {
    #[inline]
    pub unsafe fn construct_i8_ptr_0(p1: allocator_i8_ptr, __p: *mut *mut i8) { __construct_at_i8_ptr_i8_ptr_ptr(__p); }
}

impl crate::lib::__memory::allocator_traits::allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn construct_i8_u8_ref_0(p1: crate::lib::__memory::allocator::allocator_i8, __p: *mut i8, __args: u8) {
        __construct_at_i8_u8_ref_i8_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_const_string_ptr {
    #[inline]
    pub unsafe fn construct_const_string_ptr_9d02(
        p1: allocator_const_string_ptr,
        __p: *mut *const string,
        __args: *const string,
    ) {
        __construct_at_const_string_ptr_fec5(__p, __args);
    }
}

impl allocator_traits_e15f {
    #[inline]
    pub unsafe fn construct_be20(
        p1: allocator_504b,
        __p: *mut *const MatcherDescriberInterface,
        __args: *const MatcherDescriberInterface,
    ) {
        __construct_at_58d6(__p, __args);
    }
}

impl allocator_traits_allocator_const_TestInfo_ptr {
    #[inline]
    pub unsafe fn construct_07f2(p1: allocator_const_TestInfo_ptr, __p: *mut *const TestInfo, __args: *const TestInfo) {
        __construct_at_4e06(__p, __args);
    }
}

impl allocator_traits_1065 {
    #[inline]
    pub unsafe fn construct_1d87(
        p1: allocator_894b,
        __p: *mut *const SnapshotSourceScopeData,
        __args: *const SnapshotSourceScopeData,
    ) {
        __construct_at_c0e5(__p, __args);
    }
}

impl allocator_traits_30c9 {
    #[inline]
    pub unsafe fn construct_0e6a(
        p1: allocator_const_HeapGraphEdge_ptr,
        __p: *mut *const HeapGraphEdge,
        __args: *const HeapGraphEdge,
    ) {
        __construct_at_a298(__p, __args);
    }
}

impl allocator_traits_allocator_const_Operator_ptr {
    #[inline]
    pub unsafe fn construct_146c(p1: allocator_const_Operator_ptr, __p: *mut *const Operator, __args: *const Operator) {
        __construct_at_64e1(__p, __args);
    }
}

impl allocator_traits_allocator_const_SubType_ptr {
    #[inline]
    pub unsafe fn construct_aecb(p1: allocator_const_SubType_ptr, __p: *mut *const SubType, __args: *const SubType) {
        __construct_at_0d4c(__p, __args);
    }
}

impl allocator_traits_allocator_const_void_ptr {
    #[inline]
    pub unsafe fn construct_const_void_ptr_const_void_ptr_0(
        p1: allocator_const_void_ptr,
        __p: *mut *const rt::c_void,
        __args: *const rt::c_void,
    ) {
        __construct_at_const_void_ptr_4902(__p, __args);
    }
}

impl allocator_traits_allocator_Block {
    #[inline]
    pub unsafe fn construct_Block_Block_0(p1: allocator_Block, __p: *mut Block, __args: *mut Block) {
        __construct_at_Block_Block_Block_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Block_usize_0(p1: allocator_Block, __p: *mut Block, __args: usize) {
        __construct_at_Block_usize_Block_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Allocation {
    #[inline]
    pub unsafe fn construct_Allocation_Allocation_0(
        p1: allocator_Allocation,
        __p: *mut TestAllocationSampler_Allocation,
        __args: TestAllocationSampler_Allocation,
    ) {
        __construct_at_Allocation_7a06(__p, __args);
    }
}

impl allocator_traits_d598 {
    #[inline]
    pub unsafe fn construct_97c9(p1: allocator_375c, __p: *mut BasicCrossThreadPersistent_GCed_69a7) {
        __construct_at_bf46(__p);
    }

    #[inline]
    pub unsafe fn construct_1b09(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent_GCed_69a7,
        __args: *const BasicCrossThreadPersistent_GCed_69a7,
    ) {
        __construct_at_2f12(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d289(
        p1: allocator_375c,
        __p: *mut BasicCrossThreadPersistent_GCed_69a7,
        __args: *mut BasicCrossThreadPersistent_GCed_69a7,
    ) {
        __construct_at_4397(__p, __args);
    }
}

impl allocator_traits_ec2e {
    #[inline]
    pub unsafe fn construct_af05(p1: allocator_3db1, __p: *mut BasicCrossThreadPersistent_GCed_e4e9) {
        __construct_at_43e2(__p);
    }

    #[inline]
    pub unsafe fn construct_a560(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent_GCed_e4e9,
        __args: *const BasicCrossThreadPersistent_GCed_e4e9,
    ) {
        __construct_at_3ecc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e732(
        p1: allocator_3db1,
        __p: *mut BasicCrossThreadPersistent_GCed_e4e9,
        __args: *mut BasicCrossThreadPersistent_GCed_e4e9,
    ) {
        __construct_at_3955(__p, __args);
    }
}

impl allocator_traits_a6a0 {
    #[inline]
    pub unsafe fn construct_e523(
        p1: allocator_cf8a,
        __p: *mut BasicMember_GCed_50b4,
        __args: *mut BasicMember_GCed_50b4,
    ) {
        __construct_at_4683(__p, __args);
    }
}

impl allocator_traits_911e {
    #[inline]
    pub unsafe fn construct_0642(
        p1: allocator_ce71,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) {
        __construct_at_9150(__p);
    }

    #[inline]
    pub unsafe fn construct_5aa8(
        p1: allocator_ce71,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        __args: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) {
        __construct_at_21bf(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_628d(
        p1: allocator_ce71,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        __args: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) {
        __construct_at_7931(__p, __args);
    }
}

impl allocator_traits_9ff2 {
    #[inline]
    pub unsafe fn construct_9234(
        p1: allocator_75ea,
        __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) {
        __construct_at_e73a(__p);
    }

    #[inline]
    pub unsafe fn construct_9810(
        p1: allocator_75ea,
        __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        __args: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) {
        __construct_at_cae4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e9b2(
        p1: allocator_75ea,
        __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        __args: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) {
        __construct_at_b07e(__p, __args);
    }
}

impl allocator_traits_8099 {
    #[inline]
    pub unsafe fn construct_440d(p1: allocator_e21a, __p: *mut BasicPersistent_GCed_131072_161b) {
        __construct_at_1cd6(__p);
    }
}

impl allocator_traits_d8e0 {
    #[inline]
    pub unsafe fn construct_f9de(
        p1: allocator_8671,
        __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
        __args: *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
    ) {
        __construct_at_8ca2(__p, __args);
    }
}

impl allocator_traits_03d6 {
    #[inline]
    pub unsafe fn construct_26f2(p1: allocator_9b88, __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy) {
        __construct_at_71a5(__p);
    }
}

impl allocator_traits_d740 {
    #[inline]
    pub unsafe fn construct_c79f(
        p1: allocator_77ff,
        __p: *mut BasicPersistent_EphemeronKey_9f7d,
        __args: *mut BasicPersistent_EphemeronKey_9f7d,
    ) {
        __construct_at_b0d0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b804(
        p1: allocator_77ff,
        __p: *mut BasicPersistent_EphemeronKey_9f7d,
        __args: *mut EphemeronKey,
    ) {
        __construct_at_f5a0(__p, __args);
    }
}

impl allocator_traits_allocator_TestPlatform {
    #[inline]
    pub unsafe fn construct_TestPlatform_e2fe(
        p1: allocator_TestPlatform,
        __p: *mut TestPlatform,
        __args: *mut unique_ptr_DelegatingTracingController,
    ) {
        __construct_at_TestPlatform_3ba7(__p, __args);
    }
}

impl allocator_traits_allocator_CopyableAny {
    #[inline]
    pub unsafe fn construct_CopyableAny_CopyableAny_ref_0(
        p1: allocator_CopyableAny,
        __p: *mut CopyableAny,
        __args: *const CopyableAny,
    ) {
        __construct_at_CopyableAny_714f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_CopyableAny_CopyableAny_0(
        p1: allocator_CopyableAny,
        __p: *mut CopyableAny,
        __args: *mut CopyableAny,
    ) {
        __construct_at_CopyableAny_5543(__p, __args);
    }
}

impl allocator_traits_allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn construct_b5e4(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry_string,
        __args: *const DictionaryEntry_string,
    ) {
        __construct_at_75fe(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f609(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry_string,
        __args: *mut DictionaryEntry_string,
    ) {
        __construct_at_468a(__p, __args);
    }
}

impl allocator_traits_08d8 {
    #[inline]
    pub unsafe fn construct_3603(
        p1: allocator_DictionaryEntry_vector_i32,
        __p: *mut DictionaryEntry_vector_i32,
        __args: *const DictionaryEntry_vector_i32,
    ) {
        __construct_at_c5ab(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9287(
        p1: allocator_DictionaryEntry_vector_i32,
        __p: *mut DictionaryEntry_vector_i32,
        __args: *mut DictionaryEntry_vector_i32,
    ) {
        __construct_at_22b6(__p, __args);
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn construct_371e(
        p1: allocator_DictionaryEntry_vector_u8,
        __p: *mut DictionaryEntry_vector_u8,
        __args: *const DictionaryEntry_vector_u8,
    ) {
        __construct_at_b1fe(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_bd93(
        p1: allocator_DictionaryEntry_vector_u8,
        __p: *mut DictionaryEntry_vector_u8,
        __args: *mut DictionaryEntry_vector_u8,
    ) {
        __construct_at_6e8d(__p, __args);
    }
}

impl allocator_traits_f0ef {
    #[inline]
    pub unsafe fn construct_6f91(
        p1: allocator_DictionaryEntry_vector_u16,
        __p: *mut DictionaryEntry_vector_u16,
        __args: *const DictionaryEntry_vector_u16,
    ) {
        __construct_at_db42(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2d7e(
        p1: allocator_DictionaryEntry_vector_u16,
        __p: *mut DictionaryEntry_vector_u16,
        __args: *mut DictionaryEntry_vector_u16,
    ) {
        __construct_at_be2e(__p, __args);
    }
}

impl allocator_traits_d9bd {
    #[inline]
    pub unsafe fn construct_c677(
        p1: allocator_ElementOfImplCorpusType,
        __p: *mut ElementOfImplCorpusType,
        __args: ElementOfImplCorpusType,
    ) {
        __construct_at_ce0a(__p, __args);
    }
}

impl allocator_traits_allocator_FilePathAndData {
    #[inline]
    pub unsafe fn construct_FilePathAndData_50db(
        p1: allocator_FilePathAndData,
        __p: *mut FilePathAndData,
        __args: *mut FilePathAndData,
    ) {
        __construct_at_FilePathAndData_6868(__p, __args);
    }
}

impl allocator_traits_allocator_FuzzTest_ptr {
    #[inline]
    pub unsafe fn construct_FuzzTest_ptr_FuzzTest_ptr_ref_0(
        p1: allocator_FuzzTest_ptr,
        __p: *mut *mut FuzzTest,
        __args: *mut FuzzTest,
    ) {
        __construct_at_FuzzTest_ptr_5ac3(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_FuzzTest_ptr_FuzzTest_ptr_0(
        p1: allocator_FuzzTest_ptr,
        __p: *mut *mut FuzzTest,
        __args: *mut FuzzTest,
    ) {
        __construct_at_FuzzTest_ptr_8915(__p, __args);
    }
}

impl allocator_traits_allocator_FuzzTest {
    #[inline]
    pub unsafe fn construct_FuzzTest_de01(
        p1: allocator_FuzzTest,
        __p: *mut FuzzTest,
        __args: *mut BasicTestInfo,
        __args_4: *mut absl_AnyInvocable_fn_ec2af,
    ) {
        __construct_at_FuzzTest_48ef(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Input_ptr {
    #[inline]
    pub unsafe fn construct_Input_ptr_Input_ptr_ref_0(
        p1: allocator_Input_ptr,
        __p: *mut *mut FuzzTestFuzzerImpl_Input,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) {
        __construct_at_Input_ptr_eee6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Input_ptr_Input_ptr_0(
        p1: allocator_Input_ptr,
        __p: *mut *mut FuzzTestFuzzerImpl_Input,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) {
        __construct_at_Input_ptr_7ed6(__p, __args);
    }
}

impl allocator_traits_allocator_Input {
    #[inline]
    pub unsafe fn construct_Input_Input_0(
        p1: allocator_Input,
        __p: *mut FuzzTestFuzzerImpl_Input,
        __args: *mut FuzzTestFuzzerImpl_Input,
    ) {
        __construct_at_Input_Input_Input_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Edge {
    #[inline]
    pub unsafe fn __Cr_construct_Edge_Edge_ref_0_allocator_Edge_ref_Edge_ptr_Edge_ref_361_37a6b(
        p1: allocator_Edge,
        __p: *mut RegexpDFA_Edge,
        __args: RegexpDFA_Edge,
    ) {
        __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_8b48c(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Edge_Edge_ref_0_allocator_Edge_ref_Edge_ptr_Edge_ref_361_dba6a(
        p1: allocator_Edge,
        __p: *mut RegexpDFA_Edge,
        __args: RegexpDFA_Edge,
    ) {
        __Cr___construct_at_Edge_Edge_ref_Edge_ptr_Edge_ptr_Edge_ref_42_c2df3(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Edge_Edge_0(p1: allocator_Edge, __p: *mut RegexpDFA_Edge, __args: RegexpDFA_Edge) {
        __construct_at_Edge_Edge_Edge_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_StateTransition {
    #[inline]
    pub unsafe fn construct_StateTransition_1593(
        p1: allocator_StateTransition,
        __p: *mut RegexpDFA_State_StateTransition,
        __args: *const RegexpDFA_State_StateTransition,
    ) {
        __construct_at_StateTransition_610e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_StateTransition_65ad(
        p1: allocator_StateTransition,
        __p: *mut RegexpDFA_State_StateTransition,
        __args: *mut RegexpDFA_State_StateTransition,
    ) {
        __construct_at_StateTransition_b91a(__p, __args);
    }
}

impl allocator_traits_allocator_State {
    #[inline]
    pub unsafe fn construct_State_0(p1: __Cr_allocator_State_8f3d0, __p: *mut RegexpDFA_State) {
        __construct_at_State_State_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_State_State_ref_0(
        p1: __Cr_allocator_State_8f3d0,
        __p: *mut RegexpDFA_State,
        __args: *const RegexpDFA_State,
    ) {
        __construct_at_State_State_ref_State_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_State_State_0(
        p1: __Cr_allocator_State_8f3d0,
        __p: *mut RegexpDFA_State,
        __args: *mut RegexpDFA_State,
    ) {
        __construct_at_State_State_State_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_ASTNode_ptr {
    #[inline]
    pub unsafe fn construct_ASTNode_ptr_ASTNode_ptr_0(
        p1: allocator_ASTNode_ptr,
        __p: *mut *mut ASTNode,
        __args: *mut ASTNode,
    ) {
        __construct_at_ASTNode_ptr_b4dd(__p, __args);
    }
}

impl allocator_traits_allocator_ASTNode {
    #[inline]
    pub unsafe fn construct_ASTNode_ASTNode_ref_0(p1: allocator_ASTNode, __p: *mut ASTNode, __args: *const ASTNode) {
        __construct_at_ASTNode_ASTNode_ref_ASTNode_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ASTNode_ASTNode_0(p1: allocator_ASTNode, __p: *mut ASTNode, __args: *mut ASTNode) {
        __construct_at_ASTNode_ASTNode_ASTNode_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_IRObject {
    #[inline]
    pub unsafe fn construct_IRObject_0(p1: allocator_IRObject, __p: *mut IRObject) {
        __construct_at_IRObject_IRObject_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_09b2e(
        p1: allocator_IRObject,
        __p: *mut IRObject,
        __args: *const IRObject,
    ) {
        __construct_at_IRObject_3719(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_IRObject_IRObject_ref_0_allocator_IRObject_ref_IRObject_ptr_IRObject_re_c2f29(
        p1: allocator_IRObject,
        __p: *mut IRObject,
        __args: *mut IRObject,
    ) {
        __construct_at_IRObject_cad2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_IRObject_IRObject_0(p1: allocator_IRObject, __p: *mut IRObject, __args: *mut IRObject) {
        __construct_at_IRObject_IRObject_IRObject_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_i32 {
    #[inline]
    pub unsafe fn __Cr_construct_i32_u32_ref_0_allocator_i32_ref_i32_ptr_u32_ref_361_b2c97(
        p1: allocator_i32,
        __p: *mut i32,
        __args: u32,
    ) {
        __construct_at_i32_u32_ref_i32_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_State_ptr_ptr {
    #[inline]
    pub unsafe fn construct_State_ptr_ptr_1c1c(
        p1: allocator_State_ptr_ptr,
        __p: *mut *mut *mut DFA_State,
        __args: *mut *mut DFA_State,
    ) {
        __construct_at_State_ptr_ptr_da43(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_State_ptr_ptr_State_ptr_ptr_0(
        p1: allocator_State_ptr_ptr,
        __p: *mut *mut *mut DFA_State,
        __args: *mut *mut DFA_State,
    ) {
        __construct_at_State_ptr_ptr_e584(__p, __args);
    }
}

impl allocator_traits_allocator_State_ptr {
    #[inline]
    pub unsafe fn construct_State_ptr_State_ptr_0(
        p1: allocator_State_ptr,
        __p: *mut *mut DFA_State,
        __args: *mut DFA_State,
    ) {
        __construct_at_State_ptr_fe8a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_State_ptr_State_ptr_ref_0(
        p1: allocator_State_ptr,
        __p: *mut *mut DFA_State,
        __args: *mut DFA_State,
    ) {
        __construct_at_State_ptr_2f68(__p, __args);
    }
}

impl allocator_traits_allocator_Frame {
    #[inline]
    pub unsafe fn construct_Frame_Frame_0(p1: allocator_Frame, __p: *mut Frame, __args: *mut Frame) {
        __construct_at_Frame_Frame_Frame_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Frame_cadf(p1: allocator_Frame, __p: *mut Frame, __args: *mut *mut Regexp, __args_4: i32) {
        __construct_at_Frame_a8d9(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_InstCond {
    #[inline]
    pub unsafe fn construct_InstCond_0(p1: allocator_InstCond, __p: *mut InstCond) {
        __construct_at_InstCond_InstCond_ptr(__p);
    }
}

impl allocator_traits_allocator_Thread_ptr {
    #[inline]
    pub unsafe fn construct_Thread_ptr_Thread_ptr_ref_0(
        p1: allocator_Thread_ptr,
        __p: *mut *mut NFA_Thread,
        __args: *mut NFA_Thread,
    ) {
        __construct_at_Thread_ptr_6df7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Thread_ptr_Thread_ptr_0(
        p1: allocator_Thread_ptr,
        __p: *mut *mut NFA_Thread,
        __args: *mut NFA_Thread,
    ) {
        __construct_at_Thread_ptr_a19b(__p, __args);
    }
}

impl allocator_traits_allocator_Thread {
    #[inline]
    pub unsafe fn construct_Thread_0(p1: allocator_Thread, __p: *mut NFA_Thread) {
        __construct_at_Thread_Thread_ptr(__p);
    }
}

impl allocator_traits_allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn construct_Prefilter_ptr_0(p1: allocator_Prefilter_ptr, __p: *mut *mut Prefilter) {
        __construct_at_Prefilter_ptr_Prefilter_ptr_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_Prefilter_ptr_d39a(
        p1: allocator_Prefilter_ptr,
        __p: *mut *mut Prefilter,
        __args: *mut Prefilter,
    ) {
        __construct_at_Prefilter_ptr_986b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Prefilter_ptr_26f8(
        p1: allocator_Prefilter_ptr,
        __p: *mut *mut Prefilter,
        __args: *mut Prefilter,
    ) {
        __construct_at_Prefilter_ptr_2286(__p, __args);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn construct_Entry_0(p1: allocator_Entry, __p: *mut PrefilterTree_Entry) {
        __construct_at_Entry_Entry_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_Entry_Entry_0(
        p1: allocator_Entry,
        __p: *mut PrefilterTree_Entry,
        __args: *mut PrefilterTree_Entry,
    ) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Inst {
    #[inline]
    pub unsafe fn construct_Inst_0(p1: allocator_Inst, __p: *mut Prog_Inst) { __construct_at_Inst_Inst_ptr(__p); }
}

impl allocator_traits_allocator_RE2_ptr {
    #[inline]
    pub unsafe fn construct_RE2_ptr_RE2_ptr_ref_0(p1: allocator_RE2_ptr, __p: *mut *mut RE2, __args: *mut RE2) {
        __construct_at_RE2_ptr_RE2_ptr_ref_RE2_ptr_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Regexp_ptr {
    #[inline]
    pub unsafe fn construct_Regexp_ptr_0(p1: allocator_Regexp_ptr, __p: *mut *mut Regexp) {
        __construct_at_Regexp_ptr_Regexp_ptr_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_Regexp_ptr_Regexp_ptr_ref_0(
        p1: allocator_Regexp_ptr,
        __p: *mut *mut Regexp,
        __args: *mut Regexp,
    ) {
        __construct_at_Regexp_ptr_c291(__p, __args);
    }
}

impl allocator_traits_allocator_RuneRange {
    #[inline]
    pub unsafe fn construct_RuneRange_RuneRange_0(p1: allocator_RuneRange, __p: *mut RuneRange, __args: RuneRange) {
        __construct_at_RuneRange_3159(__p, __args);
    }
}

impl allocator_traits_allocator_Splice {
    #[inline]
    pub unsafe fn construct_Splice_7533(
        p1: allocator_Splice,
        __p: *mut Splice,
        __args: *mut Regexp,
        __args_4: *mut *mut Regexp,
        __args_5: i32,
    ) {
        __construct_at_Splice_d7b1(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_WalkState_bool_ptr {
    #[inline]
    pub unsafe fn construct_ff30(
        p1: allocator_WalkState_bool_ptr,
        __p: *mut *mut WalkState_bool,
        __args: *mut WalkState_bool,
    ) {
        __construct_at_9dde(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_cd69(
        p1: allocator_WalkState_bool_ptr,
        __p: *mut *mut WalkState_bool,
        __args: *mut WalkState_bool,
    ) {
        __construct_at_c03d(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn construct_WalkState_bool_WalkState_bool_0(
        p1: allocator_WalkState_bool,
        __p: *mut WalkState_bool,
        __args: *mut WalkState_bool,
    ) {
        __construct_at_WalkState_bool_494b(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_i32_ptr {
    #[inline]
    pub unsafe fn construct_5cbe(
        p1: allocator_WalkState_i32_ptr,
        __p: *mut *mut WalkState_i32,
        __args: *mut WalkState_i32,
    ) {
        __construct_at_38c8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_bb0a(
        p1: allocator_WalkState_i32_ptr,
        __p: *mut *mut WalkState_i32,
        __args: *mut WalkState_i32,
    ) {
        __construct_at_d16b(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn construct_WalkState_i32_WalkState_i32_0(
        p1: allocator_WalkState_i32,
        __p: *mut WalkState_i32,
        __args: *mut WalkState_i32,
    ) {
        __construct_at_WalkState_i32_b48c(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_Frag_ptr {
    #[inline]
    pub unsafe fn construct_3561(
        p1: allocator_WalkState_Frag_ptr,
        __p: *mut *mut WalkState_Frag,
        __args: *mut WalkState_Frag,
    ) {
        __construct_at_f4e0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d05c(
        p1: allocator_WalkState_Frag_ptr,
        __p: *mut *mut WalkState_Frag,
        __args: *mut WalkState_Frag,
    ) {
        __construct_at_8577(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn construct_WalkState_Frag_WalkState_Frag_0(
        p1: allocator_WalkState_Frag,
        __p: *mut WalkState_Frag,
        __args: *mut WalkState_Frag,
    ) {
        __construct_at_WalkState_Frag_c849(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr_ptr {
    #[inline]
    pub unsafe fn construct_91ac(
        p1: allocator_WalkState_Info_ptr_ptr,
        __p: *mut *mut WalkState_Info_ptr,
        __args: *mut WalkState_Info_ptr,
    ) {
        __construct_at_e1f4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6832(
        p1: allocator_WalkState_Info_ptr_ptr,
        __p: *mut *mut WalkState_Info_ptr,
        __args: *mut WalkState_Info_ptr,
    ) {
        __construct_at_0a1a(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn construct_a6de(
        p1: allocator_WalkState_Info_ptr,
        __p: *mut WalkState_Info_ptr,
        __args: *mut WalkState_Info_ptr,
    ) {
        __construct_at_30dc(__p, __args);
    }
}

impl allocator_traits_9094 {
    #[inline]
    pub unsafe fn construct_2615(
        p1: allocator_WalkState_Regexp_ptr_ptr,
        __p: *mut *mut WalkState_Regexp_ptr,
        __args: *mut WalkState_Regexp_ptr,
    ) {
        __construct_at_d9fd(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8310(
        p1: allocator_WalkState_Regexp_ptr_ptr,
        __p: *mut *mut WalkState_Regexp_ptr,
        __args: *mut WalkState_Regexp_ptr,
    ) {
        __construct_at_62f5(__p, __args);
    }
}

impl allocator_traits_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn construct_f843(
        p1: allocator_WalkState_Regexp_ptr,
        __p: *mut WalkState_Regexp_ptr,
        __args: *mut WalkState_Regexp_ptr,
    ) {
        __construct_at_4e5d(__p, __args);
    }
}

impl allocator_traits_allocator_i16 {
    #[inline]
    pub unsafe fn construct_i16_i16_0(p1: allocator_i16, __p: *mut i16, __args: i16) {
        __construct_at_i16_i16_i16_ptr(__p, __args);
    }
}

impl allocator_traits_76c9 {
    #[inline]
    pub unsafe fn construct_const_i8_ptr_const_i8_ptr_0(p1: allocator_3ee4, __p: *mut *const i8, __args: *const i8) {
        __construct_at_const_i8_ptr_9d2f(__p, __args);
    }
}

impl allocator_traits_5448 {
    #[inline]
    pub unsafe fn construct_776f(p1: allocator_c995, __p: *mut *const HeapEntry, __args: *const HeapEntry) {
        __construct_at_c756(__p, __args);
    }
}

impl allocator_traits_12dc {
    #[inline]
    pub unsafe fn construct_b894(p1: allocator_9dfe, __p: *mut pair_const_i32_i32, __args: pair_const_i32_i32) {
        __construct_at_6590(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_49dd(p1: allocator_9dfe, __p: *mut pair_const_i32_i32, __args: pair_i32_i32) {
        __construct_at_c073(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d601(p1: allocator_9dfe, __p: *mut pair_const_i32_i32, __args: pair_const_i32_i32) {
        __construct_at_ec59(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4b66(p1: allocator_9dfe, __p: *mut pair_const_i32_i32, __args: pair_const_i32_i32) {
        __construct_at_3ca5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e6d1(p1: allocator_9dfe, __p: *mut pair_const_i32_i32, __args: pair_i32_i32) {
        __construct_at_06c5(__p, __args);
    }
}

impl allocator_traits_e2ee {
    #[inline]
    pub unsafe fn construct_4302(
        p1: allocator_ab4d,
        __p: *mut pair_const_i32_String16,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: tuple,
    ) {
        __construct_at_d43f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn construct_fde3(p1: allocator_a10f, __p: *mut pair_const_string_bool, __args: *mut pair_i8_ptr_bool) {
        __construct_at_2ba9(__p, __args);
    }
}

impl allocator_traits_2462 {
    #[inline]
    pub unsafe fn construct_d30b(
        p1: allocator_5c83,
        __p: *mut pair_const_string_i32,
        __args: *mut pair_const_string_i32,
    ) {
        __construct_at_9f1f(__p, __args);
    }
}

impl allocator_traits_e350 {
    #[inline]
    pub unsafe fn construct_39b6(
        p1: allocator_5354,
        __p: *mut pair_const_string_unique_ptr_Entry,
        __args: *const i8,
        __args_4: *mut *mut rt::c_void,
    ) {
        __construct_at_a708(__p, __args, __args_4);
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn construct_0c90(
        p1: allocator_9476,
        __p: *mut pair_const_string_usize,
        __args: *mut string,
        __args_4: *mut usize,
    ) {
        __construct_at_5f4e(__p, __args, __args_4);
    }
}

impl allocator_traits_0f2d {
    #[inline]
    pub unsafe fn construct_6408(
        p1: allocator_1011,
        __p: *mut pair_const_string_CachedKey,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_20e3(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_fb7d {
    #[inline]
    pub unsafe fn construct_b990(
        p1: allocator_1217,
        __p: *mut pair_const_u32_BranchHintMap,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_e6c8d,
        __args_5: tuple,
    ) {
        __construct_at_2294(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_5f42 {
    #[inline]
    pub unsafe fn construct_fc50(
        p1: allocator_9b15,
        __p: *mut pair_const_usize_string,
        __args: *mut pair_const_usize_string,
    ) {
        __construct_at_7bf8(__p, __args);
    }
}

impl allocator_traits_4135 {
    #[inline]
    pub unsafe fn construct_e919(
        p1: allocator_ac17,
        __p: *mut pair_const_Type_i32,
        __args: piecewise_construct_t,
        __args_4: tuple_Type_ref,
        __args_5: tuple,
    ) {
        __construct_at_b67a(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_395e {
    #[inline]
    pub unsafe fn construct_InlineCacheState_172f(
        p1: allocator_5241,
        __p: *mut InlineCacheState,
        __args: InlineCacheState,
    ) {
        __construct_at_InlineCacheState_5b61(__p, __args);
    }
}

impl allocator_traits_9ce5 {
    #[inline]
    pub unsafe fn construct_OpIndex_OpIndex_ref_0(
        p1: allocator___hash_node_OpIndex_void_ptr,
        __p: *mut OpIndex,
        __args: OpIndex,
    ) {
        __construct_at_OpIndex_OpIndex_ref_OpIndex_ptr(__p, __args);
    }
}

impl allocator_traits_81fa {
    #[inline]
    pub unsafe fn construct_NodeType_NodeType_ref_0(
        p1: allocator___hash_node_NodeType_void_ptr,
        __p: *mut NodeType,
        __args: NodeType,
    ) {
        __construct_at_NodeType_0905(__p, __args);
    }
}

impl allocator_traits_61b7 {
    #[inline]
    pub unsafe fn construct_a306(
        p1: allocator_bf54,
        __p: *mut *mut MockPlatform_MockJobHandle,
        __args: *mut MockPlatform_MockJobHandle,
    ) {
        __construct_at_d59a(__p, __args);
    }
}

impl allocator_traits_8100 {
    #[inline]
    pub unsafe fn construct_e1d6(
        p1: allocator_e69c,
        __p: *mut *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
        __args: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
    ) {
        __construct_at_4773(__p, __args);
    }
}

impl allocator_traits_85af {
    #[inline]
    pub unsafe fn construct_5833(p1: allocator_29d9, __p: *mut CanonicalTypeIndex, __args: CanonicalTypeIndex) {
        __construct_at_d3d9(__p, __args);
    }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn construct_CopyableAny_CopyableAny_ref_0(
        p1: allocator___list_node_CopyableAny_void_ptr,
        __p: *mut CopyableAny,
        __args: *const CopyableAny,
    ) {
        __construct_at_CopyableAny_714f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_CopyableAny_CopyableAny_0(
        p1: allocator___list_node_CopyableAny_void_ptr,
        __p: *mut CopyableAny,
        __args: *mut CopyableAny,
    ) {
        __construct_at_CopyableAny_5543(__p, __args);
    }
}

impl allocator_traits_5ed0 {
    #[inline]
    pub unsafe fn construct_d7d8(
        p1: allocator_dd0b,
        __p: *mut ElementOfImplCorpusType,
        __args: ElementOfImplCorpusType,
    ) {
        __construct_at_25eb(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4f1e(
        p1: allocator_dd0b,
        __p: *mut ElementOfImplCorpusType,
        __args: ElementOfImplCorpusType,
    ) {
        __construct_at_ce0a(__p, __args);
    }
}

impl allocator_traits_02c3 {
    #[inline]
    pub unsafe fn construct_i32_i32_ref_0(p1: allocator___list_node_i32_void_ptr, __p: *mut i32, __args: i32) {
        __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_i32_i32_0(p1: allocator___list_node_i32_void_ptr, __p: *mut i32, __args: i32) {
        __construct_at_i32_i32_i32_ptr(__p, __args);
    }
}

impl allocator_traits_ecc9 {
    #[inline]
    pub unsafe fn construct_db86(
        p1: allocator_5206,
        __p: *mut pair_unique_ptr_Task_TimeTicks,
        __args: *mut __Cr_unique_ptr_Task_abff1,
        __args_4: *mut TimeTicks,
    ) {
        __construct_at_6535(__p, __args, __args_4);
    }
}

impl allocator_traits_39c4 {
    #[inline]
    pub unsafe fn construct_tuple_i8_tuple_i8_ref_0(
        p1: allocator___list_node_tuple_i8_void_ptr,
        __p: *mut tuple_i8,
        __args: tuple_i8,
    ) {
        __construct_at_tuple_i8_df9b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_i8_tuple_i8_0(
        p1: allocator___list_node_tuple_i8_void_ptr,
        __p: *mut tuple_i8,
        __args: tuple_i8,
    ) {
        __construct_at_tuple_i8_tuple_i8_tuple_i8_ptr(__p, __args);
    }
}

impl allocator_traits_b894 {
    #[inline]
    pub unsafe fn construct_e98e(p1: allocator_2903, __p: *mut tuple_59c5, __args: *const tuple_59c5) {
        __construct_at_0d6e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c6f4(p1: allocator_2903, __p: *mut tuple_59c5, __args: *mut tuple_59c5) {
        __construct_at_66d8(__p, __args);
    }
}

impl allocator_traits_819a {
    #[inline]
    pub unsafe fn construct_220b(
        p1: allocator_6b8a,
        __p: *mut tuple_ElementOfImplCorpusType_u8,
        __args: tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_3e42(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c010(
        p1: allocator_6b8a,
        __p: *mut tuple_ElementOfImplCorpusType_u8,
        __args: tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_d948(__p, __args);
    }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn construct_eda5(p1: allocator_92fa, __p: *mut tuple_5bd2, __args: *const tuple_5bd2) {
        __construct_at_507a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ab6d(p1: allocator_92fa, __p: *mut tuple_5bd2, __args: *mut tuple_5bd2) {
        __construct_at_8e46(__p, __args);
    }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn construct_4f94(
        p1: allocator_bf8c,
        __p: *mut tuple_string_CopyableAny,
        __args: *const tuple_string_CopyableAny,
    ) {
        __construct_at_985a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_36b6(
        p1: allocator_bf8c,
        __p: *mut tuple_string_CopyableAny,
        __args: *mut tuple_string_CopyableAny,
    ) {
        __construct_at_df13(__p, __args);
    }
}

impl allocator_traits_a8cc {
    #[inline]
    pub unsafe fn construct_08f8(p1: allocator_822b, __p: *mut tuple_e895, __args: tuple_e895) {
        __construct_at_5053(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6ff1(p1: allocator_822b, __p: *mut tuple_e895, __args: tuple_e895) {
        __construct_at_fb67(__p, __args);
    }
}

impl allocator_traits_ed03 {
    #[inline]
    pub unsafe fn construct_ee38(p1: allocator_0b87, __p: *mut tuple_8365, __args: *const tuple_8365) {
        __construct_at_14e7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_04f3(p1: allocator_0b87, __p: *mut tuple_8365, __args: *mut tuple_8365) {
        __construct_at_7031(__p, __args);
    }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn construct_423a(p1: allocator_5221, __p: *mut tuple_d73d, __args: *const tuple_d73d) {
        __construct_at_dff1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_da17(p1: allocator_5221, __p: *mut tuple_d73d, __args: *mut tuple_d73d) {
        __construct_at_b755(__p, __args);
    }
}

impl allocator_traits_8600 {
    #[inline]
    pub unsafe fn construct_cac8(p1: allocator_6304, __p: *mut tuple_f893, __args: *const tuple_f893) {
        __construct_at_23af(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e808(p1: allocator_6304, __p: *mut tuple_f893, __args: *mut tuple_f893) {
        __construct_at_3684(__p, __args);
    }
}

impl allocator_traits_e009 {
    #[inline]
    pub unsafe fn construct_0f15(
        p1: allocator_2d38,
        __p: *mut tuple_u8_ElementOfImplCorpusType,
        __args: tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_2ad4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ac00(
        p1: allocator_2d38,
        __p: *mut tuple_u8_ElementOfImplCorpusType,
        __args: tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_5696(__p, __args);
    }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn construct_36dc(p1: allocator_514c, __p: *mut variant_37e9, __args: *const variant_37e9) {
        __construct_at_20c0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_413c(p1: allocator_514c, __p: *mut variant_37e9, __args: *mut variant_37e9) {
        __construct_at_5638(__p, __args);
    }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn construct_JumpTablePatcher_5ebc(
        p1: allocator_750f,
        __p: *mut JumpTablePatcher,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_4: usize,
        __args_5: i32,
        __args_6: usize,
        __args_7: usize,
        __args_8: *mut Mutex,
    ) {
        __construct_at_JumpTablePatcher_61f6(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn construct_JumpTableRunner_111c(
        p1: allocator_be29,
        __p: *mut JumpTableRunner,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_4: usize,
        __args_5: i32,
    ) {
        __construct_at_JumpTableRunner_38a2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn __Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_2aa4d(
        p1: allocator_8b79,
        __p: *mut ThreadWithNewIsolate,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_298,
    ) {
        __construct_at_ecf7(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_ThreadWithNewIsolate_Lambda_0_allocator_8b79_ref_ThreadWithNewIsolate_ptr_Lam_8bd42(
        p1: allocator_8b79,
        __p: *mut ThreadWithNewIsolate,
        __args: *mut WasmSharedEngineTest_RunThreadedTierUp_Test_TestBody_Lambda_308,
    ) {
        __construct_at_bd70(__p, __args);
    }
}

impl allocator_traits_2c66 {
    #[inline]
    pub unsafe fn construct_127a(p1: allocator_7a9c, __p: *mut *const CopyAssignable, __args: *const CopyAssignable) {
        __construct_at_d4e4(__p, __args);
    }
}

impl allocator_traits_d9f6 {
    #[inline]
    pub unsafe fn construct_3e99(p1: allocator_154b, __p: *mut *const MoveAssignable, __args: *const MoveAssignable) {
        __construct_at_4f46(__p, __args);
    }
}

impl allocator_traits_1ab6 {
    #[inline]
    pub unsafe fn construct_d9d0(p1: allocator_0d14, __p: *mut *const NotAssignable, __args: *const NotAssignable) {
        __construct_at_c8f6(__p, __args);
    }
}

impl allocator_traits_4f89 {
    #[inline]
    pub unsafe fn construct_BasePage_ptr_BasePage_ptr_ref_0(
        p1: allocator_1c61,
        __p: *mut *mut BasePage,
        __args: *mut BasePage,
    ) {
        __construct_at_BasePage_ptr_7893(__p, __args);
    }
}

impl allocator_traits_b033 {
    #[inline]
    pub unsafe fn construct_f64_f64_ref_0(p1: allocator___tree_node_f64_void_ptr, __p: *mut f64, __args: f64) {
        __construct_at_f64_f64_ref_f64_ptr(__p, __args);
    }
}

impl allocator_traits_087d {
    #[inline]
    pub unsafe fn construct_f32_f32_ref_0(p1: allocator___tree_node_f32_void_ptr, __p: *mut f32, __args: f32) {
        __construct_at_f32_f32_ref_f32_ptr(__p, __args);
    }
}

impl allocator_traits_0544 {
    #[inline]
    pub unsafe fn construct_i32_i32_0(p1: allocator___tree_node_i32_void_ptr, __p: *mut i32, __args: i32) {
        __construct_at_i32_i32_i32_ptr(__p, __args);
    }
}

impl allocator_traits_4237 {
    #[inline]
    pub unsafe fn construct_i64_i64_ref_0(p1: allocator___tree_node_i64_void_ptr, __p: *mut i64, __args: i64) {
        __construct_at_i64_i64_ref_i64_ptr(__p, __args);
    }
}

impl allocator_traits_21a6 {
    #[inline]
    pub unsafe fn construct_isize_isize_ref_0(
        p1: allocator___tree_node_isize_void_ptr,
        __p: *mut isize,
        __args: isize,
    ) {
        __construct_at_isize_isize_ref_isize_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_isize_isize_0(p1: allocator___tree_node_isize_void_ptr, __p: *mut isize, __args: isize) {
        __construct_at_isize_isize_isize_ptr(__p, __args);
    }
}

impl allocator_traits_72bf {
    #[inline]
    pub unsafe fn construct_RuneRange_RuneRange_ref_0(
        p1: allocator___tree_node_RuneRange_void_ptr,
        __p: *mut RuneRange,
        __args: RuneRange,
    ) {
        __construct_at_RuneRange_03a4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_RuneRange_RuneRange_0(
        p1: allocator___tree_node_RuneRange_void_ptr,
        __p: *mut RuneRange,
        __args: RuneRange,
    ) {
        __construct_at_RuneRange_3159(__p, __args);
    }
}

impl allocator_traits_60d7 {
    #[inline]
    pub unsafe fn construct_i16_i16_ref_0(p1: allocator___tree_node_i16_void_ptr, __p: *mut i16, __args: i16) {
        __construct_at_i16_i16_ref_i16_ptr(__p, __args);
    }
}

impl allocator_traits_e333 {
    #[inline]
    pub unsafe fn construct_i8_i8_ref_0(p1: allocator___tree_node_i8_void_ptr, __p: *mut i8, __args: i8) {
        __construct_at_i8_i8_ref_i8_ptr(__p, __args);
    }
}

impl allocator_traits_623f {
    #[inline]
    pub unsafe fn construct_903d(p1: allocator_dba3, __p: *mut pair_const_i32_i32, __args: i32, __args_4: i32) {
        __construct_at_34e0(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_cf1c(p1: allocator_dba3, __p: *mut pair_const_i32_i32, __args: pair_const_i32_i32) {
        __construct_at_6590(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_63f4(
        p1: allocator_dba3,
        __p: *mut pair_const_i32_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_9e14(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_b77d(
        p1: allocator_dba3,
        __p: *mut pair_const_i32_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: __Cr_tuple_i32_ref_2c637,
    ) {
        __construct_at_24e2(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_7005(
        p1: allocator_dba3,
        __p: *mut pair_const_i32_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: __Cr_tuple_i32_ref_42602,
    ) {
        __construct_at_8866(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_pair_const_i32_i32_i32_ref_i32_0(
        p1: allocator_dba3,
        __p: *mut pair_const_i32_i32,
        __args: i32,
        __args_4: i32,
    ) {
        __construct_at_b939(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_3e00(p1: allocator_dba3, __p: *mut pair_const_i32_i32, __args: pair_const_i32_i32) {
        __construct_at_3ca5(__p, __args);
    }
}

impl allocator_traits_a763 {
    #[inline]
    pub unsafe fn construct_a3ff(
        p1: allocator_d23a,
        __p: *mut pair_const_i32_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_a176(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_22b8(
        p1: allocator_d23a,
        __p: *mut pair_const_i32_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_7cb02,
        __args_5: tuple,
    ) {
        __construct_at_febd(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_3ac8 {
    #[inline]
    pub unsafe fn construct_f4c8(
        p1: allocator_e7c9,
        __p: *mut pair_const_i32_MoveOnlyType_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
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

impl allocator_traits_289a {
    #[inline]
    pub unsafe fn construct_2431(
        p1: allocator_8295,
        __p: *mut pair_const_i32_MutablePage_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_8744(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_7139 {
    #[inline]
    pub unsafe fn construct_a11a(
        p1: allocator_c204,
        __p: *mut pair_const_i32_Constant,
        __args: *mut pair_i32_Constant,
    ) {
        __construct_at_03e2(__p, __args);
    }
}

impl allocator_traits_1842 {
    #[inline]
    pub unsafe fn construct_1c17(
        p1: allocator_0e9e,
        __p: *mut pair_const_i32_Block_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_1fce(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_909c(
        p1: allocator_0e9e,
        __p: *mut pair_const_i32_Block_ptr,
        __args: pair_const_i32_Block_ptr,
    ) {
        __construct_at_d29e(__p, __args);
    }
}

impl allocator_traits_5ee9 {
    #[inline]
    pub unsafe fn construct_d319(
        p1: allocator_856a,
        __p: *mut pair_const_string_Value,
        __args: *mut pair_string_Value,
    ) {
        __construct_at_3c64(__p, __args);
    }
}

impl allocator_traits_4d06 {
    #[inline]
    pub unsafe fn construct_d1dc(
        p1: allocator_ef50,
        __p: *mut pair_const_string_i32,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_1d6a(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_1001(
        p1: allocator_ef50,
        __p: *mut pair_const_string_i32,
        __args: *mut pair_const_string_i32,
    ) {
        __construct_at_9f1f(__p, __args);
    }
}

impl allocator_traits_d581 {
    #[inline]
    pub unsafe fn construct_ca3a(
        p1: allocator_c820,
        __p: *mut pair_const_string_9b1d,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_bb40(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_9089 {
    #[inline]
    pub unsafe fn construct_b075(
        p1: allocator_176d,
        __p: *mut pair_const_string_5cdf,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_b6ed(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_382c {
    #[inline]
    pub unsafe fn construct_1c48(
        p1: allocator_3e41,
        __p: *mut pair_const_string_ExportSnapshot,
        __args: *const string,
        __args_4: *mut ModuleGraphTest_ExportSnapshot,
    ) {
        __construct_at_3476(__p, __args, __args_4);
    }
}

impl allocator_traits_9a8d {
    #[inline]
    pub unsafe fn construct_f66b(
        p1: allocator_5891,
        __p: *mut pair_const_string_Global_Module,
        __args: *mut string,
        __args_4: *mut Global_Module,
    ) {
        __construct_at_909f(__p, __args, __args_4);
    }
}

impl allocator_traits_3b62 {
    #[inline]
    pub unsafe fn construct_c1ab(
        p1: allocator_f882,
        __p: *mut pair_const_string_CapturedOperation,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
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
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn construct_5bc3(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_dac3(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_20f0 {
    #[inline]
    pub unsafe fn construct_25de(
        p1: allocator_36cd,
        __p: *mut pair_const_string_CanonicalTypeIndex,
        __args: *mut pair_string_CanonicalTypeIndex,
    ) {
        __construct_at_74f0(__p, __args);
    }
}

impl allocator_traits_8989 {
    #[inline]
    pub unsafe fn construct_33b6(p1: allocator_6c41, __p: *mut pair_const_u32_i32, __args: pair_const_u32_i32) {
        __construct_at_3bbd(__p, __args);
    }
}

impl allocator_traits_d942 {
    #[inline]
    pub unsafe fn construct_c2aa(
        p1: allocator_0769,
        __p: *mut pair_const_u32_CompilationPriority,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_u32_ref_e6c8d,
        __args_5: tuple,
    ) {
        __construct_at_1ed7(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_7925 {
    #[inline]
    pub unsafe fn construct_97e0(
        p1: allocator_8435,
        __p: *mut pair_const_usize_bool,
        __args: piecewise_construct_t,
        __args_4: tuple_usize_ref,
        __args_5: tuple,
    ) {
        __construct_at_1b7d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_9dc6(
        p1: allocator_8435,
        __p: *mut pair_const_usize_bool,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_usize_ref_70780,
        __args_5: tuple,
    ) {
        __construct_at_5b0f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_55f2 {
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
        __args_4: *mut MoveOnlyType_usize,
    ) {
        __construct_at_ae30(__p, __args, __args_4);
    }
}

impl allocator_traits_9b20 {
    #[inline]
    pub unsafe fn construct_21d0(
        p1: allocator_88eb,
        __p: *mut pair_const_CrashKeyId_string,
        __args: *mut pair_const_CrashKeyId_string,
    ) {
        __construct_at_d17f(__p, __args);
    }
}

impl allocator_traits_2ebf {
    #[inline]
    pub unsafe fn construct_764a(
        p1: allocator_2c6d,
        __p: *mut pair_const_UseCounterFeature_i32,
        __args: piecewise_construct_t,
        __args_4: tuple_UseCounterFeature_ref,
        __args_5: tuple,
    ) {
        __construct_at_f0a4(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_43be {
    #[inline]
    pub unsafe fn construct_e612(
        p1: allocator_ef4a,
        __p: *mut pair_const_MachineRepresentation_i32,
        __args: pair_const_MachineRepresentation_i32,
    ) {
        __construct_at_0bf0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f2ca(
        p1: allocator_ef4a,
        __p: *mut pair_const_MachineRepresentation_i32,
        __args: MachineRepresentation,
        __args_4: i32,
    ) {
        __construct_at_f62c(__p, __args, __args_4);
    }
}

impl allocator_traits_1b3c {
    #[inline]
    pub unsafe fn construct_55d9(
        p1: allocator_87bb,
        __p: *mut pair_362a,
        __args: piecewise_construct_t,
        __args_4: tuple_MachineRepresentation_ref,
        __args_5: tuple,
    ) {
        __construct_at_6590_pair_362a_ptr(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_d790(
        p1: allocator_87bb,
        __p: *mut pair_362a,
        __args: MachineRepresentation,
        __args_4: *mut vector_AllocatedOperand,
    ) {
        __construct_at_67cf(__p, __args, __args_4);
    }
}

impl allocator_traits_f050 {
    #[inline]
    pub unsafe fn construct_754a(
        p1: allocator_6e99,
        __p: *mut pair_0841,
        __args: piecewise_construct_t,
        __args_4: tuple_MachineRepresentation_ref,
        __args_5: tuple,
    ) {
        __construct_at_05c4(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_cf5c(
        p1: allocator_6e99,
        __p: *mut pair_0841,
        __args: MachineRepresentation,
        __args_4: *mut vector_ConstantOperand,
    ) {
        __construct_at_002a(__p, __args, __args_4);
    }
}

impl allocator_traits_69af {
    #[inline]
    pub unsafe fn construct_6d4e(p1: allocator_910e, __p: *mut pair_ad1f, __args: pair_998d) {
        __construct_at_f773(__p, __args);
    }
}

impl allocator_traits_4776 {
    #[inline]
    pub unsafe fn construct_2274(p1: allocator_0e19, __p: *mut pair_const_Key_Key, __args: *const pair_const_Key_Key) {
        __construct_at_100f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d7e2(
        p1: allocator_0e19,
        __p: *mut pair_const_Key_Key,
        __args: piecewise_construct_t,
        __args_4: tuple_Key_ref,
        __args_5: tuple,
    ) {
        __construct_at_75e7(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_e4ce {
    #[inline]
    pub unsafe fn construct_b60e(
        p1: allocator_e324,
        __p: *mut pair_const_ShuffleKey_6bb4,
        __args: *const pair_const_ShuffleKey_6bb4,
    ) {
        __construct_at_3b19(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f185(
        p1: allocator_e324,
        __p: *mut pair_const_ShuffleKey_6bb4,
        __args: piecewise_construct_t,
        __args_4: tuple_ShuffleKey_ref,
        __args_5: tuple,
    ) {
        __construct_at_a625(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_2da6 {
    #[inline]
    pub unsafe fn construct_u8_u8_ref_0(p1: allocator___tree_node_u8_void_ptr, __p: *mut u8, __args: u8) {
        __Cr___construct_at_u8_u8_ref_u8_ptr_u8_ptr_u8_ref_42_66bce(__p, __args);
    }
}

impl allocator_traits_f64e {
    #[inline]
    pub unsafe fn construct_u32_u32_0(p1: allocator___tree_node_u32_void_ptr, __p: *mut u32, __args: u32) {
        __construct_at_u32_u32_u32_ptr(__p, __args);
    }
}

impl allocator_traits_41ab {
    #[inline]
    pub unsafe fn construct_u64_u64_ref_0(p1: allocator___tree_node_u64_void_ptr, __p: *mut u64, __args: u64) {
        __construct_at_u64_u64_ref_u64_ptr(__p, __args);
    }
}

impl allocator_traits_7d7f {
    #[inline]
    pub unsafe fn construct_usize_usize_0(p1: allocator___tree_node_usize_void_ptr, __p: *mut usize, __args: usize) {
        __construct_at_usize_usize_usize_ptr(__p, __args);
    }
}

impl allocator_traits_87e7 {
    #[inline]
    pub unsafe fn construct_u16_u16_ref_0(p1: allocator___tree_node_u16_void_ptr, __p: *mut u16, __args: u16) {
        __Cr___construct_at_u16_u16_ref_u16_ptr_u16_ptr_u16_ref_42_1a214(__p, __args);
    }
}

impl allocator_traits_f046 {
    #[inline]
    pub unsafe fn construct_NormalPage_ptr_NormalPage_ptr_0(
        p1: allocator_b59d,
        __p: *mut *mut NormalPage,
        __args: *mut NormalPage,
    ) {
        __construct_at_NormalPage_ptr_93c1(__p, __args);
    }
}

impl allocator_traits_0a22 {
    #[inline]
    pub unsafe fn construct_2125(p1: allocator_b7cd, __p: *mut PositionTableEntry, __args: PositionTableEntry) {
        __construct_at_33e3(__p, __args);
    }
}

impl allocator_traits_4bd9 {
    #[inline]
    pub unsafe fn construct_Tagged_Smi_Tagged_Smi_0(
        p1: allocator___tree_node_Tagged_Smi_void_ptr,
        __p: *mut Tagged_Smi,
        __args: Tagged_Smi,
    ) {
        __construct_at_Tagged_Smi_435a(__p, __args);
    }
}

impl allocator_traits_25f8 {
    #[inline]
    pub unsafe fn construct_6c54(p1: allocator_570f, __p: *mut InstructionOperand, __args: InstructionOperand) {
        __construct_at_5f54(__p, __args);
    }
}

impl allocator_traits_2277 {
    #[inline]
    pub unsafe fn construct_Node_ptr_Node_ptr_0(
        p1: crate::src::copies::lib::__memory::allocator::allocator___tree_node_Node_ptr_void_ptr,
        __p: *mut *mut crate::src::compiler::node::Node,
        __args: *mut crate::src::compiler::node::Node,
    ) {
        __Cr___construct_at_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ref_42_9d5cd(__p, __args);
    }
}

impl allocator_traits_d12e {
    #[inline]
    pub unsafe fn construct_OpIndex_OpIndex_ref_0(
        p1: allocator___tree_node_OpIndex_void_ptr,
        __p: *mut OpIndex,
        __args: OpIndex,
    ) {
        __construct_at_OpIndex_OpIndex_ref_OpIndex_ptr(__p, __args);
    }
}

impl allocator_traits_dd06 {
    #[inline]
    pub unsafe fn construct_Node_ptr_Node_ptr_ref_0(
        p1: allocator___tree_node_Node_ptr_void_ptr,
        __p: *mut *mut Node,
        __args: *mut Node,
    ) {
        __construct_at_Node_ptr_8fbc(__p, __args);
    }
}

impl allocator_traits_d040 {
    #[inline]
    pub unsafe fn construct_void_ptr_void_ptr_0(
        p1: allocator___tree_node_void_ptr_void_ptr,
        __p: *mut *mut rt::c_void,
        __args: *mut rt::c_void,
    ) {
        __construct_at_void_ptr_void_ptr_void_ptr_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_array_i32_4 {
    #[inline]
    pub unsafe fn construct_array_i32_4_array_i32_4_0(
        p1: allocator_array_i32_4,
        __p: *mut array_i32_4,
        __args: array_i32_4,
    ) {
        __construct_at_array_i32_4_aa3c(__p, __args);
    }
}

impl allocator_traits_allocator_array_u8_16 {
    #[inline]
    pub unsafe fn construct_array_u8_16_array_u8_16_0(
        p1: allocator_array_u8_16,
        __p: *mut array_u8_16,
        __args: array_u8_16,
    ) {
        __construct_at_array_u8_16_3114(__p, __args);
    }
}

impl allocator_traits_allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn construct_list_CopyableAny_6ecf(
        p1: allocator_list_CopyableAny,
        __p: *mut list_CopyableAny,
        __args: *const list_CopyableAny,
    ) {
        __construct_at_list_CopyableAny_d636(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_list_CopyableAny_d0b1(
        p1: allocator_list_CopyableAny,
        __p: *mut list_CopyableAny,
        __args: *mut list_CopyableAny,
    ) {
        __construct_at_list_CopyableAny_d657(__p, __args);
    }
}

impl allocator_traits_ae3e {
    #[inline]
    pub unsafe fn construct_e448(
        p1: allocator_list_ElementOfImplCorpusType,
        __p: *mut list_ElementOfImplCorpusType,
        __args: *const list_ElementOfImplCorpusType,
    ) {
        __construct_at_dcd9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f538(
        p1: allocator_list_ElementOfImplCorpusType,
        __p: *mut list_ElementOfImplCorpusType,
        __args: *mut list_ElementOfImplCorpusType,
    ) {
        __construct_at_fbee(__p, __args);
    }
}

impl allocator_traits_allocator_list_i32 {
    #[inline]
    pub unsafe fn construct_list_i32_list_i32_ref_0(
        p1: allocator_list_i32,
        __p: *mut list_i32,
        __args: *const list_i32,
    ) {
        __construct_at_list_i32_c99a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_list_i32_list_i32_0(p1: allocator_list_i32, __p: *mut list_i32, __args: *mut list_i32) {
        __construct_at_list_i32_list_i32_list_i32_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn construct_list_tuple_i8_28f2(
        p1: allocator_list_tuple_i8,
        __p: *mut list_tuple_i8,
        __args: *const list_tuple_i8,
    ) {
        __construct_at_list_tuple_i8_5756(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_list_tuple_i8_list_tuple_i8_0(
        p1: allocator_list_tuple_i8,
        __p: *mut list_tuple_i8,
        __args: *mut list_tuple_i8,
    ) {
        __construct_at_list_tuple_i8_3136(__p, __args);
    }
}

impl allocator_traits_03e2 {
    #[inline]
    pub unsafe fn construct_fca0(p1: allocator_5308, __p: *mut list_db77, __args: *const list_db77) {
        __construct_at_f149(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_dda0(p1: allocator_5308, __p: *mut list_db77, __args: *mut list_db77) {
        __construct_at_9ab7(__p, __args);
    }
}

impl allocator_traits_8be0 {
    #[inline]
    pub unsafe fn construct_5d61(
        p1: allocator_8761,
        __p: *mut list_tuple_ElementOfImplCorpusType_u8,
        __args: *const list_tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_3db4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7226(
        p1: allocator_8761,
        __p: *mut list_tuple_ElementOfImplCorpusType_u8,
        __args: *mut list_tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_c6d5(__p, __args);
    }
}

impl allocator_traits_f6d8 {
    #[inline]
    pub unsafe fn construct_71f6(p1: allocator_1143, __p: *mut list_6dd3, __args: *const list_6dd3) {
        __construct_at_46de(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9712(p1: allocator_1143, __p: *mut list_6dd3, __args: *mut list_6dd3) {
        __construct_at_5b1c(__p, __args);
    }
}

impl allocator_traits_f3f2 {
    #[inline]
    pub unsafe fn construct_b2ec(
        p1: allocator_list_tuple_string_CopyableAny,
        __p: *mut list_tuple_string_CopyableAny,
        __args: *const list_tuple_string_CopyableAny,
    ) {
        __construct_at_cffc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f772(
        p1: allocator_list_tuple_string_CopyableAny,
        __p: *mut list_tuple_string_CopyableAny,
        __args: *mut list_tuple_string_CopyableAny,
    ) {
        __construct_at_4144(__p, __args);
    }
}

impl allocator_traits_6c13 {
    #[inline]
    pub unsafe fn construct_3eb2(p1: allocator_a590, __p: *mut list_ff33, __args: *const list_ff33) {
        __construct_at_e02a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a951(p1: allocator_a590, __p: *mut list_ff33, __args: *mut list_ff33) {
        __construct_at_c745(__p, __args);
    }
}

impl allocator_traits_6738 {
    #[inline]
    pub unsafe fn construct_9279(p1: allocator_cf61, __p: *mut list_98dd, __args: *const list_98dd) {
        __construct_at_f6e6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_274f(p1: allocator_cf61, __p: *mut list_98dd, __args: *mut list_98dd) {
        __construct_at_bfdc(__p, __args);
    }
}

impl allocator_traits_d844 {
    #[inline]
    pub unsafe fn construct_f593(p1: allocator_8216, __p: *mut list_c7b7, __args: *const list_c7b7) {
        __construct_at_b245(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_89e1(p1: allocator_8216, __p: *mut list_c7b7, __args: *mut list_c7b7) {
        __construct_at_a897(__p, __args);
    }
}

impl allocator_traits_010a {
    #[inline]
    pub unsafe fn construct_95e7(p1: allocator_eac5, __p: *mut list_c801, __args: *const list_c801) {
        __construct_at_9dea(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7be4(p1: allocator_eac5, __p: *mut list_c801, __args: *mut list_c801) {
        __construct_at_663c(__p, __args);
    }
}

impl allocator_traits_093e {
    #[inline]
    pub unsafe fn construct_63df(
        p1: allocator_b34d,
        __p: *mut list_tuple_u8_ElementOfImplCorpusType,
        __args: *const list_tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_d773(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4c23(
        p1: allocator_b34d,
        __p: *mut list_tuple_u8_ElementOfImplCorpusType,
        __args: *mut list_tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_4ba2(__p, __args);
    }
}

impl allocator_traits_7a50 {
    #[inline]
    pub unsafe fn construct_cb08(p1: allocator_d288, __p: *mut list_24c3, __args: *const list_24c3) {
        __construct_at_7413(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2a61(p1: allocator_d288, __p: *mut list_24c3, __args: *mut list_24c3) {
        __construct_at_de13(__p, __args);
    }
}

impl allocator_traits_allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn construct_map_i32_i32_0(p1: allocator_map_i32_i32, __p: *mut map_i32_i32) {
        __construct_at_map_i32_i32_map_i32_i32_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_map_i32_i32_map_i32_i32_0(
        p1: allocator_map_i32_i32,
        __p: *mut map_i32_i32,
        __args: *mut map_i32_i32,
    ) {
        __construct_at_map_i32_i32_1b3f(__p, __args);
    }
}

impl allocator_traits_allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn construct_optional_ASTNode_148b(
        p1: allocator_optional_ASTNode,
        __p: *mut optional_ASTNode,
        __args: *mut optional_ASTNode,
    ) {
        __construct_at_optional_ASTNode_dcd5(__p, __args);
    }
}

impl allocator_traits_allocator_optional_i32 {
    #[inline]
    pub unsafe fn construct_optional_i32_0(p1: allocator_optional_i32, __p: *mut optional_i32) {
        __construct_at_optional_i32_optional_i32_ptr(__p);
    }
}

impl allocator_traits_b1ad {
    #[inline]
    pub unsafe fn construct_3329(
        p1: allocator_pair_const_FastTypeIdType_fn,
        __p: *mut pair_FastTypeIdType_fn,
        __args: FastTypeIdType,
        __args_4: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        __construct_at_0407(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_e4ba(
        p1: allocator_pair_const_FastTypeIdType_fn,
        __p: *mut pair_FastTypeIdType_fn,
        __args: pair_FastTypeIdType_fn,
    ) {
        __construct_at_841f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_63e8(
        p1: allocator_pair_const_FastTypeIdType_fn,
        __p: *mut pair_const_FastTypeIdType_fn,
        __args: FastTypeIdType,
        __args_4: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        __construct_at_ee11(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_df5c(
        p1: allocator_pair_const_FastTypeIdType_fn,
        __p: *mut pair_const_FastTypeIdType_fn,
        __args: pair_const_FastTypeIdType_fn,
    ) {
        __construct_at_84e0(__p, __args);
    }
}

impl allocator_traits_3b17 {
    #[inline]
    pub unsafe fn construct_51c7(
        p1: allocator_pair_const_i8_ptr_const_i8_ptr,
        __p: *mut pair_const_i8_ptr_const_i8_ptr,
        __args: pair_const_i8_ptr_const_i8_ptr,
    ) {
        __construct_at_36e8(__p, __args);
    }
}

impl allocator_traits_allocator_pair_const_i32_i32 {
    #[inline]
    pub unsafe fn construct_pair_const_i32_i32_i32_ref_i32_0(
        p1: allocator_pair_const_i32_i32,
        __p: *mut pair_const_i32_i32,
        __args: i32,
        __args_4: i32,
    ) {
        __construct_at_be26(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_0f88(
        p1: allocator_pair_const_i32_i32,
        __p: *mut pair_const_i32_i32,
        __args: pair_const_i32_i32,
    ) {
        __construct_at_3ca5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_pair_i32_i32_i32_ref_i32_0(
        p1: allocator_pair_const_i32_i32,
        __p: *mut pair_i32_i32,
        __args: i32,
        __args_4: i32,
    ) {
        __construct_at_pair_i32_i32_f153(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_pair_i32_i32_pair_i32_i32_0(
        p1: allocator_pair_const_i32_i32,
        __p: *mut pair_i32_i32,
        __args: pair_i32_i32,
    ) {
        __construct_at_pair_i32_i32_255a(__p, __args);
    }
}

impl allocator_traits_a09b {
    #[inline]
    pub unsafe fn construct_e195(
        p1: allocator_84fc,
        __p: *mut pair_const_i32_vector_ASTNode_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_ccaf(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_894a(
        p1: allocator_84fc,
        __p: *mut pair_const_i32_vector_ASTNode_ptr,
        __args: *mut pair_const_i32_vector_ASTNode_ptr,
    ) {
        __construct_at_9e79(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ebd7(
        p1: allocator_84fc,
        __p: *mut pair_i32_vector_ASTNode_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_i32_ref_42602,
        __args_5: tuple,
    ) {
        __construct_at_d686(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_1f24(
        p1: allocator_84fc,
        __p: *mut pair_i32_vector_ASTNode_ptr,
        __args: *mut pair_i32_vector_ASTNode_ptr,
    ) {
        __construct_at_4c5e(__p, __args);
    }
}

impl allocator_traits_7214 {
    #[inline]
    pub unsafe fn construct_deea(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_const_string_pair_fn_fn,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple_fn_ref_fn_ref,
    ) {
        __construct_at_6d0f(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_9c20(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_const_string_pair_fn_fn,
        __args: *mut pair_const_string_pair_fn_fn,
    ) {
        __construct_at_1bc1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b3be(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_string_pair_fn_fn,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple_fn_ref_fn_ref,
    ) {
        __construct_at_58d5(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_3da6(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_string_pair_fn_fn,
        __args: *mut pair_string_pair_fn_fn,
    ) {
        __construct_at_ff57(__p, __args);
    }
}

impl allocator_traits_cfce {
    #[inline]
    pub unsafe fn construct_d91b(
        p1: allocator_8405,
        __p: *mut pair_const_string_f1fd,
        __args: piecewise_construct_t,
        __args_4: tuple_string_view_ref,
        __args_5: tuple,
    ) {
        __construct_at_f216(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_e933(
        p1: allocator_8405,
        __p: *mut pair_const_string_f1fd,
        __args: *mut pair_const_string_f1fd,
    ) {
        __construct_at_5bca(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_546f(
        p1: allocator_8405,
        __p: *mut pair_string_unique_ptr_MoveOnlyAny,
        __args: piecewise_construct_t,
        __args_4: tuple_string_view_ref,
        __args_5: tuple,
    ) {
        __construct_at_f701(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_04a2(
        p1: allocator_8405,
        __p: *mut pair_string_unique_ptr_MoveOnlyAny,
        __args: *mut pair_string_unique_ptr_MoveOnlyAny,
    ) {
        __construct_at_354d(__p, __args);
    }
}

impl allocator_traits_allocator_pair_const_usize_i32 {
    #[inline]
    pub unsafe fn construct_5f96(
        p1: allocator_pair_const_usize_i32,
        __p: *mut pair_const_usize_i32,
        __args: usize,
        __args_4: i32,
    ) {
        __construct_at_1191(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_7ebc(
        p1: allocator_pair_const_usize_i32,
        __p: *mut pair_const_usize_i32,
        __args: pair_const_usize_i32,
    ) {
        __construct_at_e29f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_pair_usize_i32_usize_ref_i32_0(
        p1: allocator_pair_const_usize_i32,
        __p: *mut pair_usize_i32,
        __args: usize,
        __args_4: i32,
    ) {
        __construct_at_pair_usize_i32_8518(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_pair_usize_i32_pair_usize_i32_0(
        p1: allocator_pair_const_usize_i32,
        __p: *mut pair_usize_i32,
        __args: pair_usize_i32,
    ) {
        __construct_at_pair_usize_i32_8cf1(__p, __args);
    }
}

impl allocator_traits_4953 {
    #[inline]
    pub unsafe fn construct_ee3e(
        p1: allocator_pair_const_UseCounterFeature_i32,
        __p: *mut pair_const_UseCounterFeature_i32,
        __args: pair_const_UseCounterFeature_i32,
    ) {
        __construct_at_28c4(__p, __args);
    }
}

impl allocator_traits_0ce9 {
    #[inline]
    pub unsafe fn construct_59d3(
        p1: allocator_2d65,
        __p: *mut pair_7fba,
        __args: SnapshotScopeId,
        __args_4: *mut SnapshotSourceScopeData,
    ) {
        __construct_at_da99(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_7288(p1: allocator_2d65, __p: *mut pair_7fba, __args: pair_7fba) {
        __construct_at_d772(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_e2ee(
        p1: allocator_2d65,
        __p: *mut pair_SnapshotScopeId_18ff,
        __args: SnapshotScopeId,
        __args_4: *mut SnapshotSourceScopeData,
    ) {
        __construct_at_a135(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_63ff(
        p1: allocator_2d65,
        __p: *mut pair_SnapshotScopeId_18ff,
        __args: pair_SnapshotScopeId_18ff,
    ) {
        __construct_at_ec54(__p, __args);
    }
}

impl allocator_traits_c72b {
    #[inline]
    pub unsafe fn construct_be3f(
        p1: allocator_pair_HeapObjectHeader_ptr_bool,
        __p: *mut pair_HeapObjectHeader_ptr_bool,
        __args: *mut HeapObjectHeader,
        __args_4: bool,
    ) {
        __construct_at_2638(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn construct_pair_f64_usize_82e3(
        p1: allocator_pair_f64_usize,
        __p: *mut pair_f64_usize,
        __args: pair_f64_usize,
    ) {
        __construct_at_pair_f64_usize_2736(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_pair_f64_usize_f64_i32_0(
        p1: allocator_pair_f64_usize,
        __p: *mut pair_f64_usize,
        __args: f64,
        __args_4: i32,
    ) {
        __construct_at_pair_f64_usize_8380(__p, __args, __args_4);
    }
}

impl allocator_traits_0eb8 {
    #[inline]
    pub unsafe fn construct_abe3(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_State_ptr_i32,
        __args: *mut DFA_State,
        __args_4: i32,
    ) {
        __construct_at_4a07(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_cbb0(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_State_ptr_i32,
        __args: *mut DFA_State,
        __args_4: i32,
    ) {
        __construct_at_37a7(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_0e5f(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_State_ptr_i32,
        __args: pair_State_ptr_i32,
    ) {
        __construct_at_44f3(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9c3e(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_const_State_ptr_i32,
        __args: *mut DFA_State,
        __args_4: i32,
    ) {
        __construct_at_97e4(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_fb93(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_const_State_ptr_i32,
        __args: *mut DFA_State,
        __args_4: i32,
    ) {
        __construct_at_c24c(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_87d2(
        p1: allocator_pair_const_State_ptr_i32,
        __p: *mut pair_const_State_ptr_i32,
        __args: pair_const_State_ptr_i32,
    ) {
        __construct_at_8b70(__p, __args);
    }
}

impl allocator_traits_f717 {
    #[inline]
    pub unsafe fn construct_5454(
        p1: allocator_pair_const_Regexp_ptr_i32,
        __p: *mut pair_Regexp_ptr_i32,
        __args: *mut Regexp,
        __args_4: i32,
    ) {
        __construct_at_c7a7(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_9ce7(
        p1: allocator_pair_const_Regexp_ptr_i32,
        __p: *mut pair_Regexp_ptr_i32,
        __args: pair_Regexp_ptr_i32,
    ) {
        __construct_at_02ed(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b707(
        p1: allocator_pair_const_Regexp_ptr_i32,
        __p: *mut pair_const_Regexp_ptr_i32,
        __args: *mut Regexp,
        __args_4: i32,
    ) {
        __construct_at_89d9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_b1b0(
        p1: allocator_pair_const_Regexp_ptr_i32,
        __p: *mut pair_const_Regexp_ptr_i32,
        __args: pair_const_Regexp_ptr_i32,
    ) {
        __construct_at_2695(__p, __args);
    }
}

impl allocator_traits_089f {
    #[inline]
    pub unsafe fn construct_153f(
        p1: allocator_8197,
        __p: *mut pair_span_const_u8_9d38,
        __args: *mut pair_span_const_u8_9d38,
    ) {
        __construct_at_168c(__p, __args);
    }
}

impl allocator_traits_allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn construct_f777(
        p1: allocator_pair_string_Regexp_ptr,
        __p: *mut pair_string_Regexp_ptr,
        __args: *mut string,
        __args_4: *mut *mut Regexp,
    ) {
        __construct_at_08e2(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn construct_c96b(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const [i8; 5],
        __args_4: *const [i8; 5],
    ) {
        __construct_at_28bc(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_string_usize {
    #[inline]
    pub unsafe fn construct_2f93(
        p1: allocator_pair_string_usize,
        __p: *mut pair_string_usize,
        __args: *const pair_string_usize,
    ) {
        __construct_at_8382(__p, __args);
    }
}

impl allocator_traits_allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn construct_c342(
        p1: allocator_pair_string_ByteSize,
        __p: *mut pair_string_ByteSize,
        __args: *const pair_string_ByteSize,
    ) {
        __construct_at_cdbf(__p, __args);
    }
}

impl allocator_traits_4dcf {
    #[inline]
    pub unsafe fn construct_c6c1(
        p1: allocator_pair_vector_i32_vector_i32,
        __p: *mut pair_vector_i32_vector_i32,
        __args: *const pair_vector_i32_vector_i32,
    ) {
        __construct_at_5fd2(__p, __args);
    }
}

impl allocator_traits_8c8a {
    #[inline]
    pub unsafe fn construct_1e9c(p1: allocator_faa9, __p: *mut pair_3bd7, __args: *const pair_3bd7) {
        __construct_at_b333(__p, __args);
    }
}

impl allocator_traits_allocator_pair_u32_string {
    #[inline]
    pub unsafe fn construct_pair_u32_string_d14f(
        p1: allocator_pair_u32_string,
        __p: *mut pair_u32_string,
        __args: u32,
        __args_4: *mut string,
    ) {
        __construct_at_pair_u32_string_7e62(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_usize_i32 {
    #[inline]
    pub unsafe fn construct_pair_usize_i32_usize_i32_ref_0(
        p1: allocator_pair_usize_i32,
        __p: *mut pair_usize_i32,
        __args: usize,
        __args_4: i32,
    ) {
        __construct_at_pair_usize_i32_873c(__p, __args, __args_4);
    }
}

impl allocator_traits_a888 {
    #[inline]
    pub unsafe fn construct_620d(
        p1: allocator_0420,
        __p: *mut pair_LocationOperand_LocationOperand,
        __args: LocationOperand,
        __args_4: LocationOperand,
    ) {
        __construct_at_5f8e(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn construct_2dab(
        p1: allocator_pair_fn_const_void_ptr,
        __p: *mut pair_fn_const_void_ptr,
        __args: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        __args_4: *const rt::c_void,
    ) {
        __construct_at_bb80(__p, __args, __args_4);
    }
}

impl allocator_traits_d4f3 {
    #[inline]
    pub unsafe fn construct_78b8(
        p1: allocator_shared_ptr_ExpectationBase,
        __p: *mut shared_ptr_ExpectationBase,
        __args: shared_ptr_ExpectationBase,
    ) {
        __construct_at_13cd(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4 {
    #[inline]
    pub unsafe fn construct_21e0(
        p1: __Cr_allocator_shared_ptr_TestInfo_8ccd6,
        __p: *mut __Cr_shared_ptr_TestInfo_32115,
        __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_TestInfo,
    ) {
        __construct_at_2aa4(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d {
    #[inline]
    pub unsafe fn construct_2204(
        p1: __Cr_allocator_shared_ptr_TestInfo_e90b8,
        __p: *mut __Cr_shared_ptr_TestInfo_48e9b,
        __args: *mut ParameterizedTestSuiteInfo_d072_TestInfo,
    ) {
        __construct_at_627e(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2 {
    #[inline]
    pub unsafe fn construct_c811(
        p1: __Cr_allocator_shared_ptr_TestInfo_3478e,
        __p: *mut __Cr_shared_ptr_TestInfo_a4087,
        __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_TestInfo,
    ) {
        __construct_at_cad0(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0 {
    #[inline]
    pub unsafe fn construct_6477(
        p1: __Cr_allocator_shared_ptr_TestInfo_4d600,
        __p: *mut __Cr_shared_ptr_TestInfo_ace03,
        __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_TestInfo,
    ) {
        __construct_at_25ba(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94 {
    #[inline]
    pub unsafe fn construct_bed1(
        p1: __Cr_allocator_shared_ptr_TestInfo_1705b,
        __p: *mut __Cr_shared_ptr_TestInfo_e1c50,
        __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_TestInfo,
    ) {
        __construct_at_7078(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa {
    #[inline]
    pub unsafe fn construct_964d(
        p1: __Cr_allocator_shared_ptr_TestInfo_1f10d,
        __p: *mut __Cr_shared_ptr_TestInfo_e090a,
        __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_TestInfo,
    ) {
        __construct_at_6bbd(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b {
    #[inline]
    pub unsafe fn construct_25c5(
        p1: __Cr_allocator_shared_ptr_TestInfo_41b81,
        __p: *mut __Cr_shared_ptr_TestInfo_70141,
        __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_TestInfo,
    ) {
        __construct_at_4711(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db {
    #[inline]
    pub unsafe fn construct_ce5c(
        p1: __Cr_allocator_shared_ptr_TestInfo_a593d,
        __p: *mut __Cr_shared_ptr_TestInfo_d1edd,
        __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_TestInfo,
    ) {
        __construct_at_ae3b(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684 {
    #[inline]
    pub unsafe fn construct_f2e3(
        p1: __Cr_allocator_shared_ptr_TestInfo_584f1,
        __p: *mut __Cr_shared_ptr_TestInfo_dd7a5,
        __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_TestInfo,
    ) {
        __construct_at_6c8e(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e {
    #[inline]
    pub unsafe fn construct_f5e0(
        p1: __Cr_allocator_shared_ptr_TestInfo_6a51f,
        __p: *mut __Cr_shared_ptr_TestInfo_292c7,
        __args: *mut ParameterizedTestSuiteInfo_9591_TestInfo,
    ) {
        __construct_at_7457(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0 {
    #[inline]
    pub unsafe fn construct_abcd(
        p1: __Cr_allocator_shared_ptr_TestInfo_cb8e5,
        __p: *mut __Cr_shared_ptr_TestInfo_b1149,
        __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_TestInfo,
    ) {
        __construct_at_eee7(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396 {
    #[inline]
    pub unsafe fn construct_7520(
        p1: __Cr_allocator_shared_ptr_TestInfo_57e34,
        __p: *mut __Cr_shared_ptr_TestInfo_58c94,
        __args: *mut ParameterizedTestSuiteInfo_cc61_TestInfo,
    ) {
        __construct_at_418a(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c {
    #[inline]
    pub unsafe fn construct_61e3(
        p1: __Cr_allocator_shared_ptr_TestInfo_2511b,
        __p: *mut __Cr_shared_ptr_TestInfo_47978,
        __args: *mut ParameterizedTestSuiteInfo_1ec9_TestInfo,
    ) {
        __construct_at_03e7(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e {
    #[inline]
    pub unsafe fn construct_a9f3(
        p1: __Cr_allocator_shared_ptr_TestInfo_9aaa4,
        __p: *mut __Cr_shared_ptr_TestInfo_a4fb9,
        __args: *mut ParameterizedTestSuiteInfo_f291_TestInfo,
    ) {
        __construct_at_34af(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21 {
    #[inline]
    pub unsafe fn construct_bdea(
        p1: __Cr_allocator_shared_ptr_TestInfo_094b5,
        __p: *mut __Cr_shared_ptr_TestInfo_8fbc1,
        __args: *mut ParameterizedTestSuiteInfo_d5b8_TestInfo,
    ) {
        __construct_at_41a3(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b {
    #[inline]
    pub unsafe fn construct_bd2f(
        p1: __Cr_allocator_shared_ptr_TestInfo_6ce2e,
        __p: *mut __Cr_shared_ptr_TestInfo_acf37,
        __args: *mut ParameterizedTestSuiteInfo_e542_TestInfo,
    ) {
        __construct_at_fe13(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51 {
    #[inline]
    pub unsafe fn construct_827b(
        p1: __Cr_allocator_shared_ptr_TestInfo_14141,
        __p: *mut __Cr_shared_ptr_TestInfo_e733f,
        __args: *mut ParameterizedTestSuiteInfo_6b70_TestInfo,
    ) {
        __construct_at_8460(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5 {
    #[inline]
    pub unsafe fn construct_e162(
        p1: __Cr_allocator_shared_ptr_TestInfo_1d3bc,
        __p: *mut __Cr_shared_ptr_TestInfo_906d9,
        __args: *mut ParameterizedTestSuiteInfo_a031_TestInfo,
    ) {
        __construct_at_0528(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542 {
    #[inline]
    pub unsafe fn construct_c9f5(
        p1: __Cr_allocator_shared_ptr_TestInfo_69515,
        __p: *mut __Cr_shared_ptr_TestInfo_36875,
        __args: *mut ParameterizedTestSuiteInfo_35d5_TestInfo,
    ) {
        __construct_at_0f16(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621 {
    #[inline]
    pub unsafe fn construct_48f6(
        p1: __Cr_allocator_shared_ptr_TestInfo_77cfb,
        __p: *mut __Cr_shared_ptr_TestInfo_ac99e,
        __args: *mut ParameterizedTestSuiteInfo_86e2_TestInfo,
    ) {
        __construct_at_bcb0(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236 {
    #[inline]
    pub unsafe fn construct_7ea4(
        p1: __Cr_allocator_shared_ptr_TestInfo_ded6c,
        __p: *mut __Cr_shared_ptr_TestInfo_d00de,
        __args: *mut ParameterizedTestSuiteInfo_ab71_TestInfo,
    ) {
        __construct_at_e330(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421 {
    #[inline]
    pub unsafe fn construct_ff3d(
        p1: __Cr_allocator_shared_ptr_TestInfo_f08de,
        __p: *mut __Cr_shared_ptr_TestInfo_03b8b,
        __args: *mut ParameterizedTestSuiteInfo_6818_TestInfo,
    ) {
        __construct_at_3fbc(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71 {
    #[inline]
    pub unsafe fn construct_9001(
        p1: __Cr_allocator_shared_ptr_TestInfo_03c28,
        __p: *mut __Cr_shared_ptr_TestInfo_f29e3,
        __args: *mut ParameterizedTestSuiteInfo_ee71_TestInfo,
    ) {
        __construct_at_2d12(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79 {
    #[inline]
    pub unsafe fn construct_2501(
        p1: __Cr_allocator_shared_ptr_TestInfo_626b4,
        __p: *mut __Cr_shared_ptr_TestInfo_01db1,
        __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_TestInfo,
    ) {
        __construct_at_0a21(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811 {
    #[inline]
    pub unsafe fn construct_2ed1(
        p1: __Cr_allocator_shared_ptr_TestInfo_dd6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_26190,
        __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_TestInfo,
    ) {
        __construct_at_bdfe(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686 {
    #[inline]
    pub unsafe fn construct_228c(
        p1: __Cr_allocator_shared_ptr_TestInfo_c9bd9,
        __p: *mut __Cr_shared_ptr_TestInfo_99cfa,
        __args: *mut ParameterizedTestSuiteInfo_9090_TestInfo,
    ) {
        __construct_at_b108(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e {
    #[inline]
    pub unsafe fn construct_9952(
        p1: __Cr_allocator_shared_ptr_TestInfo_01699,
        __p: *mut __Cr_shared_ptr_TestInfo_9a36f,
        __args: *mut ParameterizedTestSuiteInfo_e22d_TestInfo,
    ) {
        __construct_at_0734(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed {
    #[inline]
    pub unsafe fn construct_233f(
        p1: __Cr_allocator_shared_ptr_TestInfo_d9503,
        __p: *mut __Cr_shared_ptr_TestInfo_89a4d,
        __args: *mut ParameterizedTestSuiteInfo_8d2e_TestInfo,
    ) {
        __construct_at_6583(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e {
    #[inline]
    pub unsafe fn construct_c258(
        p1: __Cr_allocator_shared_ptr_TestInfo_e0e62,
        __p: *mut __Cr_shared_ptr_TestInfo_22a01,
        __args: *mut ParameterizedTestSuiteInfo_03b1_TestInfo,
    ) {
        __construct_at_531e(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769 {
    #[inline]
    pub unsafe fn construct_8a29(
        p1: __Cr_allocator_shared_ptr_TestInfo_fb6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_b693c,
        __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_TestInfo,
    ) {
        __construct_at_104d(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c {
    #[inline]
    pub unsafe fn construct_0df1(
        p1: __Cr_allocator_shared_ptr_TestInfo_5f218,
        __p: *mut __Cr_shared_ptr_TestInfo_42626,
        __args: *mut ParameterizedTestSuiteInfo_b4c7_TestInfo,
    ) {
        __construct_at_d342(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b {
    #[inline]
    pub unsafe fn construct_15bf(
        p1: __Cr_allocator_shared_ptr_TestInfo_0f17a,
        __p: *mut __Cr_shared_ptr_TestInfo_4a05c,
        __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_TestInfo,
    ) {
        __construct_at_e66e(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee {
    #[inline]
    pub unsafe fn construct_8a23(
        p1: __Cr_allocator_shared_ptr_TestInfo_37044,
        __p: *mut __Cr_shared_ptr_TestInfo_012c5,
        __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_TestInfo,
    ) {
        __construct_at_dced(__p, __args);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_i8_ptr_ref_0_allocator_string_ref_string_ptr_i8_ptr_ref_361_b58ae(
        p1: allocator_string,
        __p: *mut string,
        __args: *mut i8,
    ) {
        __construct_at_string_i8_ptr_ref_string_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_string_view {
    #[inline]
    pub unsafe fn construct_string_view_0(p1: allocator_string_view, __p: *mut string_view) {
        __construct_at_string_view_string_view_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_string_view_raw_view_ref_0(
        p1: allocator_string_view,
        __p: *mut string_view,
        __args: Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
    ) {
        __construct_at_string_view_3334(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_bool_bool {
    #[inline]
    pub unsafe fn construct_tuple_bool_bool_e185(
        p1: allocator_tuple_bool_bool,
        __p: *mut tuple_bool_bool,
        __args: bool,
        __args_4: bool,
    ) {
        __construct_at_tuple_bool_bool_e22f(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_tuple_bool {
    #[inline]
    pub unsafe fn construct_tuple_bool_tuple_bool_ref_0(
        p1: allocator_tuple_bool,
        __p: *mut tuple_bool,
        __args: tuple_bool,
    ) {
        __construct_at_tuple_bool_eada(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_bool_tuple_bool_0(
        p1: allocator_tuple_bool,
        __p: *mut tuple_bool,
        __args: tuple_bool,
    ) {
        __construct_at_tuple_bool_f9d7(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn construct_tuple_i8_tuple_i8_ref_0(p1: allocator_tuple_i8, __p: *mut tuple_i8, __args: tuple_i8) {
        __construct_at_tuple_i8_df9b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_i8_tuple_i8_0(p1: allocator_tuple_i8, __p: *mut tuple_i8, __args: tuple_i8) {
        __construct_at_tuple_i8_tuple_i8_tuple_i8_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn construct_ed3f(
        p1: allocator_tuple_const_i8_ptr_i32,
        __p: *mut tuple_const_i8_ptr_i32,
        __args: tuple_const_i8_ptr_i32,
    ) {
        __construct_at_3e2d(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_f64 {
    #[inline]
    pub unsafe fn construct_tuple_f64_tuple_f64_ref_0(p1: allocator_tuple_f64, __p: *mut tuple_f64, __args: tuple_f64) {
        __construct_at_tuple_f64_da15(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_f64_tuple_f64_0(p1: allocator_tuple_f64, __p: *mut tuple_f64, __args: tuple_f64) {
        __construct_at_tuple_f64_b5b5(__p, __args);
    }
}

impl allocator_traits_f9ec {
    #[inline]
    pub unsafe fn construct_fd2b(
        p1: allocator_df65,
        __p: *mut tuple_CopyableAny_7dda,
        __args: *const tuple_CopyableAny_7dda,
    ) {
        __construct_at_e705(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6e28(
        p1: allocator_df65,
        __p: *mut tuple_CopyableAny_7dda,
        __args: *mut tuple_CopyableAny_7dda,
    ) {
        __construct_at_52ee(__p, __args);
    }
}

impl allocator_traits_c6ee {
    #[inline]
    pub unsafe fn construct_06de(
        p1: allocator_0c54,
        __p: *mut tuple_CopyableAny_aefe,
        __args: *const tuple_CopyableAny_aefe,
    ) {
        __construct_at_581c(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7fc9(
        p1: allocator_0c54,
        __p: *mut tuple_CopyableAny_aefe,
        __args: *mut tuple_CopyableAny_aefe,
    ) {
        __construct_at_98df(__p, __args);
    }
}

impl allocator_traits_c2ef {
    #[inline]
    pub unsafe fn construct_d7bd(
        p1: allocator_tuple_CopyableAny_CopyableAny,
        __p: *mut tuple_CopyableAny_CopyableAny,
        __args: *const tuple_CopyableAny_CopyableAny,
    ) {
        __construct_at_6486(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_584c(
        p1: allocator_tuple_CopyableAny_CopyableAny,
        __p: *mut tuple_CopyableAny_CopyableAny,
        __args: *mut tuple_CopyableAny_CopyableAny,
    ) {
        __construct_at_0886(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn construct_76cd(
        p1: allocator_tuple_CopyableAny,
        __p: *mut tuple_CopyableAny,
        __args: *const tuple_CopyableAny,
    ) {
        __construct_at_d216(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7c63(
        p1: allocator_tuple_CopyableAny,
        __p: *mut tuple_CopyableAny,
        __args: *mut tuple_CopyableAny,
    ) {
        __construct_at_5248(__p, __args);
    }
}

impl allocator_traits_7765 {
    #[inline]
    pub unsafe fn construct_716b(p1: allocator_a6e7, __p: *mut tuple_b38f, __args: *const tuple_b38f) {
        __construct_at_8cdc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5d11(p1: allocator_a6e7, __p: *mut tuple_b38f, __args: *mut tuple_b38f) {
        __construct_at_bd12(__p, __args);
    }
}

impl allocator_traits_a6b7 {
    #[inline]
    pub unsafe fn construct_dadf(p1: allocator_cd9a, __p: *mut tuple_1705, __args: *const tuple_1705) {
        __construct_at_464e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ad11(p1: allocator_cd9a, __p: *mut tuple_1705, __args: *mut tuple_1705) {
        __construct_at_642a(__p, __args);
    }
}

impl allocator_traits_802f {
    #[inline]
    pub unsafe fn construct_0676(p1: allocator_d5ef, __p: *mut tuple_c20e, __args: *const tuple_c20e) {
        __construct_at_2592(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b9fd(p1: allocator_d5ef, __p: *mut tuple_c20e, __args: *mut tuple_c20e) {
        __construct_at_8414(__p, __args);
    }
}

impl allocator_traits_4b9e {
    #[inline]
    pub unsafe fn construct_351a(p1: allocator_b739, __p: *mut tuple_5abf, __args: *const tuple_5abf) {
        __construct_at_3cc1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d008(p1: allocator_b739, __p: *mut tuple_5abf, __args: *mut tuple_5abf) {
        __construct_at_496e(__p, __args);
    }
}

impl allocator_traits_c2b1 {
    #[inline]
    pub unsafe fn construct_00d0(p1: allocator_7c77, __p: *mut tuple_8723, __args: *const tuple_8723) {
        __construct_at_c735(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_02db(p1: allocator_7c77, __p: *mut tuple_8723, __args: *mut tuple_8723) {
        __construct_at_5ffd(__p, __args);
    }
}

impl allocator_traits_9f84 {
    #[inline]
    pub unsafe fn construct_140f(p1: allocator_2225, __p: *mut tuple_59c5, __args: *const tuple_59c5) {
        __construct_at_0d6e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6b42(p1: allocator_2225, __p: *mut tuple_59c5, __args: *mut tuple_59c5) {
        __construct_at_66d8(__p, __args);
    }
}

impl allocator_traits_ecd2 {
    #[inline]
    pub unsafe fn construct_a095(p1: allocator_2503, __p: *mut tuple_cefd, __args: *const tuple_cefd) {
        __construct_at_14c6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_87c5(p1: allocator_2503, __p: *mut tuple_cefd, __args: *mut tuple_cefd) {
        __construct_at_f776(__p, __args);
    }
}

impl allocator_traits_f7e8 {
    #[inline]
    pub unsafe fn construct_1e58(p1: allocator_36b4, __p: *mut tuple_225c, __args: *const tuple_225c) {
        __construct_at_c256(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ae55(p1: allocator_36b4, __p: *mut tuple_225c, __args: *mut tuple_225c) {
        __construct_at_44b6(__p, __args);
    }
}

impl allocator_traits_356e {
    #[inline]
    pub unsafe fn construct_dbc5(p1: allocator_7137, __p: *mut tuple_292b, __args: *const tuple_292b) {
        __construct_at_ed96(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9777(p1: allocator_7137, __p: *mut tuple_292b, __args: *mut tuple_292b) {
        __construct_at_dede(__p, __args);
    }
}

impl allocator_traits_24e9 {
    #[inline]
    pub unsafe fn construct_a8fa(
        p1: allocator_tuple_ElementOfImplCorpusType_u8,
        __p: *mut tuple_ElementOfImplCorpusType_u8,
        __args: tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_3e42(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1063(
        p1: allocator_tuple_ElementOfImplCorpusType_u8,
        __p: *mut tuple_ElementOfImplCorpusType_u8,
        __args: tuple_ElementOfImplCorpusType_u8,
    ) {
        __construct_at_d948(__p, __args);
    }
}

impl allocator_traits_c93b {
    #[inline]
    pub unsafe fn construct_c72a(
        p1: allocator_tuple_ElementOfImplCorpusType,
        __p: *mut tuple_ElementOfImplCorpusType,
        __args: tuple_ElementOfImplCorpusType,
    ) {
        __construct_at_71d6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_861c(
        p1: allocator_tuple_ElementOfImplCorpusType,
        __p: *mut tuple_ElementOfImplCorpusType,
        __args: tuple_ElementOfImplCorpusType,
    ) {
        __construct_at_72bf(__p, __args);
    }
}

impl allocator_traits_1aef {
    #[inline]
    pub unsafe fn construct_ba98(
        p1: allocator_dc00,
        __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __args: *const tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __construct_at_3b9e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ddfa(
        p1: allocator_dc00,
        __p: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __args: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        __construct_at_c02f(__p, __args);
    }
}

impl allocator_traits_c21a {
    #[inline]
    pub unsafe fn construct_143e(
        p1: allocator_tuple_i32_i32_tuple_i32,
        __p: *mut tuple_i32_i32_tuple_i32,
        __args: tuple_i32_i32_tuple_i32,
    ) {
        __construct_at_d11b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d66b(
        p1: allocator_tuple_i32_i32_tuple_i32,
        __p: *mut tuple_i32_i32_tuple_i32,
        __args: tuple_i32_i32_tuple_i32,
    ) {
        __construct_at_faa8(__p, __args);
    }
}

impl allocator_traits_fdee {
    #[inline]
    pub unsafe fn construct_bdc1(
        p1: allocator_tuple_i32_i32_vector_u8_bool,
        __p: *mut tuple_i32_i32_vector_u8_bool,
        __args: *const tuple_i32_i32_vector_u8_bool,
    ) {
        __construct_at_7937(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d57c(
        p1: allocator_tuple_i32_i32_vector_u8_bool,
        __p: *mut tuple_i32_i32_vector_u8_bool,
        __args: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __construct_at_d6fa(__p, __args);
    }
}

impl allocator_traits_7082 {
    #[inline]
    pub unsafe fn construct_8d88(
        p1: allocator_tuple_i32_i32_vector_u8,
        __p: *mut tuple_i32_i32_vector_u8,
        __args: *const tuple_i32_i32_vector_u8,
    ) {
        __construct_at_831d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1950(
        p1: allocator_tuple_i32_i32_vector_u8,
        __p: *mut tuple_i32_i32_vector_u8,
        __args: *mut tuple_i32_i32_vector_u8,
    ) {
        __construct_at_27f4(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_i32_TestCaseData {
    #[inline]
    pub unsafe fn construct_bc89(
        p1: allocator_tuple_i32_TestCaseData,
        __p: *mut tuple_i32_TestCaseData,
        __args: i32,
        __args_4: *const TestCaseData,
    ) {
        __construct_at_c03a(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_tuple_i32 {
    #[inline]
    pub unsafe fn construct_tuple_i32_tuple_i32_ref_0(p1: allocator_tuple_i32, __p: *mut tuple_i32, __args: tuple_i32) {
        __construct_at_tuple_i32_2d22(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_i32_tuple_i32_0(p1: allocator_tuple_i32, __p: *mut tuple_i32, __args: tuple_i32) {
        __construct_at_tuple_i32_f242(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn construct_c2e2(
        p1: allocator_tuple_array_i32_4,
        __p: *mut tuple_array_i32_4,
        __args: tuple_array_i32_4,
    ) {
        __construct_at_88aa(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2800(
        p1: allocator_tuple_array_i32_4,
        __p: *mut tuple_array_i32_4,
        __args: tuple_array_i32_4,
    ) {
        __construct_at_60b4(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn construct_1c55(
        p1: allocator_tuple_list_CopyableAny,
        __p: *mut tuple_list_CopyableAny,
        __args: *const tuple_list_CopyableAny,
    ) {
        __construct_at_05e4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b520(
        p1: allocator_tuple_list_CopyableAny,
        __p: *mut tuple_list_CopyableAny,
        __args: *mut tuple_list_CopyableAny,
    ) {
        __construct_at_3918(__p, __args);
    }
}

impl allocator_traits_2800 {
    #[inline]
    pub unsafe fn construct_5f79(
        p1: allocator_tuple_list_i32_list_i32,
        __p: *mut tuple_list_i32_list_i32,
        __args: *const tuple_list_i32_list_i32,
    ) {
        __construct_at_c36b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9d9e(
        p1: allocator_tuple_list_i32_list_i32,
        __p: *mut tuple_list_i32_list_i32,
        __args: *mut tuple_list_i32_list_i32,
    ) {
        __construct_at_70e9(__p, __args);
    }
}

impl allocator_traits_453f {
    #[inline]
    pub unsafe fn construct_835a(p1: allocator_d7fb, __p: *mut tuple_fff1, __args: *const tuple_fff1) {
        __construct_at_dc28(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_7269(p1: allocator_d7fb, __p: *mut tuple_fff1, __args: *mut tuple_fff1) {
        __construct_at_8e0e(__p, __args);
    }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn construct_7f51(
        p1: allocator_24fb,
        __p: *mut tuple_list_tuple_string_CopyableAny,
        __args: *const tuple_list_tuple_string_CopyableAny,
    ) {
        __construct_at_6bcc(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_96aa(
        p1: allocator_24fb,
        __p: *mut tuple_list_tuple_string_CopyableAny,
        __args: *mut tuple_list_tuple_string_CopyableAny,
    ) {
        __construct_at_0410(__p, __args);
    }
}

impl allocator_traits_a4e9 {
    #[inline]
    pub unsafe fn construct_ee7e(p1: allocator_dde4, __p: *mut tuple_4b37, __args: *const tuple_4b37) {
        __construct_at_dfa6(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3a1b(p1: allocator_dde4, __p: *mut tuple_4b37, __args: *mut tuple_4b37) {
        __construct_at_886e(__p, __args);
    }
}

impl allocator_traits_7e6f {
    #[inline]
    pub unsafe fn construct_600d(p1: allocator_07af, __p: *mut tuple_7018, __args: *const tuple_7018) {
        __construct_at_dd64(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2385(p1: allocator_07af, __p: *mut tuple_7018, __args: *mut tuple_7018) {
        __construct_at_094c(__p, __args);
    }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn construct_cbbc(p1: allocator_1f0c, __p: *mut tuple_a178, __args: *const tuple_a178) {
        __construct_at_fc5e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8106(p1: allocator_1f0c, __p: *mut tuple_a178, __args: *mut tuple_a178) {
        __construct_at_1cd8(__p, __args);
    }
}

impl allocator_traits_058e {
    #[inline]
    pub unsafe fn construct_0339(p1: allocator_4b70, __p: *mut tuple_5bd2, __args: *const tuple_5bd2) {
        __construct_at_507a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0268(p1: allocator_4b70, __p: *mut tuple_5bd2, __args: *mut tuple_5bd2) {
        __construct_at_8e46(__p, __args);
    }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn construct_0b1d(p1: allocator_63d3, __p: *mut tuple_44cc, __args: *const tuple_44cc) {
        __construct_at_bee4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_70b4(p1: allocator_63d3, __p: *mut tuple_44cc, __args: *mut tuple_44cc) {
        __construct_at_6290(__p, __args);
    }
}

impl allocator_traits_8f5b {
    #[inline]
    pub unsafe fn construct_b5f0(
        p1: allocator_tuple_string_CopyableAny,
        __p: *mut tuple_string_CopyableAny,
        __args: *const tuple_string_CopyableAny,
    ) {
        __construct_at_985a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0b65(
        p1: allocator_tuple_string_CopyableAny,
        __p: *mut tuple_string_CopyableAny,
        __args: *mut tuple_string_CopyableAny,
    ) {
        __construct_at_df13(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_string_string {
    #[inline]
    pub unsafe fn construct_cd9a(
        p1: allocator_tuple_string_string,
        __p: *mut tuple_string_string,
        __args: *const tuple_string_string,
    ) {
        __construct_at_319a(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_43d0(
        p1: allocator_tuple_string_string,
        __p: *mut tuple_string_string,
        __args: *mut tuple_string_string,
    ) {
        __construct_at_6d8f(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_string {
    #[inline]
    pub unsafe fn construct_tuple_string_tuple_string_ref_0(
        p1: allocator_tuple_string,
        __p: *mut tuple_string,
        __args: *const tuple_string,
    ) {
        __construct_at_tuple_string_5ab0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_string_string_0(
        p1: allocator_tuple_string,
        __p: *mut tuple_string,
        __args: *mut string,
    ) {
        __construct_at_tuple_string_4be1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_string_tuple_string_0(
        p1: allocator_tuple_string,
        __p: *mut tuple_string,
        __args: *mut tuple_string,
    ) {
        __construct_at_tuple_string_8358(__p, __args);
    }
}

impl allocator_traits_d037 {
    #[inline]
    pub unsafe fn construct_1705(p1: allocator_2c53, __p: *mut tuple_8356, __args: *const tuple_8356) {
        __construct_at_bbc0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2bb8(p1: allocator_2c53, __p: *mut tuple_8356, __args: *mut tuple_8356) {
        __construct_at_95ed(__p, __args);
    }
}

impl allocator_traits_f319 {
    #[inline]
    pub unsafe fn construct_2368(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut tuple_tuple_CopyableAny,
        __args: *const tuple_tuple_CopyableAny,
    ) {
        __construct_at_b799(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_717e(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut tuple_tuple_CopyableAny,
        __args: *mut tuple_tuple_CopyableAny,
    ) {
        __construct_at_b0ed(__p, __args);
    }
}

impl allocator_traits_6c44 {
    #[inline]
    pub unsafe fn construct_6fb1(
        p1: allocator_419f,
        __p: *mut tuple_tuple_ElementOfImplCorpusType,
        __args: tuple_tuple_ElementOfImplCorpusType,
    ) {
        __construct_at_25ed(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6398(
        p1: allocator_419f,
        __p: *mut tuple_tuple_ElementOfImplCorpusType,
        __args: tuple_tuple_ElementOfImplCorpusType,
    ) {
        __construct_at_b5bd(__p, __args);
    }
}

impl __Cr_allocator_traits_f702_ff702 {
    #[inline]
    pub unsafe fn construct_e241(p1: allocator_2ed2, __p: *mut tuple_59d1, __args: *const tuple_59d1) {
        __construct_at_0cee(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d6af(p1: allocator_2ed2, __p: *mut tuple_59d1, __args: *mut tuple_59d1) {
        __construct_at_7898(__p, __args);
    }
}

impl allocator_traits_1ab5 {
    #[inline]
    pub unsafe fn construct_99d4(p1: allocator_2980, __p: *mut tuple_07ea, __args: *const tuple_07ea) {
        __construct_at_e32f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6eb5(p1: allocator_2980, __p: *mut tuple_07ea, __args: *mut tuple_07ea) {
        __construct_at_2c04(__p, __args);
    }
}

impl allocator_traits_7b2e {
    #[inline]
    pub unsafe fn construct_4729(p1: allocator_356a, __p: *mut tuple_e895, __args: tuple_e895) {
        __construct_at_5053(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_976c(p1: allocator_356a, __p: *mut tuple_e895, __args: tuple_e895) {
        __construct_at_fb67(__p, __args);
    }
}

impl allocator_traits_450d {
    #[inline]
    pub unsafe fn construct_0b69(p1: allocator_72b9, __p: *mut tuple_7caf, __args: *const tuple_7caf) {
        __construct_at_2d78(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f411(p1: allocator_72b9, __p: *mut tuple_7caf, __args: *mut tuple_7caf) {
        __construct_at_66a4(__p, __args);
    }
}

impl allocator_traits_89aa {
    #[inline]
    pub unsafe fn construct_ff0b(p1: allocator_11ad, __p: *mut tuple_8365, __args: *const tuple_8365) {
        __construct_at_14e7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4d29(p1: allocator_11ad, __p: *mut tuple_8365, __args: *mut tuple_8365) {
        __construct_at_7031(__p, __args);
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn construct_0e9b(p1: allocator_cdb2, __p: *mut tuple_d73d, __args: *const tuple_d73d) {
        __construct_at_dff1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fafb(p1: allocator_cdb2, __p: *mut tuple_d73d, __args: *mut tuple_d73d) {
        __construct_at_b755(__p, __args);
    }
}

impl allocator_traits_74ff {
    #[inline]
    pub unsafe fn construct_ae15(p1: allocator_d625, __p: *mut tuple_f893, __args: *const tuple_f893) {
        __construct_at_23af(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_134a(p1: allocator_d625, __p: *mut tuple_f893, __args: *mut tuple_f893) {
        __construct_at_3684(__p, __args);
    }
}

impl allocator_traits_b623 {
    #[inline]
    pub unsafe fn construct_d4bf(
        p1: allocator_tuple_variant_Flag_Flag,
        __p: *mut tuple_variant_Flag_Flag,
        __args: tuple_variant_Flag_Flag,
    ) {
        __construct_at_6b56(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f1bb(
        p1: allocator_tuple_variant_Flag_Flag,
        __p: *mut tuple_variant_Flag_Flag,
        __args: tuple_variant_Flag_Flag,
    ) {
        __construct_at_d9b1(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn construct_7829(
        p1: allocator_tuple_vector_i32_i32,
        __p: *mut tuple_vector_i32_i32,
        __args: *const tuple_vector_i32_i32,
    ) {
        __construct_at_4c10(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_2ce7(
        p1: allocator_tuple_vector_i32_i32,
        __p: *mut tuple_vector_i32_i32,
        __args: *mut tuple_vector_i32_i32,
    ) {
        __construct_at_be10(__p, __args);
    }
}

impl allocator_traits_40bb {
    #[inline]
    pub unsafe fn construct_1711(
        p1: allocator_tuple_u8_ElementOfImplCorpusType,
        __p: *mut tuple_u8_ElementOfImplCorpusType,
        __args: tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_2ad4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8a71(
        p1: allocator_tuple_u8_ElementOfImplCorpusType,
        __p: *mut tuple_u8_ElementOfImplCorpusType,
        __args: tuple_u8_ElementOfImplCorpusType,
    ) {
        __construct_at_5696(__p, __args);
    }
}

impl allocator_traits_allocator_tuple_u32 {
    #[inline]
    pub unsafe fn construct_tuple_u32_tuple_u32_ref_0(p1: allocator_tuple_u32, __p: *mut tuple_u32, __args: tuple_u32) {
        __construct_at_tuple_u32_b9c8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_tuple_u32_tuple_u32_0(p1: allocator_tuple_u32, __p: *mut tuple_u32, __args: tuple_u32) {
        __construct_at_tuple_u32_a918(__p, __args);
    }
}

impl allocator_traits_4ef2 {
    #[inline]
    pub unsafe fn construct_00a3(
        p1: allocator_c8d9,
        __p: *mut tuple_d5eb,
        __args: MachineRepresentation,
        __args_4: tuple_016c,
    ) {
        __construct_at_b673(__p, __args, __args_4);
    }
}

impl allocator_traits_dc33 {
    #[inline]
    pub unsafe fn construct_a1dd(
        p1: allocator_60f0,
        __p: *mut tuple_ce01,
        __args: MachineRepresentation,
        __args_4: MachineType,
    ) {
        __construct_at_dd81(__p, __args, __args_4);
    }
}

impl allocator_traits_44ff {
    #[inline]
    pub unsafe fn construct_de21(
        p1: allocator_9f39,
        __p: *mut tuple_016c,
        __args: MachineRepresentation,
        __args_4: WriteBarrierKind,
    ) {
        __construct_at_c144(__p, __args, __args_4);
    }
}

impl allocator_traits_bc71 {
    #[inline]
    pub unsafe fn construct_1d0d(
        p1: allocator_tuple_ParameterType_i32,
        __p: *mut tuple_ParameterType_i32,
        __args: ParameterType,
        __args_4: i32,
    ) {
        __construct_at_53cb(__p, __args, __args_4);
    }
}

impl allocator_traits_8407 {
    #[inline]
    pub unsafe fn construct_f2a4(
        p1: allocator_tuple_ValueType_bool_SharedFlag,
        __p: *mut tuple_ValueType_bool_SharedFlag,
        __args: ValueType,
        __args_4: bool,
        __args_5: SharedFlag,
    ) {
        __construct_at_8d1e(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_57b1 {
    #[inline]
    pub unsafe fn construct_3d3d(
        p1: allocator_tuple_ValueType_SharedFlag,
        __p: *mut tuple_ValueType_SharedFlag,
        __args: ValueType,
        __args_4: SharedFlag,
    ) {
        __construct_at_c6d6(__p, __args, __args_4);
    }
}

impl allocator_traits_43a1 {
    #[inline]
    pub unsafe fn construct_unique_ptr_MutexTestThread_0(
        p1: allocator_unique_ptr_MutexTestThread,
        __p: *mut unique_ptr_MutexTestThread,
    ) {
        __construct_at_096c(__p);
    }
}

impl allocator_traits_1cb2 {
    #[inline]
    pub unsafe fn construct_6c03(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_b43ea,
    ) {
        __construct_at_cf38(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_f65c(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_e458b,
    ) {
        __construct_at_9476(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9483(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut __Cr_unique_ptr_CompactableCustomSpace_f9513,
    ) {
        __construct_at_42b0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5a54(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CompactableCustomSpaceForSampler,
    ) {
        __construct_at_ec01(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_b5c0(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpace1,
    ) {
        __construct_at_1dda(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ba0a(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpace2,
    ) {
        __construct_at_842b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3c88(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_CustomSpaceForTest,
    ) {
        __construct_at_b9c3(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_bd59(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_DefaultCompactableCustomSpace,
    ) {
        __construct_at_a3d2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_82bb(
        p1: allocator_unique_ptr_CustomSpaceBase,
        __p: *mut unique_ptr_CustomSpaceBase,
        __args: *mut unique_ptr_NotCompactableCustomSpace,
    ) {
        __construct_at_9f43(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn construct_622f(
        p1: allocator_unique_ptr_u8_array,
        __p: *mut unique_ptr_u8_array,
        __args: *mut unique_ptr_u8_array,
    ) {
        __construct_at_ef9a(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn construct_unique_ptr_u32_unique_ptr_u32_0(
        p1: allocator_unique_ptr_u32,
        __p: *mut unique_ptr_u32,
        __args: *mut unique_ptr_u32,
    ) {
        __construct_at_unique_ptr_u32_c425(__p, __args);
    }
}

impl allocator_traits_0caa {
    #[inline]
    pub unsafe fn construct_4512(
        p1: allocator_unique_ptr_DeserializeThread,
        __p: *mut unique_ptr_DeserializeThread,
        __args: *mut unique_ptr_DeserializeThread,
    ) {
        __construct_at_0242(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn construct_db64(
        p1: allocator_unique_ptr_MergeThread,
        __p: *mut unique_ptr_MergeThread,
        __args: *mut unique_ptr_MergeThread,
    ) {
        __construct_at_8846(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn construct_44a9(
        p1: allocator_unique_ptr_CachedData,
        __p: *mut unique_ptr_CachedData,
        __args: *mut ScriptCompiler_CachedData,
    ) {
        __construct_at_c313(__p, __args);
    }
}

impl allocator_traits_e705 {
    #[inline]
    pub unsafe fn construct_36ef(
        p1: allocator_unique_ptr_ConsumeCodeCacheTask,
        __p: *mut unique_ptr_ConsumeCodeCacheTask,
        __args: *mut unique_ptr_ConsumeCodeCacheTask,
    ) {
        __construct_at_5383(__p, __args);
    }
}

impl allocator_traits_8cbf {
    #[inline]
    pub unsafe fn construct_0a51(
        p1: allocator_a669,
        __p: *mut unique_ptr_ConcurrentAllocationThread,
        __args: *mut unique_ptr_ConcurrentAllocationThread,
    ) {
        __construct_at_4c03(__p, __args);
    }
}

impl allocator_traits_66da {
    #[inline]
    pub unsafe fn construct_7486(
        p1: allocator_1dbf,
        __p: *mut unique_ptr_IdentityMapOnClientThread,
        __args: *mut unique_ptr_IdentityMapOnClientThread,
    ) {
        __construct_at_e1a6(__p, __args);
    }
}

impl allocator_traits_0af8 {
    #[inline]
    pub unsafe fn construct_c939(
        p1: allocator_unique_ptr_InfiniteLooperThread,
        __p: *mut unique_ptr_InfiniteLooperThread,
        __args: *mut unique_ptr_InfiniteLooperThread,
    ) {
        __construct_at_aa95(__p, __args);
    }
}

impl allocator_traits_1331 {
    #[inline]
    pub unsafe fn construct_5855(p1: allocator_1c93, __p: *mut unique_ptr_9903, __args: *mut unique_ptr_9903) {
        __construct_at_b69e(__p, __args);
    }
}

impl allocator_traits_44d4 {
    #[inline]
    pub unsafe fn construct_b632(
        p1: allocator_bedc,
        __p: *mut unique_ptr_SharedFixedArrayAllocationThread,
        __args: *mut unique_ptr_SharedFixedArrayAllocationThread,
    ) {
        __construct_at_aa3b(__p, __args);
    }
}

impl allocator_traits_610d {
    #[inline]
    pub unsafe fn construct_2122(p1: allocator_2981, __p: *mut unique_ptr_c5fa, __args: *mut unique_ptr_c5fa) {
        __construct_at_5848(__p, __args);
    }
}

impl allocator_traits_9488 {
    #[inline]
    pub unsafe fn construct_4cbd(
        p1: allocator_329d,
        __p: *mut unique_ptr_SharedMapSpaceAllocationThread,
        __args: *mut unique_ptr_SharedMapSpaceAllocationThread,
    ) {
        __construct_at_317a(__p, __args);
    }
}

impl allocator_traits_ca40 {
    #[inline]
    pub unsafe fn construct_48e6(
        p1: allocator_589b,
        __p: *mut unique_ptr_SharedOldSpaceAllocationThread,
        __args: *mut unique_ptr_SharedOldSpaceAllocationThread,
    ) {
        __construct_at_cbb9(__p, __args);
    }
}

impl allocator_traits_e258 {
    #[inline]
    pub unsafe fn construct_d68c(p1: allocator_d9a9, __p: *mut unique_ptr_6b6d, __args: *mut unique_ptr_6b6d) {
        __construct_at_5e52(__p, __args);
    }
}

impl allocator_traits_4ba0 {
    #[inline]
    pub unsafe fn construct_ab39(p1: allocator_e56d, __p: *mut unique_ptr_c1d7, __args: *mut unique_ptr_c1d7) {
        __construct_at_5e78(__p, __args);
    }
}

impl allocator_traits_a5fb {
    #[inline]
    pub unsafe fn construct_52ac(p1: allocator_ed8e, __p: *mut unique_ptr_b3bc, __args: *mut unique_ptr_b3bc) {
        __construct_at_671a(__p, __args);
    }
}

impl allocator_traits_7982 {
    #[inline]
    pub unsafe fn construct_9c19(
        p1: allocator_c7f2,
        __p: *mut unique_ptr_IsolateAllocatingThread,
        __args: *mut unique_ptr_IsolateAllocatingThread,
    ) {
        __construct_at_9a04(__p, __args);
    }
}

impl allocator_traits_a75e {
    #[inline]
    pub unsafe fn construct_dcd7(
        p1: allocator_8ccc,
        __p: *mut variant_i8_ElementOfImplCorpusType,
        __args: variant_i8_ElementOfImplCorpusType,
    ) {
        __construct_at_3a94(__p, __args);
    }
}

impl allocator_traits_fc9a {
    #[inline]
    pub unsafe fn construct_fb1c(
        p1: allocator_32cd,
        __p: *mut variant_CopyableAny_dc04,
        __args: *const variant_CopyableAny_dc04,
    ) {
        __construct_at_e5d5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_cfb8(
        p1: allocator_32cd,
        __p: *mut variant_CopyableAny_dc04,
        __args: *mut variant_CopyableAny_dc04,
    ) {
        __construct_at_f7cb(__p, __args);
    }
}

impl allocator_traits_b355 {
    #[inline]
    pub unsafe fn construct_abcb(
        p1: allocator_a290,
        __p: *mut variant_CopyableAny_f486,
        __args: *const variant_CopyableAny_f486,
    ) {
        __construct_at_79e9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_1d6a(
        p1: allocator_a290,
        __p: *mut variant_CopyableAny_f486,
        __args: *mut variant_CopyableAny_f486,
    ) {
        __construct_at_1f2c(__p, __args);
    }
}

impl allocator_traits_871c {
    #[inline]
    pub unsafe fn construct_9508(p1: allocator_6ab5, __p: *mut variant_ede0, __args: *const variant_ede0) {
        __construct_at_b886(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_832d(p1: allocator_6ab5, __p: *mut variant_ede0, __args: *mut variant_ede0) {
        __construct_at_fe76(__p, __args);
    }
}

impl allocator_traits_ff94 {
    #[inline]
    pub unsafe fn construct_6004(
        p1: allocator_39d9,
        __p: *mut variant_ElementOfImplCorpusType_i32,
        __args: variant_ElementOfImplCorpusType_i32,
    ) {
        __construct_at_c7ad(__p, __args);
    }
}

impl allocator_traits_7d3b {
    #[inline]
    pub unsafe fn construct_7c17(p1: allocator_aca7, __p: *mut variant_d3fa, __args: *const variant_d3fa) {
        __construct_at_397b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_d5f8(p1: allocator_aca7, __p: *mut variant_d3fa, __args: *mut variant_d3fa) {
        __construct_at_30f4(__p, __args);
    }
}

impl allocator_traits_ce48 {
    #[inline]
    pub unsafe fn construct_a138(p1: allocator_c0b9, __p: *mut variant_e1d0, __args: *const variant_e1d0) {
        __construct_at_6982(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a3a2(p1: allocator_c0b9, __p: *mut variant_e1d0, __args: *mut variant_e1d0) {
        __construct_at_e43f(__p, __args);
    }
}

impl allocator_traits_732b {
    #[inline]
    pub unsafe fn construct_74b3(
        p1: allocator_e7a9,
        __p: *mut variant_ElementOfImplCorpusType_u32,
        __args: variant_ElementOfImplCorpusType_u32,
    ) {
        __construct_at_5072(__p, __args);
    }
}

impl allocator_traits_9370 {
    #[inline]
    pub unsafe fn construct_3649(p1: allocator_d56d, __p: *mut variant_09ab, __args: *const variant_09ab) {
        __construct_at_0baa(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c8f2(p1: allocator_d56d, __p: *mut variant_09ab, __args: *mut variant_09ab) {
        __construct_at_44ce(__p, __args);
    }
}

impl allocator_traits_6ccf {
    #[inline]
    pub unsafe fn construct_f252(p1: allocator_856f, __p: *mut variant_00fe, __args: *const variant_00fe) {
        __construct_at_16d5(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_9bc9(p1: allocator_856f, __p: *mut variant_00fe, __args: *mut variant_00fe) {
        __construct_at_e4d1(__p, __args);
    }
}

impl allocator_traits_4df1 {
    #[inline]
    pub unsafe fn construct_6910(p1: allocator_1975, __p: *mut variant_37e9, __args: *const variant_37e9) {
        __construct_at_20c0(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fc2e(p1: allocator_1975, __p: *mut variant_37e9, __args: *mut variant_37e9) {
        __construct_at_5638(__p, __args);
    }
}

impl allocator_traits_a7eb {
    #[inline]
    pub unsafe fn construct_4077(p1: allocator_f876, __p: *mut variant_1f78, __args: *const variant_1f78) {
        __construct_at_ba1e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_8011(p1: allocator_f876, __p: *mut variant_1f78, __args: *mut variant_1f78) {
        __construct_at_e4e9(__p, __args);
    }
}

impl allocator_traits_allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn construct_a7fa(
        p1: allocator_variant_Flag_Flag,
        __p: *mut variant_Flag_Flag,
        __args: variant_Flag_Flag,
    ) {
        __construct_at_c7e3(__p, __args);
    }
}

impl allocator_traits_7df7 {
    #[inline]
    pub unsafe fn construct_367e(
        p1: allocator_vector_LastEdgeAndCounter,
        __p: *mut vector_LastEdgeAndCounter,
        __args: *const vector_LastEdgeAndCounter,
    ) {
        __construct_at_f864(__p, __args);
    }
}

impl allocator_traits_allocator_vector_bool {
    #[inline]
    pub unsafe fn construct_vector_bool_vector_bool_ref_0(
        p1: allocator_vector_bool,
        __p: *mut vector_bool,
        __args: *const vector_bool,
    ) {
        __construct_at_vector_bool_e42c(__p, __args);
    }
}

impl allocator_traits_allocator_vector_Edge {
    #[inline]
    pub unsafe fn construct_vector_Edge_vector_Edge_ref_0(
        p1: allocator_vector_Edge,
        __p: *mut vector_Edge,
        __args: *const vector_Edge,
    ) {
        __construct_at_vector_Edge_bde4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_vector_Edge_vector_Edge_0(
        p1: allocator_vector_Edge,
        __p: *mut vector_Edge,
        __args: *mut vector_Edge,
    ) {
        __construct_at_vector_Edge_7b2c(__p, __args);
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn construct_vector_i32_0(p1: allocator_vector_i32, __p: *mut vector_i32) {
        __construct_at_vector_i32_vector_i32_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_vector_i32_7807(
        p1: allocator_vector_i32,
        __p: *mut vector_i32,
        __args: *const i32,
        __args_4: *const i32,
    ) {
        __construct_at_vector_i32_be61(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_vector_i32_vector_i32_ref_0(
        p1: allocator_vector_i32,
        __p: *mut vector_i32,
        __args: *const vector_i32,
    ) {
        __construct_at_vector_i32_1986(__p, __args);
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn construct_vector_string_8655(
        p1: allocator_vector_string,
        __p: *mut vector_string,
        __args: *const vector_string,
    ) {
        __construct_at_vector_string_1d82(__p, __args);
    }
}

impl allocator_traits_allocator_vector_u16 {
    #[inline]
    pub unsafe fn construct_vector_u16_7d49(
        p1: allocator_vector_u16,
        __p: *mut __Cr_vector_u16_afb8d,
        __args: __Cr___wrap_iter_const_u16_ptr_b8fd7,
        __args_4: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    ) {
        __construct_at_vector_u16_6391(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_vector_u16_vector_u16_0(
        p1: allocator_vector_u16,
        __p: *mut __Cr_vector_u16_afb8d,
        __args: *mut __Cr_vector_u16_afb8d,
    ) {
        __construct_at_vector_u16_a8dc(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn construct_Matcher_i32_ref_953f(
        p1: allocator_Matcher_i32_ref,
        __p: *mut Matcher_i32_ref,
        __args: *mut Matcher_i32_ref,
    ) {
        __construct_at_Matcher_i32_ref_3620(__p, __args);
    }
}

impl allocator_traits_e9ea {
    #[inline]
    pub unsafe fn construct_360c(p1: allocator_6cb4, __p: *mut Matcher_f37d, __args: *mut Matcher_f37d) {
        __construct_at_6d58(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn construct_6d2c(
        p1: allocator_Matcher_string_ref,
        __p: *mut Matcher_string_ref,
        __args: *mut Matcher_string_ref,
    ) {
        __construct_at_81c9(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn construct_Matcher_u8_ref_Matcher_u8_ref_0(
        p1: allocator_Matcher_u8_ref,
        __p: *mut Matcher_u8_ref,
        __args: *mut Matcher_u8_ref,
    ) {
        __construct_at_Matcher_u8_ref_3995(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn construct_Matcher_u32_ref_f60e(
        p1: allocator_Matcher_u32_ref,
        __p: *mut Matcher_u32_ref,
        __args: *mut Matcher_u32_ref,
    ) {
        __construct_at_Matcher_u32_ref_9553(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn construct_Matcher_u16_ref_afae(
        p1: allocator_Matcher_u16_ref,
        __p: *mut Matcher_u16_ref,
        __args: *mut Matcher_u16_ref,
    ) {
        __construct_at_Matcher_u16_ref_a8f5(__p, __args);
    }
}

impl allocator_traits_867a {
    #[inline]
    pub unsafe fn construct_12a5(
        p1: allocator_Matcher_TryAbortResult_ref,
        __p: *mut Matcher_TryAbortResult_ref,
        __args: *mut Matcher_TryAbortResult_ref,
    ) {
        __construct_at_936e(__p, __args);
    }
}

impl allocator_traits_07c6 {
    #[inline]
    pub unsafe fn construct_0774(
        p1: allocator_Matcher_BasicBlock_ptr_ref,
        __p: *mut Matcher_BasicBlock_ptr_ref,
        __args: *mut Matcher_BasicBlock_ptr_ref,
    ) {
        __construct_at_827e(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn construct_Matcher_Node_ptr_cd36(
        p1: allocator_Matcher_Node_ptr,
        __p: *mut Matcher_Node_ptr,
        __args: *const Matcher_Node_ptr,
    ) {
        __construct_at_Matcher_Node_ptr_94a8(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Matcher_Node_ptr_2f10(
        p1: allocator_Matcher_Node_ptr,
        __p: *mut Matcher_Node_ptr,
        __args: *mut Matcher_Node_ptr,
    ) {
        __construct_at_Matcher_Node_ptr_3d90(__p, __args);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn construct_bf79(
        p1: allocator_Matcher_Node_ptr_ref,
        __p: *mut Matcher_Node_ptr_ref,
        __args: *mut Matcher_Node_ptr_ref,
    ) {
        __construct_at_53f4(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_12dd2,
        __p: *mut testing_OnceAction_fn_b5201,
        __args: *mut testing_OnceAction_fn_b5201,
    ) {
        __construct_at_OnceAction_fn_0b9f(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_a5e62 {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_01d1c,
        __p: *mut testing_OnceAction_fn_5842d,
        __args: *mut testing_OnceAction_fn_5842d,
    ) {
        __construct_at_OnceAction_fn_9110(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_551fb {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_c1490,
        __p: *mut testing_OnceAction_fn_9f2f6,
        __args: *mut testing_OnceAction_fn_9f2f6,
    ) {
        __construct_at_OnceAction_fn_dd4f(__p, __args);
    }
}

impl allocator_traits_39ba {
    #[inline]
    pub unsafe fn construct_ad04(
        p1: allocator_4941,
        __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
        __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    ) {
        __construct_at_edcb(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_9d6ef,
        __p: *mut testing_OnceAction_fn_0502b,
        __args: *mut testing_OnceAction_fn_0502b,
    ) {
        __construct_at_OnceAction_fn_cc48(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_2695a {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_55b5d,
        __p: *mut testing_OnceAction_fn_4c147,
        __args: *mut testing_OnceAction_fn_4c147,
    ) {
        __construct_at_OnceAction_fn_bdac(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_51569 {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_545b0,
        __p: *mut testing_OnceAction_fn_4ad44,
        __args: *mut testing_OnceAction_fn_4ad44,
    ) {
        __construct_at_OnceAction_fn_2554(__p, __args);
    }
}

impl allocator_traits_4c9d {
    #[inline]
    pub unsafe fn construct_6155(
        p1: allocator_e963,
        __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
        __args: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ) {
        __construct_at_fd3f(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_75a5a {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_9b26a,
        __p: *mut testing_OnceAction_fn_a9deb,
        __args: *mut testing_OnceAction_fn_a9deb,
    ) {
        __construct_at_OnceAction_fn_5f6d(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_054af {
    #[inline]
    pub unsafe fn construct_OnceAction_fn_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_8c7c9,
        __p: *mut testing_OnceAction_fn_b2a95,
        __args: *mut testing_OnceAction_fn_b2a95,
    ) {
        __construct_at_OnceAction_fn_efe6(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_be760 {
    #[inline]
    pub unsafe fn construct_ebbf(
        p1: __Cr_allocator_InstantiationInfo_1058b,
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_i32)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_i32)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_8cb8(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_6e7b(
        p1: __Cr_allocator_InstantiationInfo_1058b,
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ) {
        __construct_at_7d7a(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_edb87 {
    #[inline]
    pub unsafe fn construct_a361(
        p1: __Cr_allocator_InstantiationInfo_f7089,
        __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_FunctionId)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FunctionId)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_c34a(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_a46f(
        p1: __Cr_allocator_InstantiationInfo_f7089,
        __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ) {
        __construct_at_3482(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_0fb12 {
    #[inline]
    pub unsafe fn construct_4eaa(
        p1: __Cr_allocator_InstantiationInfo_c6a93,
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_FlagAndName)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_FlagAndName)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_63bb(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_74f1(
        p1: __Cr_allocator_InstantiationInfo_c6a93,
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ) {
        __construct_at_7f37(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e {
    #[inline]
    pub unsafe fn construct_3719(
        p1: __Cr_allocator_InstantiationInfo_4c001,
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_MicrotaskQueueTestConfig)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MicrotaskQueueTestConfig)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_6d46(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_b7e3(
        p1: __Cr_allocator_InstantiationInfo_4c001,
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    ) {
        __construct_at_2420(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_89f48 {
    #[inline]
    pub unsafe fn construct_8104(
        p1: __Cr_allocator_InstantiationInfo_d342d,
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ParameterType_i32)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ParameterType_i32)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_84b1(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_50b7(
        p1: __Cr_allocator_InstantiationInfo_d342d,
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ) {
        __construct_at_367b(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d {
    #[inline]
    pub unsafe fn construct_8733(
        p1: __Cr_allocator_InstantiationInfo_a0773,
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_b0a6e)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_88eff)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_8c58(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_78c7(
        p1: __Cr_allocator_InstantiationInfo_a0773,
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    ) {
        __construct_at_36a7(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_579d5 {
    #[inline]
    pub unsafe fn construct_a577(
        p1: __Cr_allocator_InstantiationInfo_4d724,
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut internal_ParamGenerator_SharedOperator_752f5)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const testing_TestParamInfo_SharedOperator_358be)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_463d(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_db6a(
        p1: __Cr_allocator_InstantiationInfo_4d724,
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ) {
        __construct_at_f02c(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_06398 {
    #[inline]
    pub unsafe fn construct_681e(
        p1: __Cr_allocator_InstantiationInfo_77d43,
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_a254)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d792)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_d9e2(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_a675(
        p1: __Cr_allocator_InstantiationInfo_77d43,
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    ) {
        __construct_at_8316(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5eb46 {
    #[inline]
    pub unsafe fn construct_03b5(
        p1: __Cr_allocator_InstantiationInfo_4a470,
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_e805)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_d5d0)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_2b9a(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_c8f6(
        p1: __Cr_allocator_InstantiationInfo_4a470,
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ) {
        __construct_at_ab8a(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_def7f {
    #[inline]
    pub unsafe fn construct_9f27(
        p1: __Cr_allocator_InstantiationInfo_d04da,
        __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_ElementAccess)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ElementAccess)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_60fc(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_3077(
        p1: __Cr_allocator_InstantiationInfo_d04da,
        __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    ) {
        __construct_at_323d(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5a05c {
    #[inline]
    pub unsafe fn construct_0a38(
        p1: __Cr_allocator_InstantiationInfo_4c1fc,
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_PureOperator)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_PureOperator)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_a4a2(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_3a7b(
        p1: __Cr_allocator_InstantiationInfo_4c1fc,
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    ) {
        __construct_at_897c(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_90ced {
    #[inline]
    pub unsafe fn construct_44a4(
        p1: __Cr_allocator_InstantiationInfo_c19dc,
        __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_BoundedLoop)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedLoop)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_7099(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_e6c4(
        p1: __Cr_allocator_InstantiationInfo_c19dc,
        __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    ) {
        __construct_at_1192(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_30dd2 {
    #[inline]
    pub unsafe fn construct_7f86(
        p1: __Cr_allocator_InstantiationInfo_c462e,
        __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_BoundedPartialLoop)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BoundedPartialLoop)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_90eb(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_8719(
        p1: __Cr_allocator_InstantiationInfo_c462e,
        __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    ) {
        __construct_at_cdd9(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_7491c {
    #[inline]
    pub unsafe fn construct_418e(
        p1: __Cr_allocator_InstantiationInfo_c37ff,
        __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_MachineType)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachineType)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_cef6(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_00e7(
        p1: __Cr_allocator_InstantiationInfo_c37ff,
        __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    ) {
        __construct_at_74eb(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cac51 {
    #[inline]
    pub unsafe fn construct_03a5(
        p1: __Cr_allocator_InstantiationInfo_b4e96,
        __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_BinaryOperation)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_BinaryOperation)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_30a1(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_b9c5(
        p1: __Cr_allocator_InstantiationInfo_b4e96,
        __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    ) {
        __construct_at_6e50(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_040f5 {
    #[inline]
    pub unsafe fn construct_f35b(
        p1: __Cr_allocator_InstantiationInfo_1c79e,
        __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_LoadWithToInt64Extension)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_LoadWithToInt64Extension)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_1a23(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_b166(
        p1: __Cr_allocator_InstantiationInfo_1c79e,
        __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    ) {
        __construct_at_4734(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4a39 {
    #[inline]
    pub unsafe fn construct_9109(
        p1: __Cr_allocator_InstantiationInfo_57bc6,
        __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_MachInst2)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MachInst2)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_f8f2(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_37cb(
        p1: __Cr_allocator_InstantiationInfo_57bc6,
        __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    ) {
        __construct_at_2670(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4343 {
    #[inline]
    pub unsafe fn construct_ba96(
        p1: __Cr_allocator_InstantiationInfo_6feea,
        __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_MemoryAccess)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_MemoryAccess)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_02a7(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_2554(
        p1: __Cr_allocator_InstantiationInfo_6feea,
        __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    ) {
        __construct_at_ff3c(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_51c2b {
    #[inline]
    pub unsafe fn construct_71a4(
        p1: __Cr_allocator_InstantiationInfo_8782a,
        __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_AddOrSub128)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddOrSub128)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_6195(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_e232(
        p1: __Cr_allocator_InstantiationInfo_8782a,
        __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    ) {
        __construct_at_4499(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_e14cb {
    #[inline]
    pub unsafe fn construct_ba10(
        p1: __Cr_allocator_InstantiationInfo_e7b66,
        __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_ArchShuffle)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ArchShuffle)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_bf56(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_37fc(
        p1: __Cr_allocator_InstantiationInfo_e7b66,
        __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    ) {
        __construct_at_f363(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a {
    #[inline]
    pub unsafe fn construct_90c6(
        p1: __Cr_allocator_InstantiationInfo_272bc,
        __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_OverflowBinopOp)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_OverflowBinopOp)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_575e(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_911a(
        p1: __Cr_allocator_InstantiationInfo_272bc,
        __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ) {
        __construct_at_e1bf(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_92613 {
    #[inline]
    pub unsafe fn construct_f313(
        p1: __Cr_allocator_InstantiationInfo_c0681,
        __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_ShuffleWithZeroInput)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_ShuffleWithZeroInput)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_197a(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_8c22(
        p1: __Cr_allocator_InstantiationInfo_c0681,
        __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ) {
        __construct_at_7827(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf {
    #[inline]
    pub unsafe fn construct_3a90(
        p1: __Cr_allocator_InstantiationInfo_2ca35,
        __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_SwizzleConstants)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_SwizzleConstants)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_4dbf(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_feb3(
        p1: __Cr_allocator_InstantiationInfo_2ca35,
        __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    ) {
        __construct_at_3aa0(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cb277 {
    #[inline]
    pub unsafe fn construct_c961(
        p1: __Cr_allocator_InstantiationInfo_b09ba,
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_path)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_path)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_f088(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_dca5(
        p1: __Cr_allocator_InstantiationInfo_b09ba,
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ) {
        __construct_at_433f(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_26d92 {
    #[inline]
    pub unsafe fn construct_1870(
        p1: __Cr_allocator_InstantiationInfo_2600a,
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_i32_TestCaseData)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_i32_TestCaseData)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_fb07(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_35c2(
        p1: __Cr_allocator_InstantiationInfo_2600a,
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    ) {
        __construct_at_ccae(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f0682 {
    #[inline]
    pub unsafe fn construct_950f(
        p1: __Cr_allocator_InstantiationInfo_ccda7,
        __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_a154(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_9582(
        p1: __Cr_allocator_InstantiationInfo_ccda7,
        __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    ) {
        __construct_at_a235(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_ad493 {
    #[inline]
    pub unsafe fn construct_8eda(
        p1: __Cr_allocator_InstantiationInfo_9bea0,
        __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_SharedFlag)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_SharedFlag)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_c0ad(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_84a2(
        p1: __Cr_allocator_InstantiationInfo_9bea0,
        __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    ) {
        __construct_at_e296(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_2b189 {
    #[inline]
    pub unsafe fn construct_7504(
        p1: __Cr_allocator_InstantiationInfo_4cebd,
        __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_ValueType_bool_SharedFlag)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_ValueType_bool_SharedFlag)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_789d(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_a84a(
        p1: __Cr_allocator_InstantiationInfo_4cebd,
        __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ) {
        __construct_at_21a6(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_1ee71 {
    #[inline]
    pub unsafe fn construct_4ec9(
        p1: __Cr_allocator_InstantiationInfo_6e622,
        __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_de57(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_bb29(
        p1: __Cr_allocator_InstantiationInfo_6e622,
        __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ) {
        __construct_at_1e5e(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f333a {
    #[inline]
    pub unsafe fn construct_3813(
        p1: __Cr_allocator_InstantiationInfo_60d85,
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_AddressType)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_AddressType)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_8a59(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_85b3(
        p1: __Cr_allocator_InstantiationInfo_60d85,
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    ) {
        __construct_at_7c5d(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_62fdd {
    #[inline]
    pub unsafe fn construct_063e(
        p1: __Cr_allocator_InstantiationInfo_e6f6c,
        __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_tuple_bool_bool)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_tuple_bool_bool)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_4382(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_b8ae(
        p1: __Cr_allocator_InstantiationInfo_e6f6c,
        __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    ) {
        __construct_at_b368(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_3ec31 {
    #[inline]
    pub unsafe fn construct_70fd(
        p1: __Cr_allocator_InstantiationInfo_4e9d8,
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_TrapHandlerStyle)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_TrapHandlerStyle)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_b441(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_aaf1(
        p1: __Cr_allocator_InstantiationInfo_4e9d8,
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ) {
        __construct_at_1eb9(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_a31a8 {
    #[inline]
    pub unsafe fn construct_8f9a(
        p1: __Cr_allocator_InstantiationInfo_43040,
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __args: *mut string,
        __args_4: *mut Option<unsafe fn(*mut ParamGenerator_CompileType)>,
        __args_5: *mut Option<unsafe fn(*mut string, *const TestParamInfo_CompileType)>,
        __args_6: *mut *const i8,
        __args_7: *mut i32,
    ) {
        __construct_at_91ee(__p, __args, __args_4, __args_5, __args_6, __args_7);
    }

    #[inline]
    pub unsafe fn construct_ce35(
        p1: __Cr_allocator_InstantiationInfo_43040,
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
        __args: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    ) {
        __construct_at_cb9d(__p, __args);
    }
}

impl allocator_traits_fe66 {
    #[inline]
    pub unsafe fn construct_01f5(
        p1: allocator_eb02,
        __p: *mut *mut ParameterizedTestSuiteInfoBase,
        __args: *mut ParameterizedTestSuiteInfoBase,
    ) {
        __construct_at_c406(__p, __args);
    }
}

impl allocator_traits_allocator_OnceImpl_usize {
    #[inline]
    pub unsafe fn construct_OnceImpl_usize_OnceImpl_usize_0(
        p1: allocator_OnceImpl_usize,
        __p: *mut ReturnAction_i32_OnceImpl_usize,
        __args: ReturnAction_i32_OnceImpl_usize,
    ) {
        __construct_at_OnceImpl_usize_a179(__p, __args);
    }
}

impl allocator_traits_allocator_u32 {
    #[inline]
    pub unsafe fn construct_u32_i32_ref_0(p1: allocator_u32, __p: *mut u32, __args: i32) {
        __construct_at_u32_i32_ref_u32_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_DriverActionSpec {
    #[inline]
    pub unsafe fn construct_DriverActionSpec_c720(
        p1: allocator_DriverActionSpec,
        __p: *mut DriverActionSpec,
        __args: DriverActionSpec,
    ) {
        __construct_at_DriverActionSpec_7a9b(__p, __args);
    }
}

impl allocator_traits_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn construct_EdgeSpec_EdgeSpec_0(p1: allocator_EdgeSpec, __p: *mut EdgeSpec, __args: EdgeSpec) {
        __construct_at_EdgeSpec_EdgeSpec_EdgeSpec_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn construct_SourceModuleSpec_18b3(
        p1: allocator_SourceModuleSpec,
        __p: *mut SourceModuleSpec,
        __args: *mut SourceModuleSpec,
    ) {
        __construct_at_SourceModuleSpec_954c(__p, __args);
    }
}

impl allocator_traits_allocator_StmtSpec {
    #[inline]
    pub unsafe fn construct_StmtSpec_StmtSpec_0(p1: allocator_StmtSpec, __p: *mut StmtSpec, __args: StmtSpec) {
        __construct_at_StmtSpec_StmtSpec_StmtSpec_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn construct_3b28(
        p1: allocator_SyntheticModuleKind,
        __p: *mut SyntheticModuleKind,
        __args: SyntheticModuleKind,
    ) {
        __construct_at_e6a7(__p, __args);
    }
}

impl allocator_traits_allocator_Global_Function {
    #[inline]
    pub unsafe fn construct_Global_Function_0(p1: allocator_Global_Function, __p: *mut Global_Function) {
        __construct_at_Global_Function_d6ba(__p);
    }
}

impl allocator_traits_allocator_Global_Module {
    #[inline]
    pub unsafe fn construct_Global_Module_Global_Module_0(
        p1: allocator_Global_Module,
        __p: *mut Global_Module,
        __args: *mut Global_Module,
    ) {
        __construct_at_Global_Module_b27f(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Global_Module_4041(
        p1: allocator_Global_Module,
        __p: *mut Global_Module,
        __args: *mut Isolate,
        __args_4: Local_Module,
    ) {
        __construct_at_Global_Module_a2cf(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn construct_Isolate_ptr_Isolate_ptr_0(
        p1: allocator_Isolate_ptr,
        __p: *mut *mut Isolate,
        __args: *mut Isolate,
    ) {
        __construct_at_Isolate_ptr_a2b7(__p, __args);
    }
}

impl allocator_traits_allocator_Local_String_ {
    #[inline]
    pub unsafe fn construct_Local_String__Local_String__0(
        p1: allocator_Local_String_,
        __p: *mut Local_String_,
        __args: Local_String_,
    ) {
        __construct_at_Local_String__49f0(__p, __args);
    }
}

impl allocator_traits_allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn construct_TracedReference_Object_0(
        p1: allocator_TracedReference_Object,
        __p: *mut TracedReference_Object,
    ) {
        __construct_at_a6af(__p);
    }

    #[inline]
    pub unsafe fn construct_56d1(
        p1: allocator_TracedReference_Object,
        __p: *mut TracedReference_Object,
        __args: *mut Isolate,
        __args_4: Local_Object,
    ) {
        __construct_at_ee47(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_71d0(
        p1: allocator_TracedReference_Object,
        __p: *mut TracedReference_Object,
        __args: *mut TracedReference_Object,
    ) {
        __construct_at_b03a(__p, __args);
    }
}

impl allocator_traits_allocator_ThreadId {
    #[inline]
    pub unsafe fn construct_ThreadId_ThreadId_ref_0(p1: allocator_ThreadId, __p: *mut ThreadId, __args: ThreadId) {
        __construct_at_ThreadId_a079(__p, __args);
    }
}

impl allocator_traits_allocator_TestClass1 {
    #[inline]
    pub unsafe fn construct_TestClass1_0(p1: allocator_TestClass1, __p: *mut TestClass1) {
        __construct_at_TestClass1_TestClass1_ptr(__p);
    }
}

impl allocator_traits_allocator_Location {
    #[inline]
    pub unsafe fn construct_Location_Location_0(p1: allocator_Location, __p: *mut Location, __args: Location) {
        __construct_at_Location_Location_Location_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_ScopeType {
    #[inline]
    pub unsafe fn construct_ScopeType_ScopeType_0(
        p1: allocator_ScopeType,
        __p: *mut ScopeIterator_ScopeType,
        __args: ScopeIterator_ScopeType,
    ) {
        __construct_at_ScopeType_887a(__p, __args);
    }
}

impl allocator_traits_allocator_DeleteNative {
    #[inline]
    pub unsafe fn construct_DeleteNative_0(p1: allocator_DeleteNative, __p: *mut DeleteNative) {
        __construct_at_DeleteNative_DeleteNative_ptr(__p);
    }
}

impl allocator_traits_allocator_ObjectRequest {
    #[inline]
    pub unsafe fn construct_ObjectRequest_41b9(
        p1: allocator_ObjectRequest,
        __p: *mut InnerPointerResolutionTest_ObjectRequest,
        __args: *const InnerPointerResolutionTest_ObjectRequest,
    ) {
        __construct_at_ObjectRequest_320f(__p, __args);
    }
}

impl allocator_traits_4dbe {
    #[inline]
    pub unsafe fn construct_339a(
        p1: allocator_MockForegroundTaskRunner,
        __p: *mut MockPlatform_MockForegroundTaskRunner,
        __args: *mut MockPlatform,
    ) {
        __construct_at_27ba(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_93998 {
    #[inline]
    pub unsafe fn construct_MockTaskRunner_0(p1: __Cr_allocator_MockTaskRunner_f73bf, __p: *mut MockTaskRunner) {
        __construct_at_MockTaskRunner_aabd(__p);
    }
}

impl allocator_traits_allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn construct_SnapshotScopeId_7af3(
        p1: allocator_SnapshotScopeId,
        __p: *mut SnapshotScopeId,
        __args: SnapshotScopeId,
    ) {
        __construct_at_SnapshotScopeId_d61d(__p, __args);
    }
}

impl allocator_traits_ee15 {
    #[inline]
    pub unsafe fn construct_b8bf(
        p1: allocator_SnapshotSourceScopeData_ptr,
        __p: *mut *mut SnapshotSourceScopeData,
        __args: *mut SnapshotSourceScopeData,
    ) {
        __construct_at_0223(__p, __args);
    }
}

impl allocator_traits_d8ef {
    #[inline]
    pub unsafe fn construct_786d(
        p1: allocator_SnapshotSourceScopeData,
        __p: *mut SnapshotSourceScopeData,
        __args: *mut SnapshotSourceScopeData,
    ) {
        __construct_at_3104(__p, __args);
    }
}

impl allocator_traits_59b6 {
    #[inline]
    pub unsafe fn construct_f7a0(
        p1: allocator_TracedReferenceWrapper_ptr,
        __p: *mut *mut TracedReferenceWrapper,
        __args: *mut TracedReferenceWrapper,
    ) {
        __construct_at_e93a(__p, __args);
    }
}

impl allocator_traits_allocator_VariableDefinition {
    #[inline]
    pub unsafe fn construct_4598(
        p1: allocator_VariableDefinition,
        __p: *mut VariableDefinition,
        __args: *mut VariableDefinition,
    ) {
        __construct_at_1196(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Chunk_c9432 {
    #[inline]
    pub unsafe fn construct_Chunk_Chunk_0(
        p1: __Cr_allocator_Chunk_ad100,
        __p: *mut Collector_i32_Chunk,
        __args: *mut Collector_i32_Chunk,
    ) {
        __Cr___construct_at_Chunk_Chunk_Chunk_ptr_Chunk_ptr_Chunk_ref_42_baa76(__p, __args);
    }
}

impl allocator_traits_allocator_DeleteCounter {
    #[inline]
    pub unsafe fn construct_DeleteCounter_i32_ptr_0(
        p1: allocator_DeleteCounter,
        __p: *mut DeleteCounter,
        __args: *mut i32,
    ) {
        __construct_at_DeleteCounter_9824(__p, __args);
    }
}

impl allocator_traits_0b82 {
    #[inline]
    pub unsafe fn construct_49eb(
        p1: allocator_DirectHandleUnchecked_HeapNumber,
        __p: *mut DirectHandleUnchecked_HeapNumber,
        __args: DirectHandleUnchecked_HeapNumber,
    ) {
        __construct_at_e99f(__p, __args);
    }
}

impl allocator_traits_c704 {
    #[inline]
    pub unsafe fn construct_4931(
        p1: allocator_DirectHandleUnchecked_JSObject,
        __p: *mut DirectHandleUnchecked_JSObject,
        __args: DirectHandleUnchecked_JSObject,
    ) {
        __construct_at_67cc(__p, __args);
    }
}

impl allocator_traits_c793 {
    #[inline]
    pub unsafe fn construct_DirectHandleUnchecked_String__0(
        p1: allocator_DirectHandleUnchecked_String_,
        __p: *mut DirectHandleUnchecked_String_,
    ) {
        __construct_at_73d2(__p);
    }
}

impl allocator_traits_allocator_FeedbackSlot {
    #[inline]
    pub unsafe fn construct_FeedbackSlot_FeedbackSlot_ref_0(
        p1: allocator_FeedbackSlot,
        __p: *mut FeedbackSlot,
        __args: FeedbackSlot,
    ) {
        __construct_at_FeedbackSlot_01ca(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_FixedArray {
    #[inline]
    pub unsafe fn construct_3317(
        p1: allocator_Handle_FixedArray,
        __p: *mut Handle_FixedArray,
        __args: Handle_FixedArray,
    ) {
        __construct_at_a853(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_3f28(
        p1: allocator_Handle_FixedArray,
        __p: *mut Handle_FixedArray,
        __args: Handle_FixedArray,
    ) {
        __construct_at_0c99(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a2d2(
        p1: allocator_Handle_FixedArray,
        __p: *mut Handle_FixedArray,
        __args: Handle_FixedArray,
    ) {
        __construct_at_83f2(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_HeapNumber {
    #[inline]
    pub unsafe fn construct_ce32(
        p1: allocator_Handle_HeapNumber,
        __p: *mut Handle_HeapNumber,
        __args: Handle_HeapNumber,
    ) {
        __construct_at_1012(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_5543(
        p1: allocator_Handle_HeapNumber,
        __p: *mut Handle_HeapNumber,
        __args: Handle_HeapNumber,
    ) {
        __construct_at_c3ac(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn construct_Handle_JSArray_20eb(
        p1: allocator_Handle_JSArray,
        __p: *mut Handle_JSArray,
        __args: Handle_JSArray,
    ) {
        __construct_at_Handle_JSArray_8944(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Handle_JSArray_Handle_JSArray_0(
        p1: allocator_Handle_JSArray,
        __p: *mut Handle_JSArray,
        __args: Handle_JSArray,
    ) {
        __construct_at_Handle_JSArray_2199(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_JSFunction {
    #[inline]
    pub unsafe fn construct_9302(
        p1: allocator_Handle_JSFunction,
        __p: *mut Handle_JSFunction,
        __args: Tagged_JSFunction,
        __args_4: *mut crate::src::execution::isolate::Isolate,
    ) {
        __construct_at_2943(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Handle_Map {
    #[inline]
    pub unsafe fn construct_Handle_Map_Handle_Map_ref_0(
        p1: allocator_Handle_Map,
        __p: *mut Handle_Map,
        __args: Handle_Map,
    ) {
        __construct_at_Handle_Map_25cd(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_Name {
    #[inline]
    pub unsafe fn construct_Handle_Name_Handle_Name_0(
        p1: allocator_Handle_Name,
        __p: *mut Handle_Name,
        __args: Handle_Name,
    ) {
        __construct_at_Handle_Name_e42d(__p, __args);
    }
}

impl allocator_traits_allocator_Handle_Script {
    #[inline]
    pub unsafe fn construct_Handle_Script_28e4(
        p1: allocator_Handle_Script,
        __p: *mut Handle_Script,
        __args: Tagged_Script,
        __args_4: *mut crate::src::execution::isolate::Isolate,
    ) {
        __construct_at_Handle_Script_1aad(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_Handle_String_ {
    #[inline]
    pub unsafe fn construct_Handle_String__Handle_String__0(
        p1: allocator_Handle_String_,
        __p: *mut Handle_String_,
        __args: Handle_String_,
    ) {
        __construct_at_Handle_String__3c13(__p, __args);
    }
}

impl allocator_traits_caf0 {
    #[inline]
    pub unsafe fn construct_c6b0(
        p1: allocator_Handle_WasmExportedFunction,
        __p: *mut Handle_WasmExportedFunction,
        __args: Handle_WasmExportedFunction,
    ) {
        __construct_at_a222(__p, __args);
    }
}

impl allocator_traits_cbb7 {
    #[inline]
    pub unsafe fn construct_LocalUnchecked_FixedArray_0(
        p1: allocator_LocalUnchecked_FixedArray,
        __p: *mut LocalUnchecked_FixedArray,
    ) {
        __construct_at_3fce(__p);
    }
}

impl allocator_traits_allocator_ParkedThread_ptr {
    #[inline]
    pub unsafe fn construct_ParkedThread_ptr_9a60(
        p1: allocator_ParkedThread_ptr,
        __p: *mut *mut ParkedThread,
        __args: *mut ParkedThread,
    ) {
        __construct_at_ParkedThread_ptr_dbd8(__p, __args);
    }
}

impl allocator_traits_allocator_PositionTableEntry {
    #[inline]
    pub unsafe fn construct_PositionTableEntry_0(p1: allocator_PositionTableEntry, __p: *mut PositionTableEntry) {
        __construct_at_3d4b(__p);
    }

    #[inline]
    pub unsafe fn construct_9fc7(
        p1: allocator_PositionTableEntry,
        __p: *mut PositionTableEntry,
        __args: PositionTableEntry,
    ) {
        __construct_at_4641(__p, __args);
    }
}

impl allocator_traits_allocator_PropertyDetails {
    #[inline]
    pub unsafe fn construct_PropertyDetails_9284(
        p1: allocator_PropertyDetails,
        __p: *mut PropertyDetails,
        __args: PropertyDetails,
    ) {
        __construct_at_PropertyDetails_5f97(__p, __args);
    }
}

impl allocator_traits_allocator_Register {
    #[inline]
    pub unsafe fn construct_Register_Register_0(p1: allocator_Register, __p: *mut Register, __args: Register) {
        __construct_at_Register_Register_Register_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_RunningThread_ptr {
    #[inline]
    pub unsafe fn construct_b124(
        p1: allocator_RunningThread_ptr,
        __p: *mut *mut RunningThread,
        __args: *mut RunningThread,
    ) {
        __construct_at_ecc8(__p, __args);
    }
}

impl allocator_traits_allocator_Segment_ptr {
    #[inline]
    pub unsafe fn construct_Segment_ptr_Segment_ptr_0(
        p1: allocator_Segment_ptr,
        __p: *mut *mut Segment,
        __args: *mut Segment,
    ) {
        __construct_at_Segment_ptr_5e16(__p, __args);
    }
}

impl allocator_traits_allocator_SegmentBase {
    #[inline]
    pub unsafe fn construct_SegmentBase_SegmentBase_ref_0(
        p1: allocator_SegmentBase,
        __p: *mut SegmentedTableBase_SegmentBase,
        __args: SegmentedTableBase_SegmentBase,
    ) {
        __construct_at_SegmentBase_4d5d(__p, __args);
    }
}

impl allocator_traits_allocator_Tagged_FixedArray {
    #[inline]
    pub unsafe fn construct_0a54(
        p1: allocator_Tagged_FixedArray,
        __p: *mut Tagged_FixedArray,
        __args: Tagged_FixedArray,
    ) {
        __construct_at_45bf(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Value_c15c0 {
    #[inline]
    pub unsafe fn construct_Value_Value_0(p1: __Cr_allocator_Value_e93dc, __p: *mut Token_Value, __args: Token_Value) {
        __Cr___construct_at_Value_Value_Value_ptr_Value_ptr_Value_ref_42_1f997(__p, __args);
    }
}

impl allocator_traits_allocator_WasmCodePointer {
    #[inline]
    pub unsafe fn construct_WasmCodePointer_5d0d(
        p1: allocator_WasmCodePointer,
        __p: *mut WasmCodePointer,
        __args: WasmCodePointer,
    ) {
        __construct_at_WasmCodePointer_8b05(__p, __args);
    }
}

impl allocator_traits_allocator_WithSharedManagedTag {
    #[inline]
    pub unsafe fn construct_WithSharedManagedTag_i32_0(
        p1: allocator_WithSharedManagedTag,
        __p: *mut WithSharedManagedTag,
        __args: i32,
    ) {
        __construct_at_d045(__p, __args);
    }
}

impl allocator_traits_allocator_XMMRegister {
    #[inline]
    pub unsafe fn construct_XMMRegister_XMMRegister_0(
        p1: allocator_XMMRegister,
        __p: *mut XMMRegister,
        __args: XMMRegister,
    ) {
        __construct_at_XMMRegister_9a33(__p, __args);
    }
}

impl allocator_traits_allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn construct_AllocatedOperand_e6f9(
        p1: allocator_AllocatedOperand,
        __p: *mut AllocatedOperand,
        __args: AllocatedOperand,
    ) {
        __construct_at_AllocatedOperand_938b(__p, __args);
    }
}

impl allocator_traits_allocator_ConstantOperand {
    #[inline]
    pub unsafe fn construct_ConstantOperand_i32_ref_0(
        p1: allocator_ConstantOperand,
        __p: *mut ConstantOperand,
        __args: i32,
    ) {
        __construct_at_ConstantOperand_a382(__p, __args);
    }
}

impl allocator_traits_allocator_FeedbackSource {
    #[inline]
    pub unsafe fn construct_FeedbackSource_FeedbackSource_0(
        p1: allocator_FeedbackSource,
        __p: *mut FeedbackSource,
        __args: FeedbackSource,
    ) {
        __construct_at_FeedbackSource_1c74(__p, __args);
    }
}

impl allocator_traits_0e09 {
    #[inline]
    pub unsafe fn construct_098d(
        p1: allocator_FrameStateDescriptor_ptr_ptr,
        __p: *mut *mut *mut FrameStateDescriptor,
        __args: *mut *mut FrameStateDescriptor,
    ) {
        __construct_at_ba88(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_124b(
        p1: allocator_FrameStateDescriptor_ptr_ptr,
        __p: *mut *mut *mut FrameStateDescriptor,
        __args: *mut *mut FrameStateDescriptor,
    ) {
        __construct_at_62e2(__p, __args);
    }
}

impl allocator_traits_aade {
    #[inline]
    pub unsafe fn construct_e092(
        p1: allocator_FrameStateDescriptor_ptr,
        __p: *mut *mut FrameStateDescriptor,
        __args: *mut FrameStateDescriptor,
    ) {
        __construct_at_ace6(__p, __args);
    }
}

impl allocator_traits_allocator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn construct_d57a(
        p1: allocator_Instruction_ptr_ptr,
        __p: *mut *mut *mut Instruction,
        __args: *mut *mut Instruction,
    ) {
        __construct_at_268d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ed2f(
        p1: allocator_Instruction_ptr_ptr,
        __p: *mut *mut *mut Instruction,
        __args: *mut *mut Instruction,
    ) {
        __construct_at_ec3d(__p, __args);
    }
}

impl allocator_traits_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn construct_Instruction_ptr_a40c(
        p1: allocator_Instruction_ptr,
        __p: *mut *mut Instruction,
        __args: *mut Instruction,
    ) {
        __construct_at_Instruction_ptr_edb9(__p, __args);
    }
}

impl allocator_traits_allocator_InstructionOperand {
    #[inline]
    pub unsafe fn construct_04e2(
        p1: allocator_InstructionOperand,
        __p: *mut InstructionOperand,
        __args: InstructionOperand,
    ) {
        __construct_at_5f54(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_fe6a(
        p1: allocator_InstructionOperand,
        __p: *mut InstructionOperand,
        __args: InstructionOperand,
    ) {
        __construct_at_8303(__p, __args);
    }
}

impl allocator_traits_allocator_BlockCompletion {
    #[inline]
    pub unsafe fn construct_BlockCompletion_e5a9(
        p1: allocator_BlockCompletion,
        __p: *mut InstructionSequenceTest_BlockCompletion,
        __args: *const InstructionSequenceTest_BlockCompletion,
    ) {
        __construct_at_BlockCompletion_3f92(__p, __args);
    }
}

impl allocator_traits_allocator_LoopData {
    #[inline]
    pub unsafe fn construct_LoopData_LoopData_ref_0(
        p1: allocator_LoopData,
        __p: *mut InstructionSequenceTest_LoopData,
        __args: InstructionSequenceTest_LoopData,
    ) {
        __construct_at_LoopData_efd0(__p, __args);
    }
}

impl allocator_traits_allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn construct_PersistentMap_i32_i32_Zone_ptr_0(
        p1: allocator_PersistentMap_i32_i32,
        __p: *mut PersistentMap_i32_i32,
        __args: *mut Zone,
    ) {
        __construct_at_5bbc(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Type_f2c7b {
    #[inline]
    pub unsafe fn construct_Type_Type_ref_0(p1: __Cr_allocator_Type_a33b9, __p: *mut Type, __args: Type) {
        __construct_at_Type_Type_ref_Type_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Type_Type_0(p1: __Cr_allocator_Type_a33b9, __p: *mut Type, __args: Type) {
        __construct_at_Type_Type_Type_ptr(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Block_ptr_aba34 {
    #[inline]
    pub unsafe fn construct_Block_ptr_Block_ptr_0(
        p1: __Cr_allocator_Block_ptr_8552e,
        __p: *mut *mut crate::src::compiler::turboshaft::graph::Block,
        __args: *mut crate::src::compiler::turboshaft::graph::Block,
    ) {
        __construct_at_Block_ptr_3fff(__p, __args);
    }
}

impl allocator_traits_allocator_RegisterTransfer {
    #[inline]
    pub unsafe fn construct_RegisterTransfer_9641(
        p1: allocator_RegisterTransfer,
        __p: *mut BytecodeRegisterOptimizerTest_RegisterTransfer,
        __args: BytecodeRegisterOptimizerTest_RegisterTransfer,
    ) {
        __construct_at_RegisterTransfer_f7fa(__p, __args);
    }
}

impl allocator_traits_allocator_GoldenCase {
    #[inline]
    pub unsafe fn construct_GoldenCase_0fba(
        p1: allocator_GoldenCase,
        __p: *mut GoldenCase,
        __args: *mut string,
        __args_4: *mut string,
        __args_5: *mut i32,
    ) {
        __construct_at_GoldenCase_473d(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_GoldenCase_GoldenCase_0(
        p1: allocator_GoldenCase,
        __p: *mut GoldenCase,
        __args: *mut GoldenCase,
    ) {
        __construct_at_GoldenCase_9923(__p, __args);
    }
}

impl allocator_traits_allocator_TestCaseData {
    #[inline]
    pub unsafe fn construct_TestCaseData_TestCaseData_ref_0(
        p1: allocator_TestCaseData,
        __p: *mut TestCaseData,
        __args: *const TestCaseData,
    ) {
        __construct_at_TestCaseData_adfb(__p, __args);
    }
}

impl allocator_traits_allocator_StackEntry {
    #[inline]
    pub unsafe fn construct_StackEntry_StackEntry_0(
        p1: allocator_StackEntry,
        __p: *mut HAMT_i32_i32_Iterator__StackEntry,
        __args: HAMT_i32_i32_Iterator__StackEntry,
    ) {
        __construct_at_StackEntry_a912(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_f4245 {
    #[inline]
    pub unsafe fn construct_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_78e73,
        __p: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_6b5d(__p);
    }
}

impl allocator_traits_allocator_Flag {
    #[inline]
    pub unsafe fn construct_Flag_Flag_0(p1: allocator_Flag, __p: *mut Flag, __args: Flag) {
        __construct_at_Flag_Flag_Flag_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn construct_Node_ptr_Node_ptr_0(p1: allocator_Node_ptr, __p: *mut *mut Node, __args: *mut Node) {
        __construct_at_Node_ptr_Node_ptr_Node_ptr_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_InternalFieldData_ptr {
    #[inline]
    pub unsafe fn construct_a8ea(
        p1: allocator_InternalFieldData_ptr,
        __p: *mut *mut InternalFieldData,
        __args: *mut InternalFieldData,
    ) {
        __construct_at_b139(__p, __args);
    }
}

impl allocator_traits_allocator_OneByteResource_ptr {
    #[inline]
    pub unsafe fn construct_6076(
        p1: allocator_OneByteResource_ptr,
        __p: *mut *mut OneByteResource,
        __args: *mut OneByteResource,
    ) {
        __construct_at_d3b8(__p, __args);
    }
}

impl allocator_traits_allocator_TwoByteResource_ptr {
    #[inline]
    pub unsafe fn construct_9255(
        p1: allocator_TwoByteResource_ptr,
        __p: *mut *mut TwoByteResource,
        __args: *mut TwoByteResource,
    ) {
        __construct_at_e37b(__p, __args);
    }
}

impl allocator_traits_allocator_BreakPoint {
    #[inline]
    pub unsafe fn construct_BreakPoint_BreakPoint_ref_0(
        p1: allocator_BreakPoint,
        __p: *mut BreakHandler_BreakPoint,
        __args: *const BreakHandler_BreakPoint,
    ) {
        __construct_at_BreakPoint_5e73(__p, __args);
    }
}

impl allocator_traits_allocator_BreakpointValues {
    #[inline]
    pub unsafe fn construct_BreakpointValues_dde4(
        p1: allocator_BreakpointValues,
        __p: *mut CollectValuesBreakHandler_BreakpointValues,
        __args: *const CollectValuesBreakHandler_BreakpointValues,
    ) {
        __construct_at_BreakpointValues_1a2a(__p, __args);
    }
}

impl allocator_traits_allocator_CompileResolver {
    #[inline]
    pub unsafe fn construct_CompileResolver_4337(
        p1: allocator_CompileResolver,
        __p: *mut CompileResolver,
        __args: *mut CompilationStatus,
        __args_4: *mut string,
        __args_5: *mut crate::src::execution::isolate::Isolate,
        __args_6: *mut CppGCManaged_NativeModule_Ptr,
    ) {
        __construct_at_CompileResolver_9b74(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits_allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn construct_e883(
        p1: allocator_DebugSideTableEntry,
        __p: *mut DebugSideTableEntry,
        __args: *const DebugSideTableEntry,
    ) {
        __construct_at_fb7b(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_0052(
        p1: allocator_DebugSideTableEntry,
        __p: *mut DebugSideTableEntry,
        __args: i32,
        __args_4: *mut vector_Value,
    ) {
        __construct_at_8ba8(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_297d(
        p1: allocator_DebugSideTableEntry,
        __p: *mut DebugSideTableEntry,
        __args: *mut DebugSideTableEntry,
    ) {
        __construct_at_0b84(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_abf78 {
    #[inline]
    pub unsafe fn construct_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_dc469,
        __p: *mut MockPlatform_MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_ade5(__p);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_9e78e {
    #[inline]
    pub unsafe fn construct_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_70191,
        __p: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    ) {
        __construct_at_MockTaskRunner_134a(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_9e8ce {
    #[inline]
    pub unsafe fn construct_TestResolver_atomic_i32_ptr_0(
        p1: __Cr_allocator_TestResolver_e0773,
        __p: *mut TestResolver,
        __args: *mut atomic_i32,
    ) {
        __construct_at_TestResolver_8c6c(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_a7f2c {
    #[inline]
    pub unsafe fn construct_TestResolver_aa03(
        p1: __Cr_allocator_TestResolver_5deff,
        __p: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
        __args: *mut crate::src::execution::isolate::Isolate,
        __args_4: *mut CompilationState,
        __args_5: *mut string,
        __args_6: *mut Handle_WasmModuleObject,
    ) {
        __construct_at_TestResolver_e700(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits_allocator_EmptyResolver {
    #[inline]
    pub unsafe fn construct_EmptyResolver_0(p1: allocator_EmptyResolver, __p: *mut EmptyResolver) {
        __construct_at_EmptyResolver_EmptyResolver_ptr(__p);
    }
}

impl allocator_traits_allocator_FuzzBinopOp {
    #[inline]
    pub unsafe fn construct_FuzzBinopOp_FuzzBinopOp_0(
        p1: allocator_FuzzBinopOp,
        __p: *mut FuzzBinopOp,
        __args: FuzzBinopOp,
    ) {
        __construct_at_FuzzBinopOp_6013(__p, __args);
    }
}

impl allocator_traits_allocator_MetricsRecorder {
    #[inline]
    pub unsafe fn construct_MetricsRecorder_0(p1: allocator_MetricsRecorder, __p: *mut MetricsRecorder) {
        __construct_at_MetricsRecorder_129b(__p);
    }
}

impl allocator_traits_allocator_RefTypeKind {
    #[inline]
    pub unsafe fn construct_RefTypeKind_RefTypeKind_0(
        p1: allocator_RefTypeKind,
        __p: *mut RefTypeKind,
        __args: RefTypeKind,
    ) {
        __construct_at_RefTypeKind_d453(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_ddbe2 {
    #[inline]
    pub unsafe fn construct_TestResolver_0(
        p1: __Cr_allocator_TestResolver_fa028,
        __p: *mut WasmCompileHelper_TestResolver,
    ) {
        __construct_at_TestResolver_TestResolver_ptr(__p);
    }
}

impl allocator_traits_allocator_WasmElemSegment {
    #[inline]
    pub unsafe fn construct_WasmElemSegment_aee8(
        p1: allocator_WasmElemSegment,
        __p: *mut WasmElemSegment,
        __args: WasmElemSegment_Status,
        __args_4: SharedFlag,
        __args_5: IndependentHeapType,
        __args_6: WasmElemSegment_ElementType,
        __args_7: i32,
        __args_8: i32,
    ) {
        __construct_at_WasmElemSegment_4d19(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }

    #[inline]
    pub unsafe fn construct_WasmElemSegment_fd54(
        p1: allocator_WasmElemSegment,
        __p: *mut WasmElemSegment,
        __args: WasmElemSegment_Status,
        __args_4: SharedFlag,
        __args_5: ValueType,
        __args_6: WasmElemSegment_ElementType,
        __args_7: i32,
        __args_8: i32,
    ) {
        __construct_at_WasmElemSegment_5193(__p, __args, __args_4, __args_5, __args_6, __args_7, __args_8);
    }
}

impl allocator_traits_allocator_WasmMemory {
    #[inline]
    pub unsafe fn construct_WasmMemory_WasmMemory_0(
        p1: allocator_WasmMemory,
        __p: *mut WasmMemory,
        __args: *mut WasmMemory,
    ) {
        __construct_at_WasmMemory_f6fb(__p, __args);
    }
}

impl allocator_traits_allocator_WasmTable {
    #[inline]
    pub unsafe fn construct_WasmTable_WasmTable_0(
        p1: allocator_WasmTable,
        __p: *mut WasmTable,
        __args: *mut WasmTable,
    ) {
        __construct_at_WasmTable_1b75(__p, __args);
    }
}

impl allocator_traits_allocator_WasmTag {
    #[inline]
    pub unsafe fn construct_WasmTag_1a30(
        p1: allocator_WasmTag,
        __p: *mut WasmTag,
        __args: *mut FunctionSig,
        __args_4: ModuleTypeIndex,
    ) {
        __construct_at_WasmTag_8de6(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_FieldType {
    #[inline]
    pub unsafe fn construct_FieldType_FieldType_ref_0(
        p1: allocator_FieldType,
        __p: *mut FieldType,
        __args: *const FieldType,
    ) {
        __construct_at_FieldType_34cd(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_FieldType_FieldType_0(
        p1: allocator_FieldType,
        __p: *mut FieldType,
        __args: *mut FieldType,
    ) {
        __construct_at_FieldType_28d5(__p, __args);
    }
}

impl allocator_traits_allocator_Module {
    #[inline]
    pub unsafe fn construct_Module_Module_0(p1: allocator_Module, __p: *mut Module, __args: *mut Module) {
        __construct_at_Module_Module_Module_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_RecursionGroup {
    #[inline]
    pub unsafe fn construct_RecursionGroup_7f18(
        p1: allocator_RecursionGroup,
        __p: *mut RecursionGroup,
        __args: *const RecursionGroup,
    ) {
        __construct_at_RecursionGroup_991e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_RecursionGroup_RecursionGroup_0(
        p1: allocator_RecursionGroup,
        __p: *mut RecursionGroup,
        __args: *mut RecursionGroup,
    ) {
        __construct_at_RecursionGroup_067b(__p, __args);
    }
}

impl allocator_traits_allocator_SubType {
    #[inline]
    pub unsafe fn construct_SubType_SubType_ref_0(p1: allocator_SubType, __p: *mut SubType, __args: *const SubType) {
        __construct_at_SubType_SubType_ref_SubType_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SubType_SubType_0(p1: allocator_SubType, __p: *mut SubType, __args: *mut SubType) {
        __construct_at_SubType_SubType_SubType_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_ValType {
    #[inline]
    pub unsafe fn construct_ValType_ValType_ref_0(p1: allocator_ValType, __p: *mut ValType, __args: *const ValType) {
        __construct_at_ValType_ValType_ref_ValType_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ValType_ValType_0(p1: allocator_ValType, __p: *mut ValType, __args: *mut ValType) {
        __construct_at_ValType_ValType_ValType_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_WasmModuleCompiled {
    #[inline]
    pub unsafe fn construct_0b4f(
        p1: allocator_WasmModuleCompiled,
        __p: *mut WasmModuleCompiled,
        __args: *const WasmModuleCompiled,
    ) {
        __construct_at_4427(__p, __args);
    }
}

impl allocator_traits_allocator_WasmModuleDecoded {
    #[inline]
    pub unsafe fn construct_bcce(
        p1: allocator_WasmModuleDecoded,
        __p: *mut WasmModuleDecoded,
        __args: *const WasmModuleDecoded,
    ) {
        __construct_at_e3b4(__p, __args);
    }
}

impl allocator_traits_allocator_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn construct_23da(
        p1: allocator_WasmModuleInstantiated,
        __p: *mut WasmModuleInstantiated,
        __args: *const WasmModuleInstantiated,
    ) {
        __construct_at_1c51(__p, __args);
    }
}

impl allocator_traits_allocator_DefaultJobState {
    #[inline]
    pub unsafe fn construct_DefaultJobState_618d(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_9c28a,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __construct_at_DefaultJobState_e7e6(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_067b(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_0eb16,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __construct_at_DefaultJobState_3764(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_d392(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_61dc3,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __construct_at_DefaultJobState_76bd(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_cfee(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_dd431,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __construct_at_DefaultJobState_e165(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_ec35(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_276e7,
        __args_5: *mut TaskPriority,
        __args_6: *const usize,
    ) {
        __construct_at_DefaultJobState_1615(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_fe66(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_7f568,
        __args_5: *mut TaskPriority,
        __args_6: *mut i32,
    ) {
        __construct_at_DefaultJobState_47cb(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn construct_DefaultJobState_7dbf(
        p1: allocator_DefaultJobState,
        __p: *mut DefaultJobState,
        __args: *mut DefaultPlatform,
        __args_4: *mut __Cr_unique_ptr_JobTest_05ebb,
        __args_5: *mut TaskPriority,
        __args_6: *mut i32,
    ) {
        __construct_at_DefaultJobState_5a13(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn construct_i32_0(p1: *mut RecyclingZoneAllocator_i32, __p: *mut i32) {
        __construct_at_i32_i32_ptr(__p);
    }
}

impl allocator_traits_442b {
    #[inline]
    pub unsafe fn construct_i32_i32_ref_0(
        p1: *mut RecyclingZoneAllocator___list_node_i32_void_ptr,
        __p: *mut i32,
        __args: i32,
    ) {
        __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1(__p, __args);
    }
}

impl allocator_traits_b004 {
    #[inline]
    pub unsafe fn construct_i32_i32_ref_0(
        p1: *mut RecyclingZoneAllocator___tree_node_i32_void_ptr,
        __p: *mut i32,
        __args: i32,
    ) {
        __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1(__p, __args);
    }
}

impl allocator_traits_4d20 {
    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_6b4b(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
        __p: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_30ca(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_b871(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2a861,
        __p: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_ae00(__p, __args);
    }
}

impl allocator_traits_cd1c {
    #[inline]
    pub unsafe fn construct_SnapshotData_b588(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_afc60,
        __p: *mut SnapshotTable_bool_KeyData_SnapshotData,
        __args: *mut SnapshotTable_bool_KeyData_SnapshotData,
        __args_4: usize,
    ) {
        __construct_at_SnapshotData_ac17(__p, __args, __args_4);
    }
}

impl allocator_traits_aa98 {
    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_819a(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
        __p: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __args: *mut SnapshotTable_i32_Data_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_8d35(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_0ab8(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_bb3a5,
        __p: *mut *mut SnapshotTable_i32_Data_SnapshotData,
        __args: *mut SnapshotTable_i32_Data_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_cce8(__p, __args);
    }
}

impl allocator_traits_c2ff {
    #[inline]
    pub unsafe fn construct_SnapshotData_37ee(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
        __p: *mut SnapshotTable_i32_Data_SnapshotData,
        __args: *mut SnapshotTable_i32_Data_SnapshotData,
        __args_4: usize,
    ) {
        __construct_at_SnapshotData_aa49(__p, __args, __args_4);
    }
}

impl allocator_traits_6fa0 {
    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_1697(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d,
        __p: *mut *mut SnapshotTable_i32_SnapshotData,
        __args: *mut SnapshotTable_i32_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_860e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SnapshotData_ptr_100e(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_ptr_2454d,
        __p: *mut *mut SnapshotTable_i32_SnapshotData,
        __args: *mut SnapshotTable_i32_SnapshotData,
    ) {
        __construct_at_SnapshotData_ptr_d84b(__p, __args);
    }
}

impl allocator_traits_4450 {
    #[inline]
    pub unsafe fn construct_SnapshotData_eb70(
        p1: *mut internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
        __p: *mut SnapshotTable_i32_SnapshotData,
        __args: *mut SnapshotTable_i32_SnapshotData,
        __args_4: usize,
    ) {
        __construct_at_SnapshotData_0c39(__p, __args, __args_4);
    }
}

impl allocator_traits_9dc6 {
    #[inline]
    pub unsafe fn construct_a8fe(
        p1: *mut RecyclingZoneAllocator_d769,
        __p: *mut *mut SnapshotTableEntry_bool_KeyData,
        __args: *mut SnapshotTableEntry_bool_KeyData,
    ) {
        __construct_at_9dfa(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_4e26(
        p1: *mut RecyclingZoneAllocator_d769,
        __p: *mut *mut SnapshotTableEntry_bool_KeyData,
        __args: *mut SnapshotTableEntry_bool_KeyData,
    ) {
        __construct_at_ba81(__p, __args);
    }
}

impl allocator_traits_e613 {
    #[inline]
    pub unsafe fn construct_f7f2(
        p1: *mut RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData,
        __p: *mut SnapshotTableEntry_bool_KeyData,
        __args: SnapshotTableEntry_bool_KeyData,
    ) {
        __construct_at_abef(__p, __args);
    }
}

impl allocator_traits_c018 {
    #[inline]
    pub unsafe fn construct_bcb8(
        p1: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
        __p: *mut *mut SnapshotTableEntry_i32_Data,
        __args: *mut SnapshotTableEntry_i32_Data,
    ) {
        __construct_at_6284(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_66cc(
        p1: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data_ptr,
        __p: *mut *mut SnapshotTableEntry_i32_Data,
        __args: *mut SnapshotTableEntry_i32_Data,
    ) {
        __construct_at_be2d(__p, __args);
    }
}

impl allocator_traits_bf4c {
    #[inline]
    pub unsafe fn construct_0c3c(
        p1: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
        __p: *mut SnapshotTableEntry_i32_Data,
        __args: SnapshotTableEntry_i32_Data,
    ) {
        __construct_at_df5f(__p, __args);
    }
}

impl allocator_traits_440b {
    #[inline]
    pub unsafe fn construct_69c4(
        p1: *mut RecyclingZoneAllocator_ef76,
        __p: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __args: *mut SnapshotTableEntry_i32_NoKeyData,
    ) {
        __construct_at_2486(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_a3c8(
        p1: *mut RecyclingZoneAllocator_ef76,
        __p: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        __args: *mut SnapshotTableEntry_i32_NoKeyData,
    ) {
        __construct_at_1c1a(__p, __args);
    }
}

impl allocator_traits_5345 {
    #[inline]
    pub unsafe fn construct_a8b8(
        p1: *mut RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData,
        __p: *mut SnapshotTableEntry_i32_NoKeyData,
        __args: SnapshotTableEntry_i32_NoKeyData,
    ) {
        __construct_at_be91(__p, __args);
    }
}

impl allocator_traits_StrongRootAllocator_Wrapped {
    #[inline]
    pub unsafe fn construct_Wrapped_0(
        p1: internal_StrongRootAllocator_Wrapped_5e260,
        __p: *mut StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped,
    ) {
        __construct_at_Wrapped_Wrapped_ptr(__p);
    }
}

impl allocator_traits_056b {
    #[inline]
    pub unsafe fn construct_usize_usize_0(
        p1: StrongRootAllocator___list_node_usize_void_ptr,
        __p: *mut usize,
        __args: usize,
    ) {
        __construct_at_usize_usize_usize_ptr(__p, __args);
    }
}

impl allocator_traits_eeed {
    #[inline]
    pub unsafe fn construct_usize_usize_0(
        p1: StrongRootAllocator___tree_node_usize_void_ptr,
        __p: *mut usize,
        __args: usize,
    ) {
        __construct_at_usize_usize_usize_ptr(__p, __args);
    }
}

impl allocator_traits_StrongRootAllocator_usize {
    #[inline]
    pub unsafe fn construct_usize_0(p1: *mut StrongRootAllocator_usize, __p: *mut usize) {
        __construct_at_usize_usize_ptr(__p);
    }
}

impl allocator_traits_ZoneIntAllocator {
    #[inline]
    pub unsafe fn construct_i32_0(p1: *mut ZoneIntAllocator, __p: *mut i32) { __construct_at_i32_i32_ptr(__p); }

    #[inline]
    pub unsafe fn construct_i32_i32_ref_0(p1: *mut ZoneIntAllocator, __p: *mut i32, __args: i32) {
        __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1(__p, __args);
    }
}

impl allocator_traits_7d93 {
    #[inline]
    pub unsafe fn construct_i32_i32_ref_0(p1: *mut ZoneAllocator___list_node_i32_void_ptr, __p: *mut i32, __args: i32) {
        __Cr___construct_at_i32_i32_ref_i32_ptr_i32_ptr_i32_ref_42_8e8b1(__p, __args);
    }
}

impl allocator_traits_78ff {
    #[inline]
    pub unsafe fn construct_3b0f(
        p1: *mut ZoneAllocator_5546,
        __p: *mut pair_const_i32_i32,
        __args: i32,
        __args_4: i32,
    ) {
        __construct_at_34e0(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_f09f(
        p1: *mut ZoneAllocator_5546,
        __p: *mut pair_const_i32_i32,
        __args: pair_const_i32_i32,
    ) {
        __construct_at_6590(__p, __args);
    }
}

impl allocator_traits_431e {
    #[inline]
    pub unsafe fn construct_91fa(
        p1: *mut ZoneAllocator_5bdf,
        __p: *mut pair_const_i32_u32,
        __args: i32,
        __args_4: u32,
    ) {
        __construct_at_03af(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_c322(
        p1: *mut ZoneAllocator_5bdf,
        __p: *mut pair_const_i32_u32,
        __args: pair_const_i32_u32,
    ) {
        __construct_at_c66d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_6014(
        p1: *mut ZoneAllocator_5bdf,
        __p: *mut pair_const_i32_u32,
        __args: i32,
        __args_4: u32,
    ) {
        __construct_at_696a(__p, __args, __args_4);
    }
}

impl allocator_traits_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn construct_u32_u32_ref_0(p1: *mut ZoneAllocator_u32, __p: *mut u32, __args: u32) {
        __Cr___construct_at_u32_u32_ref_u32_ptr_u32_ptr_u32_ref_42_cb0cb(__p, __args);
    }
}

impl __Cr_allocator_traits_allocator_Value_3ba48 {
    #[inline]
    pub unsafe fn destroy_Value_0(p1: __Cr_allocator_Value_56af6, __p: *mut Value) { __destroy_at_Value(__p); }
}

impl __Cr_allocator_traits_allocator_TestCase_02173 {
    #[inline]
    pub unsafe fn destroy_TestCase_0(
        p1: __Cr_allocator_TestCase_f53b5,
        __p: *mut EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_57_4ef39(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_768a2 {
    #[inline]
    pub unsafe fn destroy_TestCase_0(
        p1: __Cr_allocator_TestCase_db987,
        __p: *mut EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_57_ca66f(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_a5565 {
    #[inline]
    pub unsafe fn destroy_TestCase_0(
        p1: __Cr_allocator_TestCase_207b2,
        __p: *mut EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_57_b3dfc(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestCase_b58d1 {
    #[inline]
    pub unsafe fn destroy_TestCase_0(
        p1: __Cr_allocator_TestCase_d66e8,
        __p: *mut EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase,
    ) {
        __Cr___destroy_at_TestCase_TestCase_ptr_57_51725(__p);
    }
}

impl allocator_traits_allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn destroy_AnyInvocable_fn_0(p1: allocator_AnyInvocable_fn, __p: *mut absl_AnyInvocable_fn_1c00c) {
        __destroy_at_AnyInvocable_fn(__p);
    }
}

impl allocator_traits_allocator_UnrecognizedFlag {
    #[inline]
    pub unsafe fn destroy_UnrecognizedFlag_0(p1: allocator_UnrecognizedFlag, __p: *mut UnrecognizedFlag) {
        __destroy_at_UnrecognizedFlag(__p);
    }
}

impl allocator_traits_allocator_Block {
    #[inline]
    pub unsafe fn destroy_Block_0(p1: allocator_Block, __p: *mut Block) { __destroy_at_Block(__p); }
}

impl allocator_traits_d598 {
    #[inline]
    pub unsafe fn destroy_2e84(p1: allocator_375c, __p: *mut BasicCrossThreadPersistent_GCed_69a7) {
        __destroy_at_8a86(__p);
    }
}

impl allocator_traits_ec2e {
    #[inline]
    pub unsafe fn destroy_6d7d(p1: allocator_3db1, __p: *mut BasicCrossThreadPersistent_GCed_e4e9) {
        __destroy_at_2ffe(__p);
    }
}

impl allocator_traits_911e {
    #[inline]
    pub unsafe fn destroy_d0f3(
        p1: allocator_ce71,
        __p: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) {
        __destroy_at_c3d3(__p);
    }
}

impl allocator_traits_9ff2 {
    #[inline]
    pub unsafe fn destroy_6e6c(p1: allocator_75ea, __p: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9) {
        __destroy_at_42fc(__p);
    }
}

impl allocator_traits_8099 {
    #[inline]
    pub unsafe fn destroy_9c9f(p1: allocator_e21a, __p: *mut BasicPersistent_GCed_131072_161b) {
        __destroy_at_3026(__p);
    }
}

impl allocator_traits_d8e0 {
    #[inline]
    pub unsafe fn destroy_5a38(p1: allocator_8671, __p: *mut BasicPersistent_GCed_240_StrongPersistentPolicy) {
        __destroy_at_afc9(__p);
    }
}

impl allocator_traits_03d6 {
    #[inline]
    pub unsafe fn destroy_9993(p1: allocator_9b88, __p: *mut BasicPersistent_GCed_8_StrongPersistentPolicy) {
        __destroy_at_ab42(__p);
    }
}

impl allocator_traits_d740 {
    #[inline]
    pub unsafe fn destroy_2e36(p1: allocator_77ff, __p: *mut BasicPersistent_EphemeronKey_9f7d) {
        __destroy_at_e747(__p);
    }
}

impl allocator_traits_allocator_CopyableAny {
    #[inline]
    pub unsafe fn destroy_CopyableAny_0(p1: allocator_CopyableAny, __p: *mut CopyableAny) {
        __destroy_at_CopyableAny(__p);
    }
}

impl allocator_traits_allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn destroy_DictionaryEntry_string_0(
        p1: allocator_DictionaryEntry_string,
        __p: *mut DictionaryEntry_string,
    ) {
        __destroy_at_DictionaryEntry_string(__p);
    }
}

impl allocator_traits_08d8 {
    #[inline]
    pub unsafe fn destroy_DictionaryEntry_vector_i32_0(
        p1: allocator_DictionaryEntry_vector_i32,
        __p: *mut DictionaryEntry_vector_i32,
    ) {
        __destroy_at_DictionaryEntry_vector_i32(__p);
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn destroy_DictionaryEntry_vector_u8_0(
        p1: allocator_DictionaryEntry_vector_u8,
        __p: *mut DictionaryEntry_vector_u8,
    ) {
        __destroy_at_DictionaryEntry_vector_u8(__p);
    }
}

impl allocator_traits_f0ef {
    #[inline]
    pub unsafe fn destroy_DictionaryEntry_vector_u16_0(
        p1: allocator_DictionaryEntry_vector_u16,
        __p: *mut DictionaryEntry_vector_u16,
    ) {
        __destroy_at_DictionaryEntry_vector_u16(__p);
    }
}

impl allocator_traits_allocator_FilePathAndData {
    #[inline]
    pub unsafe fn destroy_FilePathAndData_0(p1: allocator_FilePathAndData, __p: *mut FilePathAndData) {
        __destroy_at_FilePathAndData(__p);
    }
}

impl allocator_traits_allocator_Input {
    #[inline]
    pub unsafe fn destroy_Input_0(p1: allocator_Input, __p: *mut FuzzTestFuzzerImpl_Input) { __destroy_at_Input(__p); }
}

impl allocator_traits_allocator_StateTransition {
    #[inline]
    pub unsafe fn destroy_StateTransition_0(p1: allocator_StateTransition, __p: *mut RegexpDFA_State_StateTransition) {
        __destroy_at_StateTransition(__p);
    }
}

impl allocator_traits_allocator_State {
    #[inline]
    pub unsafe fn destroy_State_0(p1: __Cr_allocator_State_8f3d0, __p: *mut RegexpDFA_State) {
        __destroy_at_State(__p);
    }
}

impl allocator_traits_allocator_ASTNode {
    #[inline]
    pub unsafe fn destroy_ASTNode_0(p1: allocator_ASTNode, __p: *mut ASTNode) { __destroy_at_ASTNode(__p); }
}

impl allocator_traits_allocator_IRObject {
    #[inline]
    pub unsafe fn destroy_IRObject_0(p1: allocator_IRObject, __p: *mut IRObject) { __destroy_at_IRObject(__p); }
}

impl allocator_traits_allocator_Frame {
    #[inline]
    pub unsafe fn destroy_Frame_0(p1: allocator_Frame, __p: *mut Frame) { __destroy_at_Frame(__p); }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn destroy_Entry_0(p1: allocator_Entry, __p: *mut PrefilterTree_Entry) { __destroy_at_Entry(__p); }
}

impl allocator_traits_e350 {
    #[inline]
    pub unsafe fn destroy_3fda(p1: allocator_5354, __p: *mut pair_const_string_unique_ptr_Entry) {
        __destroy_at_60bb(__p);
    }
}

impl allocator_traits_0f2d {
    #[inline]
    pub unsafe fn destroy_pair_const_string_CachedKey_0(p1: allocator_1011, __p: *mut pair_const_string_CachedKey) {
        __destroy_at_pair_const_string_CachedKey(__p);
    }
}

impl allocator_traits_5f42 {
    #[inline]
    pub unsafe fn destroy_pair_const_usize_string_0(p1: allocator_9b15, __p: *mut pair_const_usize_string) {
        __destroy_at_pair_const_usize_string(__p);
    }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn destroy_CopyableAny_0(p1: allocator___list_node_CopyableAny_void_ptr, __p: *mut CopyableAny) {
        __destroy_at_CopyableAny(__p);
    }
}

impl allocator_traits_ecc9 {
    #[inline]
    pub unsafe fn destroy_pair_unique_ptr_Task_TimeTicks_0(
        p1: allocator_5206,
        __p: *mut pair_unique_ptr_Task_TimeTicks,
    ) {
        __destroy_at_pair_unique_ptr_Task_TimeTicks(__p);
    }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn destroy_d9db(p1: allocator_92fa, __p: *mut tuple_5bd2) { __destroy_at_c93c(__p); }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn destroy_tuple_string_CopyableAny_0(p1: allocator_bf8c, __p: *mut tuple_string_CopyableAny) {
        __destroy_at_tuple_string_CopyableAny(__p);
    }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn destroy_e82e(p1: allocator_5221, __p: *mut tuple_d73d) { __destroy_at_cf42(__p); }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn destroy_8ea2(p1: allocator_514c, __p: *mut variant_37e9) { __destroy_at_4c7b(__p); }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn destroy_JumpTablePatcher_0(p1: allocator_750f, __p: *mut JumpTablePatcher) {
        __destroy_at_JumpTablePatcher(__p);
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn destroy_JumpTableRunner_0(p1: allocator_be29, __p: *mut JumpTableRunner) {
        __destroy_at_JumpTableRunner(__p);
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn destroy_ThreadWithNewIsolate_0(p1: allocator_8b79, __p: *mut ThreadWithNewIsolate) {
        __destroy_at_ThreadWithNewIsolate(__p);
    }
}

impl allocator_traits_a763 {
    #[inline]
    pub unsafe fn destroy_pair_const_i32_string_0(p1: allocator_d23a, __p: *mut pair_const_i32_string) {
        __destroy_at_pair_const_i32_string(__p);
    }
}

impl allocator_traits_5ee9 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Value_0(p1: allocator_856a, __p: *mut pair_const_string_Value) {
        __destroy_at_pair_const_string_Value(__p);
    }
}

impl allocator_traits_d581 {
    #[inline]
    pub unsafe fn destroy_3372(p1: allocator_c820, __p: *mut pair_const_string_9b1d) { __destroy_at_6b47(__p); }
}

impl allocator_traits_9089 {
    #[inline]
    pub unsafe fn destroy_f2ab(p1: allocator_176d, __p: *mut pair_const_string_5cdf) { __destroy_at_6a78(__p); }
}

impl allocator_traits_382c {
    #[inline]
    pub unsafe fn destroy_9d6f(p1: allocator_3e41, __p: *mut pair_const_string_ExportSnapshot) {
        __destroy_at_pair_const_string_ExportSnapshot(__p);
    }
}

impl allocator_traits_9a8d {
    #[inline]
    pub unsafe fn destroy_c37b(p1: allocator_5891, __p: *mut pair_const_string_Global_Module) {
        __destroy_at_pair_const_string_Global_Module(__p);
    }
}

impl allocator_traits_3b62 {
    #[inline]
    pub unsafe fn destroy_e879(p1: allocator_f882, __p: *mut pair_const_string_CapturedOperation) {
        __destroy_at_230f(__p);
    }
}

impl allocator_traits_20f0 {
    #[inline]
    pub unsafe fn destroy_07cc(p1: allocator_36cd, __p: *mut pair_const_string_CanonicalTypeIndex) {
        __destroy_at_ef49(__p);
    }
}

impl allocator_traits_9b20 {
    #[inline]
    pub unsafe fn destroy_pair_const_CrashKeyId_string_0(p1: allocator_88eb, __p: *mut pair_const_CrashKeyId_string) {
        __destroy_at_pair_const_CrashKeyId_string(__p);
    }
}

impl allocator_traits_1b3c {
    #[inline]
    pub unsafe fn destroy_1213(p1: allocator_87bb, __p: *mut pair_362a) { __destroy_at_b925(__p); }
}

impl allocator_traits_f050 {
    #[inline]
    pub unsafe fn destroy_1b49(p1: allocator_6e99, __p: *mut pair_0841) { __destroy_at_b38c(__p); }
}

impl allocator_traits_allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn destroy_list_CopyableAny_0(p1: allocator_list_CopyableAny, __p: *mut list_CopyableAny) {
        __destroy_at_list_CopyableAny(__p);
    }
}

impl allocator_traits_ae3e {
    #[inline]
    pub unsafe fn destroy_list_ElementOfImplCorpusType_0(
        p1: allocator_list_ElementOfImplCorpusType,
        __p: *mut list_ElementOfImplCorpusType,
    ) {
        __destroy_at_list_ElementOfImplCorpusType(__p);
    }
}

impl allocator_traits_allocator_list_i32 {
    #[inline]
    pub unsafe fn destroy_list_i32_0(p1: allocator_list_i32, __p: *mut list_i32) { __destroy_at_list_i32(__p); }
}

impl allocator_traits_allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn destroy_list_tuple_i8_0(p1: allocator_list_tuple_i8, __p: *mut list_tuple_i8) {
        __destroy_at_list_tuple_i8(__p);
    }
}

impl allocator_traits_03e2 {
    #[inline]
    pub unsafe fn destroy_af7c(p1: allocator_5308, __p: *mut list_db77) { __destroy_at_0c31(__p); }
}

impl allocator_traits_8be0 {
    #[inline]
    pub unsafe fn destroy_e95f(p1: allocator_8761, __p: *mut list_tuple_ElementOfImplCorpusType_u8) {
        __destroy_at_c5bd(__p);
    }
}

impl allocator_traits_f6d8 {
    #[inline]
    pub unsafe fn destroy_0794(p1: allocator_1143, __p: *mut list_6dd3) { __destroy_at_a2bd(__p); }
}

impl allocator_traits_f3f2 {
    #[inline]
    pub unsafe fn destroy_list_tuple_string_CopyableAny_0(
        p1: allocator_list_tuple_string_CopyableAny,
        __p: *mut list_tuple_string_CopyableAny,
    ) {
        __destroy_at_list_tuple_string_CopyableAny(__p);
    }
}

impl allocator_traits_6c13 {
    #[inline]
    pub unsafe fn destroy_85a9(p1: allocator_a590, __p: *mut list_ff33) { __destroy_at_a8e2(__p); }
}

impl allocator_traits_6738 {
    #[inline]
    pub unsafe fn destroy_c6f2(p1: allocator_cf61, __p: *mut list_98dd) { __destroy_at_8db9(__p); }
}

impl allocator_traits_d844 {
    #[inline]
    pub unsafe fn destroy_cb63(p1: allocator_8216, __p: *mut list_c7b7) { __destroy_at_8557(__p); }
}

impl allocator_traits_010a {
    #[inline]
    pub unsafe fn destroy_cbca(p1: allocator_eac5, __p: *mut list_c801) { __destroy_at_2e85(__p); }
}

impl allocator_traits_093e {
    #[inline]
    pub unsafe fn destroy_9ad0(p1: allocator_b34d, __p: *mut list_tuple_u8_ElementOfImplCorpusType) {
        __destroy_at_34ba(__p);
    }
}

impl allocator_traits_7a50 {
    #[inline]
    pub unsafe fn destroy_e316(p1: allocator_d288, __p: *mut list_24c3) { __destroy_at_2687(__p); }
}

impl allocator_traits_allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn destroy_map_i32_i32_0(p1: allocator_map_i32_i32, __p: *mut map_i32_i32) {
        __destroy_at_map_i32_i32(__p);
    }
}

impl allocator_traits_allocator_map_string_Value {
    #[inline]
    pub unsafe fn destroy_map_string_Value_0(p1: allocator_map_string_Value, __p: *mut map_string_Value) {
        __destroy_at_map_string_Value(__p);
    }
}

impl allocator_traits_allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn destroy_optional_ASTNode_0(p1: allocator_optional_ASTNode, __p: *mut optional_ASTNode) {
        __destroy_at_optional_ASTNode(__p);
    }
}

impl allocator_traits_a09b {
    #[inline]
    pub unsafe fn destroy_8c5d(p1: allocator_84fc, __p: *mut pair_const_i32_vector_ASTNode_ptr) {
        __destroy_at_f540(__p);
    }

    #[inline]
    pub unsafe fn destroy_pair_i32_vector_ASTNode_ptr_0(p1: allocator_84fc, __p: *mut pair_i32_vector_ASTNode_ptr) {
        __destroy_at_pair_i32_vector_ASTNode_ptr(__p);
    }
}

impl allocator_traits_7214 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_pair_fn_fn_0(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_const_string_pair_fn_fn,
    ) {
        __destroy_at_pair_const_string_pair_fn_fn(__p);
    }

    #[inline]
    pub unsafe fn destroy_pair_string_pair_fn_fn_0(
        p1: allocator_pair_const_string_pair_fn_fn,
        __p: *mut pair_string_pair_fn_fn,
    ) {
        __destroy_at_pair_string_pair_fn_fn(__p);
    }
}

impl allocator_traits_cfce {
    #[inline]
    pub unsafe fn destroy_7765(p1: allocator_8405, __p: *mut pair_const_string_f1fd) { __destroy_at_d043(__p); }

    #[inline]
    pub unsafe fn destroy_86ef(p1: allocator_8405, __p: *mut pair_string_unique_ptr_MoveOnlyAny) {
        __destroy_at_3ad6(__p);
    }
}

impl allocator_traits_089f {
    #[inline]
    pub unsafe fn destroy_d9d3(p1: allocator_8197, __p: *mut pair_span_const_u8_9d38) { __destroy_at_db2b(__p); }
}

impl allocator_traits_allocator_pair_string_Value {
    #[inline]
    pub unsafe fn destroy_pair_string_Value_0(p1: allocator_pair_string_Value, __p: *mut pair_string_Value) {
        __destroy_at_pair_string_Value(__p);
    }
}

impl allocator_traits_allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn destroy_pair_string_Regexp_ptr_0(
        p1: allocator_pair_string_Regexp_ptr,
        __p: *mut pair_string_Regexp_ptr,
    ) {
        __destroy_at_pair_string_Regexp_ptr(__p);
    }
}

impl allocator_traits_allocator_pair_string_usize {
    #[inline]
    pub unsafe fn destroy_pair_string_usize_0(p1: allocator_pair_string_usize, __p: *mut pair_string_usize) {
        __destroy_at_pair_string_usize(__p);
    }
}

impl allocator_traits_allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn destroy_pair_string_ByteSize_0(p1: allocator_pair_string_ByteSize, __p: *mut pair_string_ByteSize) {
        __destroy_at_pair_string_ByteSize(__p);
    }
}

impl allocator_traits_4dcf {
    #[inline]
    pub unsafe fn destroy_pair_vector_i32_vector_i32_0(
        p1: allocator_pair_vector_i32_vector_i32,
        __p: *mut pair_vector_i32_vector_i32,
    ) {
        __destroy_at_pair_vector_i32_vector_i32(__p);
    }
}

impl allocator_traits_8c8a {
    #[inline]
    pub unsafe fn destroy_d543(p1: allocator_faa9, __p: *mut pair_3bd7) { __destroy_at_911c(__p); }
}

impl allocator_traits_allocator_pair_u32_string {
    #[inline]
    pub unsafe fn destroy_pair_u32_string_0(p1: allocator_pair_u32_string, __p: *mut pair_u32_string) {
        __destroy_at_pair_u32_string(__p);
    }
}

impl allocator_traits_allocator_set_i32 {
    #[inline]
    pub unsafe fn destroy_set_i32_0(p1: allocator_set_i32, __p: *mut set_i32) { __destroy_at_set_i32(__p); }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_8ccd6,
        __p: *mut __Cr_shared_ptr_TestInfo_32115,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_49ddd(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_e90b8,
        __p: *mut __Cr_shared_ptr_TestInfo_48e9b,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_03922(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_3478e,
        __p: *mut __Cr_shared_ptr_TestInfo_a4087,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3fd2d(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_4d600,
        __p: *mut __Cr_shared_ptr_TestInfo_ace03,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ebddb(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_1705b,
        __p: *mut __Cr_shared_ptr_TestInfo_e1c50,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d5dae(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_1f10d,
        __p: *mut __Cr_shared_ptr_TestInfo_e090a,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ef75b(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_41b81,
        __p: *mut __Cr_shared_ptr_TestInfo_70141,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4e740(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_a593d,
        __p: *mut __Cr_shared_ptr_TestInfo_d1edd,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3e218(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_584f1,
        __p: *mut __Cr_shared_ptr_TestInfo_dd7a5,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9fb6d(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_6a51f,
        __p: *mut __Cr_shared_ptr_TestInfo_292c7,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_0259e(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_cb8e5,
        __p: *mut __Cr_shared_ptr_TestInfo_b1149,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_4ac0e(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_57e34,
        __p: *mut __Cr_shared_ptr_TestInfo_58c94,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_db4f1(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_2511b,
        __p: *mut __Cr_shared_ptr_TestInfo_47978,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_50246(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_9aaa4,
        __p: *mut __Cr_shared_ptr_TestInfo_a4fb9,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_243ad(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_094b5,
        __p: *mut __Cr_shared_ptr_TestInfo_8fbc1,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_dfb7c(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_6ce2e,
        __p: *mut __Cr_shared_ptr_TestInfo_acf37,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1cec3(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_14141,
        __p: *mut __Cr_shared_ptr_TestInfo_e733f,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_20f4b(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_1d3bc,
        __p: *mut __Cr_shared_ptr_TestInfo_906d9,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e8010(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_69515,
        __p: *mut __Cr_shared_ptr_TestInfo_36875,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_1a903(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_77cfb,
        __p: *mut __Cr_shared_ptr_TestInfo_ac99e,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_3693f(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_ded6c,
        __p: *mut __Cr_shared_ptr_TestInfo_d00de,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_e248b(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_f08de,
        __p: *mut __Cr_shared_ptr_TestInfo_03b8b,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3ef7(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_03c28,
        __p: *mut __Cr_shared_ptr_TestInfo_f29e3,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_6b103(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_626b4,
        __p: *mut __Cr_shared_ptr_TestInfo_01db1,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_24c4d(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_dd6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_26190,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_9a9e7(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_c9bd9,
        __p: *mut __Cr_shared_ptr_TestInfo_99cfa,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_f3e92(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_01699,
        __p: *mut __Cr_shared_ptr_TestInfo_9a36f,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_412a0(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_d9503,
        __p: *mut __Cr_shared_ptr_TestInfo_89a4d,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_a56cf(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_e0e62,
        __p: *mut __Cr_shared_ptr_TestInfo_22a01,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_ce472(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769 {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_fb6b8,
        __p: *mut __Cr_shared_ptr_TestInfo_b693c,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_c885d(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_5f218,
        __p: *mut __Cr_shared_ptr_TestInfo_42626,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_7d5cd(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_0f17a,
        __p: *mut __Cr_shared_ptr_TestInfo_4a05c,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_d0b09(__p);
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee {
    #[inline]
    pub unsafe fn destroy_shared_ptr_TestInfo_0(
        p1: __Cr_allocator_shared_ptr_TestInfo_37044,
        __p: *mut __Cr_shared_ptr_TestInfo_012c5,
    ) {
        __Cr___destroy_at_shared_ptr_TestInfo_shared_ptr_TestInfo_ptr_57_2e893(__p);
    }
}

impl allocator_traits_f9ec {
    #[inline]
    pub unsafe fn destroy_6899(p1: allocator_df65, __p: *mut tuple_CopyableAny_7dda) { __destroy_at_1b4f(__p); }
}

impl allocator_traits_c6ee {
    #[inline]
    pub unsafe fn destroy_eb58(p1: allocator_0c54, __p: *mut tuple_CopyableAny_aefe) { __destroy_at_91d1(__p); }
}

impl allocator_traits_c2ef {
    #[inline]
    pub unsafe fn destroy_tuple_CopyableAny_CopyableAny_0(
        p1: allocator_tuple_CopyableAny_CopyableAny,
        __p: *mut tuple_CopyableAny_CopyableAny,
    ) {
        __destroy_at_tuple_CopyableAny_CopyableAny(__p);
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn destroy_tuple_CopyableAny_0(p1: allocator_tuple_CopyableAny, __p: *mut tuple_CopyableAny) {
        __destroy_at_tuple_CopyableAny(__p);
    }
}

impl allocator_traits_7765 {
    #[inline]
    pub unsafe fn destroy_d465(p1: allocator_a6e7, __p: *mut tuple_b38f) { __destroy_at_4e15(__p); }
}

impl allocator_traits_a6b7 {
    #[inline]
    pub unsafe fn destroy_1121(p1: allocator_cd9a, __p: *mut tuple_1705) { __destroy_at_947c(__p); }
}

impl allocator_traits_802f {
    #[inline]
    pub unsafe fn destroy_cda6(p1: allocator_d5ef, __p: *mut tuple_c20e) { __destroy_at_94c0(__p); }
}

impl allocator_traits_4b9e {
    #[inline]
    pub unsafe fn destroy_5a77(p1: allocator_b739, __p: *mut tuple_5abf) { __destroy_at_94a2(__p); }
}

impl allocator_traits_c2b1 {
    #[inline]
    pub unsafe fn destroy_fc4e(p1: allocator_7c77, __p: *mut tuple_8723) { __destroy_at_8ac7(__p); }
}

impl allocator_traits_356e {
    #[inline]
    pub unsafe fn destroy_baa0(p1: allocator_7137, __p: *mut tuple_292b) { __destroy_at_c274(__p); }
}

impl allocator_traits_1aef {
    #[inline]
    pub unsafe fn destroy_a97c(p1: allocator_dc00, __p: *mut tuple_ASTNode_CopyableAny_CopyableAny) {
        __destroy_at_6dbe(__p);
    }
}

impl allocator_traits_fdee {
    #[inline]
    pub unsafe fn destroy_tuple_i32_i32_vector_u8_bool_0(
        p1: allocator_tuple_i32_i32_vector_u8_bool,
        __p: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        __destroy_at_tuple_i32_i32_vector_u8_bool(__p);
    }
}

impl allocator_traits_7082 {
    #[inline]
    pub unsafe fn destroy_tuple_i32_i32_vector_u8_0(
        p1: allocator_tuple_i32_i32_vector_u8,
        __p: *mut tuple_i32_i32_vector_u8,
    ) {
        __destroy_at_tuple_i32_i32_vector_u8(__p);
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn destroy_tuple_list_CopyableAny_0(
        p1: allocator_tuple_list_CopyableAny,
        __p: *mut tuple_list_CopyableAny,
    ) {
        __destroy_at_tuple_list_CopyableAny(__p);
    }
}

impl allocator_traits_2800 {
    #[inline]
    pub unsafe fn destroy_tuple_list_i32_list_i32_0(
        p1: allocator_tuple_list_i32_list_i32,
        __p: *mut tuple_list_i32_list_i32,
    ) {
        __destroy_at_tuple_list_i32_list_i32(__p);
    }
}

impl allocator_traits_453f {
    #[inline]
    pub unsafe fn destroy_6918(p1: allocator_d7fb, __p: *mut tuple_fff1) { __destroy_at_370e(__p); }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn destroy_08da(p1: allocator_24fb, __p: *mut tuple_list_tuple_string_CopyableAny) {
        __destroy_at_48e5(__p);
    }
}

impl allocator_traits_a4e9 {
    #[inline]
    pub unsafe fn destroy_ae6e(p1: allocator_dde4, __p: *mut tuple_4b37) { __destroy_at_4a10(__p); }
}

impl allocator_traits_7e6f {
    #[inline]
    pub unsafe fn destroy_eb8f(p1: allocator_07af, __p: *mut tuple_7018) { __destroy_at_21a5(__p); }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn destroy_608e(p1: allocator_1f0c, __p: *mut tuple_a178) { __destroy_at_efb4(__p); }
}

impl allocator_traits_058e {
    #[inline]
    pub unsafe fn destroy_a089(p1: allocator_4b70, __p: *mut tuple_5bd2) { __destroy_at_c93c(__p); }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn destroy_d1df(p1: allocator_63d3, __p: *mut tuple_44cc) { __destroy_at_b521(__p); }
}

impl allocator_traits_allocator_tuple_set_i32_set_i32 {
    #[inline]
    pub unsafe fn destroy_tuple_set_i32_set_i32_0(
        p1: allocator_tuple_set_i32_set_i32,
        __p: *mut tuple_set_i32_set_i32,
    ) {
        __destroy_at_tuple_set_i32_set_i32(__p);
    }
}

impl allocator_traits_8f5b {
    #[inline]
    pub unsafe fn destroy_tuple_string_CopyableAny_0(
        p1: allocator_tuple_string_CopyableAny,
        __p: *mut tuple_string_CopyableAny,
    ) {
        __destroy_at_tuple_string_CopyableAny(__p);
    }
}

impl allocator_traits_allocator_tuple_string_string {
    #[inline]
    pub unsafe fn destroy_tuple_string_string_0(p1: allocator_tuple_string_string, __p: *mut tuple_string_string) {
        __destroy_at_tuple_string_string(__p);
    }
}

impl allocator_traits_da38 {
    #[inline]
    pub unsafe fn destroy_tuple_string_Flags_vector_u8_0(
        p1: allocator_tuple_string_Flags_vector_u8,
        __p: *mut tuple_string_Flags_vector_u8,
    ) {
        __destroy_at_tuple_string_Flags_vector_u8(__p);
    }
}

impl allocator_traits_cbbc {
    #[inline]
    pub unsafe fn destroy_tuple_string_Flags_vector_u16_0(
        p1: allocator_tuple_string_Flags_vector_u16,
        __p: *mut tuple_string_Flags_vector_u16,
    ) {
        __destroy_at_tuple_string_Flags_vector_u16(__p);
    }
}

impl allocator_traits_allocator_tuple_string {
    #[inline]
    pub unsafe fn destroy_tuple_string_0(p1: allocator_tuple_string, __p: *mut tuple_string) {
        __destroy_at_tuple_string(__p);
    }
}

impl allocator_traits_d037 {
    #[inline]
    pub unsafe fn destroy_2fc3(p1: allocator_2c53, __p: *mut tuple_8356) { __destroy_at_62c3(__p); }
}

impl allocator_traits_f319 {
    #[inline]
    pub unsafe fn destroy_tuple_tuple_CopyableAny_0(
        p1: allocator_tuple_tuple_CopyableAny,
        __p: *mut tuple_tuple_CopyableAny,
    ) {
        __destroy_at_tuple_tuple_CopyableAny(__p);
    }
}

impl __Cr_allocator_traits_f702_ff702 {
    #[inline]
    pub unsafe fn destroy_c83a(p1: allocator_2ed2, __p: *mut tuple_59d1) { __destroy_at_2386(__p); }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn destroy_75d8(p1: allocator_cdb2, __p: *mut tuple_d73d) { __destroy_at_cf42(__p); }
}

impl allocator_traits_allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn destroy_tuple_vector_i32_i32_0(p1: allocator_tuple_vector_i32_i32, __p: *mut tuple_vector_i32_i32) {
        __destroy_at_tuple_vector_i32_i32(__p);
    }
}

impl allocator_traits_allocator_tuple_vector_Module {
    #[inline]
    pub unsafe fn destroy_tuple_vector_Module_0(p1: allocator_tuple_vector_Module, __p: *mut tuple_vector_Module) {
        __destroy_at_tuple_vector_Module(__p);
    }
}

impl allocator_traits_allocator_tuple_ModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy_tuple_ModuleGraphSpec_0(
        p1: allocator_tuple_ModuleGraphSpec,
        __p: *mut tuple_ModuleGraphSpec,
    ) {
        __destroy_at_tuple_ModuleGraphSpec(__p);
    }
}

impl allocator_traits_4b2b {
    #[inline]
    pub unsafe fn destroy_e3e5(p1: allocator_8319, __p: *mut tuple_WasmOpcode_ca5a) { __destroy_at_5442(__p); }
}

impl allocator_traits_43a1 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MutexTestThread_0(
        p1: allocator_unique_ptr_MutexTestThread,
        __p: *mut unique_ptr_MutexTestThread,
    ) {
        __destroy_at_unique_ptr_MutexTestThread(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn destroy_unique_ptr_u8_array_0(p1: allocator_unique_ptr_u8_array, __p: *mut unique_ptr_u8_array) {
        __destroy_at_unique_ptr_u8_array(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_u32_0(p1: allocator_unique_ptr_u32, __p: *mut unique_ptr_u32) {
        __destroy_at_unique_ptr_u32(__p);
    }
}

impl allocator_traits_0caa {
    #[inline]
    pub unsafe fn destroy_unique_ptr_DeserializeThread_0(
        p1: allocator_unique_ptr_DeserializeThread,
        __p: *mut unique_ptr_DeserializeThread,
    ) {
        __destroy_at_unique_ptr_DeserializeThread(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn destroy_unique_ptr_MergeThread_0(
        p1: allocator_unique_ptr_MergeThread,
        __p: *mut unique_ptr_MergeThread,
    ) {
        __destroy_at_unique_ptr_MergeThread(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn destroy_unique_ptr_CachedData_0(
        p1: allocator_unique_ptr_CachedData,
        __p: *mut unique_ptr_CachedData,
    ) {
        __destroy_at_unique_ptr_CachedData(__p);
    }
}

impl allocator_traits_e705 {
    #[inline]
    pub unsafe fn destroy_0a4e(
        p1: allocator_unique_ptr_ConsumeCodeCacheTask,
        __p: *mut unique_ptr_ConsumeCodeCacheTask,
    ) {
        __destroy_at_unique_ptr_ConsumeCodeCacheTask(__p);
    }
}

impl allocator_traits_8cbf {
    #[inline]
    pub unsafe fn destroy_cacc(p1: allocator_a669, __p: *mut unique_ptr_ConcurrentAllocationThread) {
        __destroy_at_7dcd(__p);
    }
}

impl allocator_traits_66da {
    #[inline]
    pub unsafe fn destroy_f2c2(p1: allocator_1dbf, __p: *mut unique_ptr_IdentityMapOnClientThread) {
        __destroy_at_f36d(__p);
    }
}

impl allocator_traits_0af8 {
    #[inline]
    pub unsafe fn destroy_6f99(
        p1: allocator_unique_ptr_InfiniteLooperThread,
        __p: *mut unique_ptr_InfiniteLooperThread,
    ) {
        __destroy_at_unique_ptr_InfiniteLooperThread(__p);
    }
}

impl allocator_traits_1331 {
    #[inline]
    pub unsafe fn destroy_760a(p1: allocator_1c93, __p: *mut unique_ptr_9903) { __destroy_at_3f29(__p); }
}

impl allocator_traits_44d4 {
    #[inline]
    pub unsafe fn destroy_5a9e(p1: allocator_bedc, __p: *mut unique_ptr_SharedFixedArrayAllocationThread) {
        __destroy_at_4e28(__p);
    }
}

impl allocator_traits_610d {
    #[inline]
    pub unsafe fn destroy_a25b(p1: allocator_2981, __p: *mut unique_ptr_c5fa) { __destroy_at_a363(__p); }
}

impl allocator_traits_9488 {
    #[inline]
    pub unsafe fn destroy_1e00(p1: allocator_329d, __p: *mut unique_ptr_SharedMapSpaceAllocationThread) {
        __destroy_at_d7b7(__p);
    }
}

impl allocator_traits_ca40 {
    #[inline]
    pub unsafe fn destroy_4d8c(p1: allocator_589b, __p: *mut unique_ptr_SharedOldSpaceAllocationThread) {
        __destroy_at_012c(__p);
    }
}

impl allocator_traits_e258 {
    #[inline]
    pub unsafe fn destroy_99c6(p1: allocator_d9a9, __p: *mut unique_ptr_6b6d) { __destroy_at_fff4(__p); }
}

impl allocator_traits_4ba0 {
    #[inline]
    pub unsafe fn destroy_3405(p1: allocator_e56d, __p: *mut unique_ptr_c1d7) { __destroy_at_1ab3(__p); }
}

impl allocator_traits_a5fb {
    #[inline]
    pub unsafe fn destroy_4872(p1: allocator_ed8e, __p: *mut unique_ptr_b3bc) { __destroy_at_0690(__p); }
}

impl allocator_traits_d86a {
    #[inline]
    pub unsafe fn destroy_277f(p1: allocator_c60f, __p: *mut unique_ptr_TestingAssemblerBuffer) {
        __destroy_at_fa1b(__p);
    }
}

impl allocator_traits_7982 {
    #[inline]
    pub unsafe fn destroy_108a(p1: allocator_c7f2, __p: *mut unique_ptr_IsolateAllocatingThread) {
        __destroy_at_0e2d(__p);
    }
}

impl allocator_traits_fc9a {
    #[inline]
    pub unsafe fn destroy_4710(p1: allocator_32cd, __p: *mut variant_CopyableAny_dc04) { __destroy_at_a45d(__p); }
}

impl allocator_traits_b355 {
    #[inline]
    pub unsafe fn destroy_464b(p1: allocator_a290, __p: *mut variant_CopyableAny_f486) { __destroy_at_1d73(__p); }
}

impl allocator_traits_7d3b {
    #[inline]
    pub unsafe fn destroy_7d62(p1: allocator_aca7, __p: *mut variant_d3fa) { __destroy_at_a1ab(__p); }
}

impl allocator_traits_ce48 {
    #[inline]
    pub unsafe fn destroy_c2e8(p1: allocator_c0b9, __p: *mut variant_e1d0) { __destroy_at_e333(__p); }
}

impl allocator_traits_6ccf {
    #[inline]
    pub unsafe fn destroy_e9cd(p1: allocator_856f, __p: *mut variant_00fe) { __destroy_at_e3c5(__p); }
}

impl allocator_traits_4df1 {
    #[inline]
    pub unsafe fn destroy_9668(p1: allocator_1975, __p: *mut variant_37e9) { __destroy_at_4c7b(__p); }
}

impl allocator_traits_c1a2 {
    #[inline]
    pub unsafe fn destroy_72fe(p1: allocator_4b02, __p: *mut variant_FunctionType_a37b) { __destroy_at_b893(__p); }
}

impl allocator_traits_allocator_vector_Value {
    #[inline]
    pub unsafe fn destroy_vector_Value_0(p1: allocator_vector_Value, __p: *mut __Cr_vector_Value_e452e) {
        __destroy_at_vector_Value(__p);
    }
}

impl allocator_traits_7df7 {
    #[inline]
    pub unsafe fn destroy_vector_LastEdgeAndCounter_0(
        p1: allocator_vector_LastEdgeAndCounter,
        __p: *mut vector_LastEdgeAndCounter,
    ) {
        __destroy_at_vector_LastEdgeAndCounter(__p);
    }
}

impl allocator_traits_allocator_vector_bool {
    #[inline]
    pub unsafe fn destroy_vector_bool_0(p1: allocator_vector_bool, __p: *mut vector_bool) {
        __destroy_at_vector_bool(__p);
    }
}

impl allocator_traits_allocator_vector_Edge {
    #[inline]
    pub unsafe fn destroy_vector_Edge_0(p1: allocator_vector_Edge, __p: *mut vector_Edge) {
        __destroy_at_vector_Edge(__p);
    }
}

impl allocator_traits_3a17 {
    #[inline]
    pub unsafe fn destroy_vector_DriverActionSpec_0(
        p1: allocator_vector_DriverActionSpec,
        __p: *mut vector_DriverActionSpec,
    ) {
        __destroy_at_vector_DriverActionSpec(__p);
    }
}

impl allocator_traits_allocator_vector_EdgeSpec {
    #[inline]
    pub unsafe fn destroy_vector_EdgeSpec_0(p1: allocator_vector_EdgeSpec, __p: *mut vector_EdgeSpec) {
        __destroy_at_vector_EdgeSpec(__p);
    }
}

impl __Cr_allocator_traits_f1b3_4f1b3 {
    #[inline]
    pub unsafe fn destroy_vector_SourceModuleSpec_0(
        p1: allocator_vector_SourceModuleSpec,
        __p: *mut vector_SourceModuleSpec,
    ) {
        __destroy_at_vector_SourceModuleSpec(__p);
    }
}

impl allocator_traits_allocator_vector_StmtSpec {
    #[inline]
    pub unsafe fn destroy_vector_StmtSpec_0(p1: allocator_vector_StmtSpec, __p: *mut vector_StmtSpec) {
        __destroy_at_vector_StmtSpec(__p);
    }
}

impl allocator_traits_0724 {
    #[inline]
    pub unsafe fn destroy_vector_SyntheticModuleKind_0(
        p1: allocator_vector_SyntheticModuleKind,
        __p: *mut vector_SyntheticModuleKind,
    ) {
        __destroy_at_vector_SyntheticModuleKind(__p);
    }
}

impl allocator_traits_allocator_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn destroy_vector_FuzzBinopOp_0(p1: allocator_vector_FuzzBinopOp, __p: *mut vector_FuzzBinopOp) {
        __destroy_at_vector_FuzzBinopOp(__p);
    }
}

impl allocator_traits_allocator_vector_FieldType {
    #[inline]
    pub unsafe fn destroy_vector_FieldType_0(p1: allocator_vector_FieldType, __p: *mut vector_FieldType) {
        __destroy_at_vector_FieldType(__p);
    }
}

impl allocator_traits_allocator_vector_Module {
    #[inline]
    pub unsafe fn destroy_vector_Module_0(p1: allocator_vector_Module, __p: *mut vector_Module) {
        __destroy_at_vector_Module(__p);
    }
}

impl allocator_traits_allocator_vector_RecursionGroup {
    #[inline]
    pub unsafe fn destroy_vector_RecursionGroup_0(
        p1: allocator_vector_RecursionGroup,
        __p: *mut vector_RecursionGroup,
    ) {
        __destroy_at_vector_RecursionGroup(__p);
    }
}

impl allocator_traits_allocator_vector_SubType {
    #[inline]
    pub unsafe fn destroy_vector_SubType_0(p1: allocator_vector_SubType, __p: *mut vector_SubType) {
        __destroy_at_vector_SubType(__p);
    }
}

impl allocator_traits_allocator_vector_ValType {
    #[inline]
    pub unsafe fn destroy_vector_ValType_0(p1: allocator_vector_ValType, __p: *mut vector_ValType) {
        __destroy_at_vector_ValType(__p);
    }
}

impl allocator_traits_allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_i32_ref_0(p1: allocator_Matcher_i32_ref, __p: *mut Matcher_i32_ref) {
        __destroy_at_Matcher_i32_ref(__p);
    }
}

impl allocator_traits_e9ea {
    #[inline]
    pub unsafe fn destroy_afe2(p1: allocator_6cb4, __p: *mut Matcher_f37d) { __destroy_at_d078(__p); }
}

impl allocator_traits_allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_string_ref_0(p1: allocator_Matcher_string_ref, __p: *mut Matcher_string_ref) {
        __destroy_at_Matcher_string_ref(__p);
    }
}

impl allocator_traits_allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_u8_ref_0(p1: allocator_Matcher_u8_ref, __p: *mut Matcher_u8_ref) {
        __destroy_at_Matcher_u8_ref(__p);
    }
}

impl allocator_traits_allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_u32_ref_0(p1: allocator_Matcher_u32_ref, __p: *mut Matcher_u32_ref) {
        __destroy_at_Matcher_u32_ref(__p);
    }
}

impl allocator_traits_allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_u16_ref_0(p1: allocator_Matcher_u16_ref, __p: *mut Matcher_u16_ref) {
        __destroy_at_Matcher_u16_ref(__p);
    }
}

impl allocator_traits_867a {
    #[inline]
    pub unsafe fn destroy_Matcher_TryAbortResult_ref_0(
        p1: allocator_Matcher_TryAbortResult_ref,
        __p: *mut Matcher_TryAbortResult_ref,
    ) {
        __destroy_at_Matcher_TryAbortResult_ref(__p);
    }
}

impl allocator_traits_07c6 {
    #[inline]
    pub unsafe fn destroy_Matcher_BasicBlock_ptr_ref_0(
        p1: allocator_Matcher_BasicBlock_ptr_ref,
        __p: *mut Matcher_BasicBlock_ptr_ref,
    ) {
        __destroy_at_Matcher_BasicBlock_ptr_ref(__p);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn destroy_Matcher_Node_ptr_0(p1: allocator_Matcher_Node_ptr, __p: *mut Matcher_Node_ptr) {
        __destroy_at_Matcher_Node_ptr(__p);
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn destroy_Matcher_Node_ptr_ref_0(p1: allocator_Matcher_Node_ptr_ref, __p: *mut Matcher_Node_ptr_ref) {
        __destroy_at_Matcher_Node_ptr_ref(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_3ca1b {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_12dd2,
        __p: *mut testing_OnceAction_fn_b5201,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a21f4(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_a5e62 {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_01d1c,
        __p: *mut testing_OnceAction_fn_5842d,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_d3c44(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_551fb {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_c1490,
        __p: *mut testing_OnceAction_fn_9f2f6,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_a49ad(__p);
    }
}

impl allocator_traits_39ba {
    #[inline]
    pub unsafe fn destroy_f3ba(p1: allocator_4941, __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32) {
        __destroy_at_e4f0(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_d0d7c {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_9d6ef,
        __p: *mut testing_OnceAction_fn_0502b,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_abc7a(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_2695a {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_55b5d,
        __p: *mut testing_OnceAction_fn_4c147,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_e9a69(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_51569 {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_545b0,
        __p: *mut testing_OnceAction_fn_4ad44,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_8a93e(__p);
    }
}

impl allocator_traits_4c9d {
    #[inline]
    pub unsafe fn destroy_e0d8(p1: allocator_e963, __p: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction) {
        __destroy_at_81d5(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_75a5a {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_9b26a,
        __p: *mut testing_OnceAction_fn_a9deb,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_046b4(__p);
    }
}

impl __Cr_allocator_traits_allocator_OnceAction_fn_054af {
    #[inline]
    pub unsafe fn destroy_OnceAction_fn_0(
        p1: __Cr_allocator_OnceAction_fn_8c7c9,
        __p: *mut testing_OnceAction_fn_b2a95,
    ) {
        __Cr___destroy_at_OnceAction_fn_OnceAction_fn_ptr_57_7fd67(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_be760 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_1058b,
        __p: *mut ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_55b70(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_edb87 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_f7089,
        __p: *mut ParameterizedTestSuiteInfo_d072_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ae9f0(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_0fb12 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_c6a93,
        __p: *mut ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_fab2b(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4c001,
        __p: *mut ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_59c7a(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_89f48 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_d342d,
        __p: *mut ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_cbc4b(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_a0773,
        __p: *mut ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_84242(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_579d5 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4d724,
        __p: *mut ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_01a62(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_06398 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_77d43,
        __p: *mut ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4e59b(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5eb46 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4a470,
        __p: *mut ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_6cc9f(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_def7f {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_d04da,
        __p: *mut ParameterizedTestSuiteInfo_9591_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9efa3(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5a05c {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4c1fc,
        __p: *mut ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_af519(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_90ced {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_c19dc,
        __p: *mut ParameterizedTestSuiteInfo_cc61_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_28481(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_30dd2 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_c462e,
        __p: *mut ParameterizedTestSuiteInfo_1ec9_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_bb76c(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_7491c {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_c37ff,
        __p: *mut ParameterizedTestSuiteInfo_f291_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c3d2f(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cac51 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_b4e96,
        __p: *mut ParameterizedTestSuiteInfo_d5b8_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_86d2d(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_040f5 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_1c79e,
        __p: *mut ParameterizedTestSuiteInfo_e542_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_8ebe3(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4a39 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_57bc6,
        __p: *mut ParameterizedTestSuiteInfo_6b70_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_46d0c(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4343 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_6feea,
        __p: *mut ParameterizedTestSuiteInfo_a031_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_77fde(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_51c2b {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_8782a,
        __p: *mut ParameterizedTestSuiteInfo_35d5_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_5b95b(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_e14cb {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_e7b66,
        __p: *mut ParameterizedTestSuiteInfo_86e2_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_436e4(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_272bc,
        __p: *mut ParameterizedTestSuiteInfo_ab71_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_f6705(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_92613 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_c0681,
        __p: *mut ParameterizedTestSuiteInfo_6818_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_2a00d(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_2ca35,
        __p: *mut ParameterizedTestSuiteInfo_ee71_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4f858(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cb277 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_b09ba,
        __p: *mut ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_260a5(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_26d92 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_2600a,
        __p: *mut ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_7b415(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f0682 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_ccda7,
        __p: *mut ParameterizedTestSuiteInfo_9090_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_45f33(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_ad493 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_9bea0,
        __p: *mut ParameterizedTestSuiteInfo_e22d_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_ad9f5(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_2b189 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4cebd,
        __p: *mut ParameterizedTestSuiteInfo_8d2e_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_c8259(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_1ee71 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_6e622,
        __p: *mut ParameterizedTestSuiteInfo_03b1_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9ccf2(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f333a {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_60d85,
        __p: *mut ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_9c111(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_62fdd {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_e6f6c,
        __p: *mut ParameterizedTestSuiteInfo_b4c7_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_4a14f(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_3ec31 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_4e9d8,
        __p: *mut ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_00495(__p);
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_a31a8 {
    #[inline]
    pub unsafe fn destroy_InstantiationInfo_0(
        p1: __Cr_allocator_InstantiationInfo_43040,
        __p: *mut ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo,
    ) {
        __Cr___destroy_at_InstantiationInfo_InstantiationInfo_ptr_57_296c7(__p);
    }
}

impl allocator_traits_allocator_OnceImpl_usize {
    #[inline]
    pub unsafe fn destroy_OnceImpl_usize_0(p1: allocator_OnceImpl_usize, __p: *mut ReturnAction_i32_OnceImpl_usize) {
        __destroy_at_OnceImpl_usize(__p);
    }
}

impl allocator_traits_allocator_ModuleGraphSpec {
    #[inline]
    pub unsafe fn destroy_ModuleGraphSpec_0(p1: allocator_ModuleGraphSpec, __p: *mut ModuleGraphSpec) {
        __destroy_at_ModuleGraphSpec(__p);
    }
}

impl allocator_traits_allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn destroy_SourceModuleSpec_0(p1: allocator_SourceModuleSpec, __p: *mut SourceModuleSpec) {
        __destroy_at_SourceModuleSpec(__p);
    }
}

impl allocator_traits_allocator_Global_Function {
    #[inline]
    pub unsafe fn destroy_Global_Function_0(p1: allocator_Global_Function, __p: *mut Global_Function) {
        __destroy_at_Global_Function(__p);
    }
}

impl allocator_traits_allocator_Global_Module {
    #[inline]
    pub unsafe fn destroy_Global_Module_0(p1: allocator_Global_Module, __p: *mut Global_Module) {
        __destroy_at_Global_Module(__p);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_93998 {
    #[inline]
    pub unsafe fn destroy_MockTaskRunner_0(p1: __Cr_allocator_MockTaskRunner_f73bf, __p: *mut MockTaskRunner) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_b720b(__p);
    }
}

impl allocator_traits_d8ef {
    #[inline]
    pub unsafe fn destroy_SnapshotSourceScopeData_0(
        p1: allocator_SnapshotSourceScopeData,
        __p: *mut SnapshotSourceScopeData,
    ) {
        __destroy_at_SnapshotSourceScopeData(__p);
    }
}

impl allocator_traits_allocator_VariableDefinition {
    #[inline]
    pub unsafe fn destroy_VariableDefinition_0(p1: allocator_VariableDefinition, __p: *mut VariableDefinition) {
        __destroy_at_VariableDefinition(__p);
    }
}

impl __Cr_allocator_traits_allocator_Chunk_c9432 {
    #[inline]
    pub unsafe fn destroy_Chunk_0(p1: __Cr_allocator_Chunk_ad100, __p: *mut Collector_i32_Chunk) {
        __destroy_at_Chunk(__p);
    }
}

impl allocator_traits_allocator_DeleteCounter {
    #[inline]
    pub unsafe fn destroy_DeleteCounter_0(p1: allocator_DeleteCounter, __p: *mut DeleteCounter) {
        __destroy_at_DeleteCounter(__p);
    }
}

impl allocator_traits_allocator_GoldenCase {
    #[inline]
    pub unsafe fn destroy_GoldenCase_0(p1: allocator_GoldenCase, __p: *mut GoldenCase) { __destroy_at_GoldenCase(__p); }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_f4245 {
    #[inline]
    pub unsafe fn destroy_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_78e73,
        __p: *mut crate::test_::unittests::heap::memory_reducer_unittest::MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_9f008(__p);
    }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_destroy_TorqueMessage_0_allocator_TorqueMessage_ref_TorqueMessage_ptr_3_442db(
        p1: allocator_TorqueMessage,
        __p: *mut TorqueMessage,
    ) {
        __destroy_at_TorqueMessage(__p);
    }
}

impl allocator_traits_allocator_BreakPoint {
    #[inline]
    pub unsafe fn destroy_BreakPoint_0(p1: allocator_BreakPoint, __p: *mut BreakHandler_BreakPoint) {
        __destroy_at_BreakPoint(__p);
    }
}

impl allocator_traits_allocator_BreakpointValues {
    #[inline]
    pub unsafe fn destroy_BreakpointValues_0(
        p1: allocator_BreakpointValues,
        __p: *mut CollectValuesBreakHandler_BreakpointValues,
    ) {
        __destroy_at_BreakpointValues(__p);
    }
}

impl allocator_traits_allocator_CompileResolver {
    #[inline]
    pub unsafe fn destroy_CompileResolver_0(p1: allocator_CompileResolver, __p: *mut CompileResolver) {
        __destroy_at_CompileResolver(__p);
    }
}

impl allocator_traits_allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn destroy_DebugSideTableEntry_0(p1: allocator_DebugSideTableEntry, __p: *mut DebugSideTableEntry) {
        __destroy_at_DebugSideTableEntry(__p);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_abf78 {
    #[inline]
    pub unsafe fn destroy_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_dc469,
        __p: *mut MockPlatform_MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_3c3d3(__p);
    }
}

impl __Cr_allocator_traits_allocator_MockTaskRunner_9e78e {
    #[inline]
    pub unsafe fn destroy_MockTaskRunner_0(
        p1: __Cr_allocator_MockTaskRunner_70191,
        __p: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockTaskRunner,
    ) {
        __Cr___destroy_at_MockTaskRunner_MockTaskRunner_ptr_57_ebf23(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_9e8ce {
    #[inline]
    pub unsafe fn destroy_TestResolver_0(p1: __Cr_allocator_TestResolver_e0773, __p: *mut TestResolver) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_57_32757(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_a7f2c {
    #[inline]
    pub unsafe fn destroy_TestResolver_0(
        p1: __Cr_allocator_TestResolver_5deff,
        __p: *mut crate::test_::unittests::wasm::streaming_compilation_unittest::TestResolver,
    ) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_57_938c4(__p);
    }
}

impl allocator_traits_allocator_EmptyResolver {
    #[inline]
    pub unsafe fn destroy_EmptyResolver_0(p1: allocator_EmptyResolver, __p: *mut EmptyResolver) {
        __destroy_at_EmptyResolver(__p);
    }
}

impl allocator_traits_allocator_MetricsRecorder {
    #[inline]
    pub unsafe fn destroy_MetricsRecorder_0(p1: allocator_MetricsRecorder, __p: *mut MetricsRecorder) {
        __destroy_at_MetricsRecorder(__p);
    }
}

impl __Cr_allocator_traits_allocator_TestResolver_ddbe2 {
    #[inline]
    pub unsafe fn destroy_TestResolver_0(
        p1: __Cr_allocator_TestResolver_fa028,
        __p: *mut WasmCompileHelper_TestResolver,
    ) {
        __Cr___destroy_at_TestResolver_TestResolver_ptr_57_c89f9(__p);
    }
}

impl allocator_traits_allocator_FunctionType {
    #[inline]
    pub unsafe fn destroy_FunctionType_0(p1: allocator_FunctionType, __p: *mut FunctionType) {
        __destroy_at_FunctionType(__p);
    }
}

impl allocator_traits_allocator_Module {
    #[inline]
    pub unsafe fn destroy_Module_0(p1: allocator_Module, __p: *mut Module) { __destroy_at_Module(__p); }
}

impl allocator_traits_allocator_RecursionGroup {
    #[inline]
    pub unsafe fn destroy_RecursionGroup_0(p1: allocator_RecursionGroup, __p: *mut RecursionGroup) {
        __destroy_at_RecursionGroup(__p);
    }
}

impl allocator_traits_allocator_StructType {
    #[inline]
    pub unsafe fn destroy_StructType_0(p1: allocator_StructType, __p: *mut StructType) { __destroy_at_StructType(__p); }
}

impl allocator_traits_allocator_SubType {
    #[inline]
    pub unsafe fn destroy_SubType_0(p1: allocator_SubType, __p: *mut SubType) { __destroy_at_SubType(__p); }
}

impl __Cr_allocator_traits_allocator_Chunk_e572a {
    #[inline]
    pub unsafe fn max_size_allocator_Chunk_0(p1: __Cr_allocator_Chunk_773b5) -> usize {
        usize::MAX / size_of::<ChunkSource_Chunk>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_19c1b {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_6a8d4) -> usize {
        usize::MAX / size_of::<FlagOps_optional_string_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_38224 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_f7226) -> usize {
        usize::MAX / size_of::<FlagOps_usize_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_f875d {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_a841a) -> usize {
        usize::MAX / size_of::<FlagOps_bool_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_212ce {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_3edb0) -> usize {
        usize::MAX / size_of::<FlagOps_optional_bool_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_26597 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_0f074) -> usize {
        usize::MAX / size_of::<FlagOps_TimeBudgetType_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_a8904 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_36c80) -> usize {
        usize::MAX / size_of::<FlagOps_optional_usize_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_ce619 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_3cb66) -> usize {
        usize::MAX / size_of::<FlagOps_string_AlignedSpace>()
    }
}

impl __Cr_allocator_traits_allocator_AlignedSpace_2e40c {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedSpace_0(p1: __Cr_allocator_AlignedSpace_0b67f) -> usize {
        usize::MAX / size_of::<FlagOps_Duration_AlignedSpace>()
    }
}

impl allocator_traits_allocator_GenerationLimit {
    #[inline]
    pub unsafe fn max_size_allocator_GenerationLimit_0(p1: allocator_GenerationLimit) -> usize {
        usize::MAX / size_of::<Heap_GenerationSizesFromHeapSize_Test_TestBody_GenerationLimit>()
    }
}

impl __Cr_allocator_traits_allocator_Value_3ba48 {
    #[inline]
    pub unsafe fn max_size_allocator_Value_0(p1: __Cr_allocator_Value_56af6) -> usize {
        usize::MAX / size_of::<Value>()
    }
}

impl allocator_traits_allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn max_size_allocator_LastEdgeAndCounter_0(p1: allocator_LastEdgeAndCounter) -> usize {
        usize::MAX / size_of::<RegexpDFA_FindPathWithinLengthDFS_LastEdgeAndCounter>()
    }
}

impl allocator_traits_allocator_OldLimit {
    #[inline]
    pub unsafe fn max_size_allocator_OldLimit_0(p1: allocator_OldLimit) -> usize {
        usize::MAX / size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_OldLimit>()
    }
}

impl __Cr_allocator_traits_allocator_TestCase_02173 {
    #[inline]
    pub unsafe fn max_size_allocator_TestCase_0(p1: __Cr_allocator_TestCase_f53b5) -> usize {
        usize::MAX / size_of::<EncodeDecodeString8Test_ErrorCases_Test_TestBody_TestCase>()
    }
}

impl __Cr_allocator_traits_allocator_TestCase_768a2 {
    #[inline]
    pub unsafe fn max_size_allocator_TestCase_0(p1: __Cr_allocator_TestCase_db987) -> usize {
        usize::MAX / size_of::<EncodeDecodeBinaryTest_ErrorCases_Test_TestBody_TestCase>()
    }
}

impl __Cr_allocator_traits_allocator_TestCase_a5565 {
    #[inline]
    pub unsafe fn max_size_allocator_TestCase_0(p1: __Cr_allocator_TestCase_207b2) -> usize {
        usize::MAX / size_of::<EncodeDecodeInt32Test_DecodeErrorCases_Test_TestBody_TestCase>()
    }
}

impl __Cr_allocator_traits_allocator_TestCase_b58d1 {
    #[inline]
    pub unsafe fn max_size_allocator_TestCase_0(p1: __Cr_allocator_TestCase_d66e8) -> usize {
        usize::MAX / size_of::<EncodeDecodeString16Test_ErrorCases_Test_TestBody_TestCase>()
    }
}

impl __Cr_allocator_traits_allocator_Wrapped_973ae {
    #[inline]
    pub unsafe fn max_size_allocator_Wrapped_0(p1: __Cr_allocator_Wrapped_828e5) -> usize {
        usize::MAX / size_of::<StrongRootAllocatorTest_StructNotRetained_Test_TestBody_Wrapped>()
    }
}

impl __Cr_allocator_traits_allocator_Wrapped_9b602 {
    #[inline]
    pub unsafe fn max_size_allocator_Wrapped_0(p1: __Cr_allocator_Wrapped_b1da8) -> usize {
        usize::MAX / size_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>()
    }
}

impl allocator_traits_allocator_YoungLimit {
    #[inline]
    pub unsafe fn max_size_allocator_YoungLimit_0(p1: allocator_YoungLimit) -> usize {
        usize::MAX / size_of::<HeapTest_ExpectedGenerationLimitsForPhysicalMemory_Test_TestBody_YoungLimit>()
    }
}

impl allocator_traits_allocator_AnyInvocable_fn {
    #[inline]
    pub unsafe fn max_size_allocator_AnyInvocable_fn_0(p1: allocator_AnyInvocable_fn) -> usize {
        usize::MAX / size_of::<absl_AnyInvocable_fn_1c00c>()
    }
}

impl allocator_traits_allocator_AlignedType_1 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedType_1_0(p1: allocator_AlignedType_1) -> usize {
        usize::MAX / size_of::<AlignedType_1>()
    }
}

impl allocator_traits_allocator_AlignedType_2 {
    #[inline]
    pub unsafe fn max_size_allocator_AlignedType_2_0(p1: allocator_AlignedType_2) -> usize {
        usize::MAX / size_of::<AlignedType_2>()
    }
}

impl allocator_traits_allocator_const_string_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_string_ptr_0(p1: allocator_const_string_ptr) -> usize {
        usize::MAX / size_of::<*const string>()
    }
}

impl allocator_traits_e15f {
    #[inline]
    pub unsafe fn max_size_f571(p1: allocator_504b) -> usize {
        usize::MAX / size_of::<*const MatcherDescriberInterface>()
    }
}

impl allocator_traits_allocator_const_TestInfo_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_TestInfo_ptr_0(p1: allocator_const_TestInfo_ptr) -> usize {
        usize::MAX / size_of::<*const TestInfo>()
    }
}

impl allocator_traits_1065 {
    #[inline]
    pub unsafe fn max_size_58fb(p1: allocator_894b) -> usize {
        usize::MAX / size_of::<*const SnapshotSourceScopeData>()
    }
}

impl allocator_traits_30c9 {
    #[inline]
    pub unsafe fn max_size_4054(p1: allocator_const_HeapGraphEdge_ptr) -> usize {
        usize::MAX / size_of::<*const HeapGraphEdge>()
    }
}

impl allocator_traits_allocator_const_Operator_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Operator_ptr_0(p1: allocator_const_Operator_ptr) -> usize {
        usize::MAX / size_of::<*const Operator>()
    }
}

impl allocator_traits_allocator_const_SubType_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_SubType_ptr_0(p1: allocator_const_SubType_ptr) -> usize {
        usize::MAX / size_of::<*const SubType>()
    }
}

impl allocator_traits_allocator_const_void_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_void_ptr_0(p1: allocator_const_void_ptr) -> usize {
        usize::MAX / size_of::<*const rt::c_void>()
    }
}

impl allocator_traits_allocator_CustomSpaceIndex {
    #[inline]
    pub unsafe fn max_size_allocator_CustomSpaceIndex_0(p1: allocator_CustomSpaceIndex) -> usize {
        usize::MAX / size_of::<CustomSpaceIndex>()
    }
}

impl allocator_traits_allocator_Block {
    #[inline]
    pub unsafe fn max_size_allocator_Block_0(p1: allocator_Block) -> usize { usize::MAX / size_of::<Block>() }
}

impl allocator_traits_allocator_Allocation {
    #[inline]
    pub unsafe fn max_size_allocator_Allocation_0(p1: allocator_Allocation) -> usize {
        usize::MAX / size_of::<TestAllocationSampler_Allocation>()
    }
}

impl allocator_traits_d598 {
    #[inline]
    pub unsafe fn max_size_05ec(p1: allocator_375c) -> usize {
        usize::MAX / size_of::<BasicCrossThreadPersistent_GCed_69a7>()
    }
}

impl allocator_traits_ec2e {
    #[inline]
    pub unsafe fn max_size_b699(p1: allocator_3db1) -> usize {
        usize::MAX / size_of::<BasicCrossThreadPersistent_GCed_e4e9>()
    }
}

impl allocator_traits_a6a0 {
    #[inline]
    pub unsafe fn max_size_b4f0(p1: allocator_cf8a) -> usize { usize::MAX / size_of::<BasicMember_GCed_50b4>() }
}

impl allocator_traits_911e {
    #[inline]
    pub unsafe fn max_size_4c1b(p1: allocator_ce71) -> usize {
        usize::MAX / size_of::<internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4>()
    }
}

impl allocator_traits_9ff2 {
    #[inline]
    pub unsafe fn max_size_42fe(p1: allocator_75ea) -> usize {
        usize::MAX / size_of::<internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9>()
    }
}

impl allocator_traits_8099 {
    #[inline]
    pub unsafe fn max_size_b8f9(p1: allocator_e21a) -> usize {
        usize::MAX / size_of::<BasicPersistent_GCed_131072_161b>()
    }
}

impl allocator_traits_d8e0 {
    #[inline]
    pub unsafe fn max_size_7e1a(p1: allocator_8671) -> usize {
        usize::MAX / size_of::<BasicPersistent_GCed_240_StrongPersistentPolicy>()
    }
}

impl allocator_traits_03d6 {
    #[inline]
    pub unsafe fn max_size_24f3(p1: allocator_9b88) -> usize {
        usize::MAX / size_of::<BasicPersistent_GCed_8_StrongPersistentPolicy>()
    }
}

impl allocator_traits_d740 {
    #[inline]
    pub unsafe fn max_size_7f47(p1: allocator_77ff) -> usize {
        usize::MAX / size_of::<BasicPersistent_EphemeronKey_9f7d>()
    }
}

impl allocator_traits_allocator_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_HeapObjectHeader_ptr_0(p1: allocator_HeapObjectHeader_ptr) -> usize {
        usize::MAX / size_of::<*mut HeapObjectHeader>()
    }
}

impl allocator_traits_allocator_CopyableAny {
    #[inline]
    pub unsafe fn max_size_allocator_CopyableAny_0(p1: allocator_CopyableAny) -> usize {
        usize::MAX / size_of::<CopyableAny>()
    }
}

impl allocator_traits_allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn max_size_f1ed(p1: allocator_DictionaryEntry_string) -> usize {
        usize::MAX / size_of::<DictionaryEntry_string>()
    }
}

impl allocator_traits_08d8 {
    #[inline]
    pub unsafe fn max_size_9879(p1: allocator_DictionaryEntry_vector_i32) -> usize {
        usize::MAX / size_of::<DictionaryEntry_vector_i32>()
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn max_size_6175(p1: allocator_DictionaryEntry_vector_u8) -> usize {
        usize::MAX / size_of::<DictionaryEntry_vector_u8>()
    }
}

impl allocator_traits_f0ef {
    #[inline]
    pub unsafe fn max_size_1067(p1: allocator_DictionaryEntry_vector_u16) -> usize {
        usize::MAX / size_of::<DictionaryEntry_vector_u16>()
    }
}

impl allocator_traits_d9bd {
    #[inline]
    pub unsafe fn max_size_c398(p1: allocator_ElementOfImplCorpusType) -> usize {
        usize::MAX / size_of::<ElementOfImplCorpusType>()
    }
}

impl allocator_traits_allocator_FilePathAndData {
    #[inline]
    pub unsafe fn max_size_allocator_FilePathAndData_0(p1: allocator_FilePathAndData) -> usize {
        usize::MAX / size_of::<FilePathAndData>()
    }
}

impl allocator_traits_allocator_FuzzTest_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_FuzzTest_ptr_0(p1: allocator_FuzzTest_ptr) -> usize {
        usize::MAX / size_of::<*mut FuzzTest>()
    }
}

impl allocator_traits_allocator_FuzzTest {
    #[inline]
    pub unsafe fn max_size_allocator_FuzzTest_0(p1: allocator_FuzzTest) -> usize { usize::MAX / size_of::<FuzzTest>() }
}

impl allocator_traits_allocator_Input_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Input_ptr_0(p1: allocator_Input_ptr) -> usize {
        usize::MAX / size_of::<*mut FuzzTestFuzzerImpl_Input>()
    }
}

impl allocator_traits_allocator_Input {
    #[inline]
    pub unsafe fn max_size_allocator_Input_0(p1: allocator_Input) -> usize {
        usize::MAX / size_of::<FuzzTestFuzzerImpl_Input>()
    }
}

impl allocator_traits_allocator_Edge {
    #[inline]
    pub unsafe fn max_size_allocator_Edge_0(p1: allocator_Edge) -> usize { usize::MAX / size_of::<RegexpDFA_Edge>() }
}

impl allocator_traits_allocator_StateTransition {
    #[inline]
    pub unsafe fn max_size_allocator_StateTransition_0(p1: allocator_StateTransition) -> usize {
        usize::MAX / size_of::<RegexpDFA_State_StateTransition>()
    }
}

impl allocator_traits_allocator_State {
    #[inline]
    pub unsafe fn max_size_allocator_State_0(p1: __Cr_allocator_State_8f3d0) -> usize {
        usize::MAX / size_of::<RegexpDFA_State>()
    }
}

impl allocator_traits_allocator_ASTNode_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_ASTNode_ptr_0(p1: allocator_ASTNode_ptr) -> usize {
        usize::MAX / size_of::<*mut ASTNode>()
    }
}

impl allocator_traits_allocator_ASTNode {
    #[inline]
    pub unsafe fn max_size_allocator_ASTNode_0(p1: allocator_ASTNode) -> usize { usize::MAX / size_of::<ASTNode>() }
}

impl allocator_traits_allocator_IRObject {
    #[inline]
    pub unsafe fn max_size_allocator_IRObject_0(p1: allocator_IRObject) -> usize { usize::MAX / size_of::<IRObject>() }
}

impl allocator_traits_allocator_State_ptr_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_State_ptr_ptr_0(p1: allocator_State_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut *mut DFA_State>()
    }
}

impl allocator_traits_allocator_State_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_State_ptr_0(p1: allocator_State_ptr) -> usize {
        usize::MAX / size_of::<*mut DFA_State>()
    }
}

impl allocator_traits_allocator_Frame {
    #[inline]
    pub unsafe fn max_size_allocator_Frame_0(p1: allocator_Frame) -> usize { usize::MAX / size_of::<Frame>() }
}

impl allocator_traits_allocator_InstCond {
    #[inline]
    pub unsafe fn max_size_allocator_InstCond_0(p1: allocator_InstCond) -> usize { usize::MAX / size_of::<InstCond>() }
}

impl allocator_traits_allocator_Job {
    #[inline]
    pub unsafe fn max_size_allocator_Job_0(p1: allocator_Job) -> usize { usize::MAX / size_of::<Job>() }
}

impl allocator_traits_allocator_AddState {
    #[inline]
    pub unsafe fn max_size_allocator_AddState_0(p1: allocator_AddState) -> usize {
        usize::MAX / size_of::<NFA_AddState>()
    }
}

impl allocator_traits_allocator_Thread_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Thread_ptr_0(p1: allocator_Thread_ptr) -> usize {
        usize::MAX / size_of::<*mut NFA_Thread>()
    }
}

impl allocator_traits_allocator_Thread {
    #[inline]
    pub unsafe fn max_size_allocator_Thread_0(p1: allocator_Thread) -> usize { usize::MAX / size_of::<NFA_Thread>() }
}

impl allocator_traits_allocator_Prefilter_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Prefilter_ptr_0(p1: allocator_Prefilter_ptr) -> usize {
        usize::MAX / size_of::<*mut Prefilter>()
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn max_size_allocator_Entry_0(p1: allocator_Entry) -> usize {
        usize::MAX / size_of::<PrefilterTree_Entry>()
    }
}

impl allocator_traits_allocator_Inst {
    #[inline]
    pub unsafe fn max_size_allocator_Inst_0(p1: allocator_Inst) -> usize { usize::MAX / size_of::<Prog_Inst>() }
}

impl allocator_traits_allocator_RE2_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_RE2_ptr_0(p1: allocator_RE2_ptr) -> usize { usize::MAX / size_of::<*mut RE2>() }
}

impl allocator_traits_allocator_Regexp_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Regexp_ptr_0(p1: allocator_Regexp_ptr) -> usize {
        usize::MAX / size_of::<*mut Regexp>()
    }
}

impl allocator_traits_allocator_RuneRange {
    #[inline]
    pub unsafe fn max_size_allocator_RuneRange_0(p1: allocator_RuneRange) -> usize {
        usize::MAX / size_of::<RuneRange>()
    }
}

impl __Cr_allocator_traits_allocator_IndexValue_ce9a8 {
    #[inline]
    pub unsafe fn max_size_allocator_IndexValue_0(p1: __Cr_allocator_IndexValue_31d6c) -> usize {
        usize::MAX / size_of::<SparseArray_i32_IndexValue>()
    }
}

impl __Cr_allocator_traits_allocator_IndexValue_2810d {
    #[inline]
    pub unsafe fn max_size_allocator_IndexValue_0(p1: __Cr_allocator_IndexValue_47070) -> usize {
        usize::MAX / size_of::<SparseArray_Thread_ptr_IndexValue>()
    }
}

impl allocator_traits_allocator_Splice {
    #[inline]
    pub unsafe fn max_size_allocator_Splice_0(p1: allocator_Splice) -> usize { usize::MAX / size_of::<Splice>() }
}

impl allocator_traits_allocator_WalkState_bool_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_bool_ptr_0(p1: allocator_WalkState_bool_ptr) -> usize {
        usize::MAX / size_of::<*mut WalkState_bool>()
    }
}

impl allocator_traits_allocator_WalkState_bool {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_bool_0(p1: allocator_WalkState_bool) -> usize {
        usize::MAX / size_of::<WalkState_bool>()
    }
}

impl allocator_traits_allocator_WalkState_i32_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_i32_ptr_0(p1: allocator_WalkState_i32_ptr) -> usize {
        usize::MAX / size_of::<*mut WalkState_i32>()
    }
}

impl allocator_traits_allocator_WalkState_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_i32_0(p1: allocator_WalkState_i32) -> usize {
        usize::MAX / size_of::<WalkState_i32>()
    }
}

impl allocator_traits_allocator_WalkState_Frag_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_Frag_ptr_0(p1: allocator_WalkState_Frag_ptr) -> usize {
        usize::MAX / size_of::<*mut WalkState_Frag>()
    }
}

impl allocator_traits_allocator_WalkState_Frag {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_Frag_0(p1: allocator_WalkState_Frag) -> usize {
        usize::MAX / size_of::<WalkState_Frag>()
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr_ptr {
    #[inline]
    pub unsafe fn max_size_d808(p1: allocator_WalkState_Info_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut WalkState_Info_ptr>()
    }
}

impl allocator_traits_allocator_WalkState_Info_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_Info_ptr_0(p1: allocator_WalkState_Info_ptr) -> usize {
        usize::MAX / size_of::<WalkState_Info_ptr>()
    }
}

impl allocator_traits_9094 {
    #[inline]
    pub unsafe fn max_size_8711(p1: allocator_WalkState_Regexp_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut WalkState_Regexp_ptr>()
    }
}

impl allocator_traits_allocator_WalkState_Regexp_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_WalkState_Regexp_ptr_0(p1: allocator_WalkState_Regexp_ptr) -> usize {
        usize::MAX / size_of::<WalkState_Regexp_ptr>()
    }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn max_size_allocator_i8_0(p1: allocator_i8) -> usize { usize::MAX / size_of::<i8>() }
}

impl allocator_traits_76c9 {
    #[inline]
    pub unsafe fn max_size_5a67(p1: allocator_3ee4) -> usize {
        usize::MAX / size_of::<__hash_node_const_i8_ptr_void_ptr>()
    }
}

impl allocator_traits_5448 {
    #[inline]
    pub unsafe fn max_size_f3d9(p1: allocator_c995) -> usize {
        usize::MAX / size_of::<__hash_node_const_HeapEntry_ptr_void_ptr>()
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn max_size_1b38(p1: allocator_a10f) -> usize { usize::MAX / size_of::<__hash_node_0dda>() }
}

impl allocator_traits_e350 {
    #[inline]
    pub unsafe fn max_size_b3f6(p1: allocator_5354) -> usize { usize::MAX / size_of::<__hash_node_e83b>() }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn max_size_25af(p1: allocator_9476) -> usize { usize::MAX / size_of::<__hash_node_5ff8>() }
}

impl allocator_traits_0f2d {
    #[inline]
    pub unsafe fn max_size_5860(p1: allocator_1011) -> usize { usize::MAX / size_of::<__hash_node_55b8>() }
}

impl allocator_traits_5f42 {
    #[inline]
    pub unsafe fn max_size_8f8c(p1: allocator_9b15) -> usize { usize::MAX / size_of::<__hash_node_3016>() }
}

impl allocator_traits_4135 {
    #[inline]
    pub unsafe fn max_size_3398(p1: allocator_ac17) -> usize { usize::MAX / size_of::<__hash_node_85c7>() }
}

impl allocator_traits_395e {
    #[inline]
    pub unsafe fn max_size_3538(p1: allocator_5241) -> usize {
        usize::MAX / size_of::<__hash_node_InlineCacheState_void_ptr>()
    }
}

impl allocator_traits_9ce5 {
    #[inline]
    pub unsafe fn max_size_5b1a(p1: allocator___hash_node_OpIndex_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_OpIndex_void_ptr>()
    }
}

impl allocator_traits_81fa {
    #[inline]
    pub unsafe fn max_size_346d(p1: allocator___hash_node_NodeType_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_NodeType_void_ptr>()
    }
}

impl allocator_traits_61b7 {
    #[inline]
    pub unsafe fn max_size_d3f4(p1: allocator_bf54) -> usize {
        usize::MAX / size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_7525d>()
    }
}

impl allocator_traits_8100 {
    #[inline]
    pub unsafe fn max_size_8108(p1: allocator_e69c) -> usize {
        usize::MAX / size_of::<__Cr___hash_node_MockJobHandle_ptr_void_ptr_c3294>()
    }
}

impl allocator_traits_85af {
    #[inline]
    pub unsafe fn max_size_a30e(p1: allocator_29d9) -> usize {
        usize::MAX / size_of::<__hash_node_CanonicalTypeIndex_void_ptr>()
    }
}

impl allocator_traits_786e {
    #[inline]
    pub unsafe fn max_size_6e4a(p1: allocator_af58) -> usize { usize::MAX / size_of::<*mut __hash_node_base_a077>() }
}

impl allocator_traits_0a76 {
    #[inline]
    pub unsafe fn max_size_75ea(p1: allocator_887d) -> usize { usize::MAX / size_of::<*mut __hash_node_base_f664>() }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn max_size_416b(p1: allocator_aecf) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5ed9>() }
}

impl allocator_traits_4c15 {
    #[inline]
    pub unsafe fn max_size_ffa7(p1: allocator_7444) -> usize { usize::MAX / size_of::<*mut __hash_node_base_ff68>() }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn max_size_dc16(p1: allocator_adf1) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5e66>() }
}

impl allocator_traits_23e3 {
    #[inline]
    pub unsafe fn max_size_7084(p1: allocator_f83b) -> usize { usize::MAX / size_of::<*mut __hash_node_base_1b82>() }
}

impl allocator_traits_d780 {
    #[inline]
    pub unsafe fn max_size_043b(p1: allocator_1172) -> usize { usize::MAX / size_of::<*mut __hash_node_base_0efd>() }
}

impl allocator_traits_d845 {
    #[inline]
    pub unsafe fn max_size_51b1(p1: allocator_9eac) -> usize { usize::MAX / size_of::<*mut __hash_node_base_6bce>() }
}

impl allocator_traits_e1ac {
    #[inline]
    pub unsafe fn max_size_30fc(p1: allocator_ddbe) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5825>() }
}

impl allocator_traits_5c54 {
    #[inline]
    pub unsafe fn max_size_9fe3(p1: allocator_69e3) -> usize {
        usize::MAX / size_of::<*mut __hash_node_base___hash_node_OpIndex_void_ptr_ptr>()
    }
}

impl allocator_traits_4b7f {
    #[inline]
    pub unsafe fn max_size_ffff(p1: allocator_f4dd) -> usize { usize::MAX / size_of::<*mut __hash_node_base_4205>() }
}

impl allocator_traits_7c2d {
    #[inline]
    pub unsafe fn max_size_9ce7(p1: allocator_951f) -> usize { usize::MAX / size_of::<*mut __hash_node_base_b491>() }
}

impl allocator_traits_0501 {
    #[inline]
    pub unsafe fn max_size_00b8(p1: allocator_63ff) -> usize { usize::MAX / size_of::<*mut __hash_node_base_8d7a>() }
}

impl allocator_traits_ae81 {
    #[inline]
    pub unsafe fn max_size_9568(p1: allocator_02e1) -> usize { usize::MAX / size_of::<*mut __hash_node_base_f396>() }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn max_size_dcaa(p1: allocator___list_node_CopyableAny_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_CopyableAny_void_ptr>()
    }
}

impl allocator_traits_5ed0 {
    #[inline]
    pub unsafe fn max_size_0278(p1: allocator_dd0b) -> usize {
        usize::MAX / size_of::<__list_node_ElementOfImplCorpusType_void_ptr>()
    }
}

impl allocator_traits_02c3 {
    #[inline]
    pub unsafe fn max_size_c092(p1: allocator___list_node_i32_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_i32_void_ptr>()
    }
}

impl allocator_traits_ecc9 {
    #[inline]
    pub unsafe fn max_size_170b(p1: allocator_5206) -> usize { usize::MAX / size_of::<__list_node_261e>() }
}

impl allocator_traits_39c4 {
    #[inline]
    pub unsafe fn max_size_f15e(p1: allocator___list_node_tuple_i8_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_tuple_i8_void_ptr>()
    }
}

impl allocator_traits_b894 {
    #[inline]
    pub unsafe fn max_size_bca9(p1: allocator_2903) -> usize { usize::MAX / size_of::<__list_node_6b16>() }
}

impl allocator_traits_819a {
    #[inline]
    pub unsafe fn max_size_2249(p1: allocator_6b8a) -> usize { usize::MAX / size_of::<__list_node_ba5d>() }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn max_size_e196(p1: allocator_92fa) -> usize { usize::MAX / size_of::<__list_node_4eab>() }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn max_size_fbe4(p1: allocator_bf8c) -> usize { usize::MAX / size_of::<__list_node_df83>() }
}

impl allocator_traits_a8cc {
    #[inline]
    pub unsafe fn max_size_b3ad(p1: allocator_822b) -> usize { usize::MAX / size_of::<__list_node_3af6>() }
}

impl allocator_traits_ed03 {
    #[inline]
    pub unsafe fn max_size_caf6(p1: allocator_0b87) -> usize { usize::MAX / size_of::<__list_node_3656>() }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn max_size_81c8(p1: allocator_5221) -> usize { usize::MAX / size_of::<__list_node_ff9f>() }
}

impl allocator_traits_8600 {
    #[inline]
    pub unsafe fn max_size_f99b(p1: allocator_6304) -> usize { usize::MAX / size_of::<__list_node_6e62>() }
}

impl allocator_traits_e009 {
    #[inline]
    pub unsafe fn max_size_aef9(p1: allocator_2d38) -> usize { usize::MAX / size_of::<__list_node_a585>() }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn max_size_afc7(p1: allocator_514c) -> usize { usize::MAX / size_of::<__list_node_cdb3>() }
}

impl allocator_traits_1386 {
    #[inline]
    pub unsafe fn max_size_10fb(p1: allocator___list_node_usize_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_usize_void_ptr>()
    }
}

impl allocator_traits_6f41 {
    #[inline]
    pub unsafe fn max_size_e06b(p1: allocator_750f) -> usize {
        usize::MAX / size_of::<__list_node_JumpTablePatcher_void_ptr>()
    }
}

impl allocator_traits_3b36 {
    #[inline]
    pub unsafe fn max_size_8bd6(p1: allocator_be29) -> usize {
        usize::MAX / size_of::<__list_node_JumpTableRunner_void_ptr>()
    }
}

impl allocator_traits_d584 {
    #[inline]
    pub unsafe fn max_size_a74c(p1: allocator_8b79) -> usize {
        usize::MAX / size_of::<__list_node_ThreadWithNewIsolate_void_ptr>()
    }
}

impl allocator_traits_54bc {
    #[inline]
    pub unsafe fn max_size_4de3(p1: allocator_5460) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_c877b>()
    }
}

impl allocator_traits_5961 {
    #[inline]
    pub unsafe fn max_size_05e7(p1: allocator_9aa3) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_455e2>()
    }
}

impl allocator_traits_c451 {
    #[inline]
    pub unsafe fn max_size_18f7(p1: allocator_2638) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_87178>()
    }
}

impl allocator_traits_b6f3 {
    #[inline]
    pub unsafe fn max_size_2d67(p1: allocator_9c8f) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_106fe>()
    }
}

impl allocator_traits_d0ed {
    #[inline]
    pub unsafe fn max_size_e9ab(p1: allocator_d865) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_475dc>()
    }
}

impl allocator_traits_ea18 {
    #[inline]
    pub unsafe fn max_size_aa02(p1: allocator_af17) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_092f9>()
    }
}

impl allocator_traits_797b {
    #[inline]
    pub unsafe fn max_size_8740(p1: allocator_f0f8) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d1715>()
    }
}

impl allocator_traits_b9f6 {
    #[inline]
    pub unsafe fn max_size_416e(p1: allocator_2d86) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b77b0>()
    }
}

impl allocator_traits_dc1e {
    #[inline]
    pub unsafe fn max_size_8a94(p1: allocator_df2f) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b3e3c>()
    }
}

impl allocator_traits_8c77 {
    #[inline]
    pub unsafe fn max_size_d2e7(p1: allocator_d2f0) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_b9779>()
    }
}

impl allocator_traits_76c6 {
    #[inline]
    pub unsafe fn max_size_4333(p1: allocator_2245) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_77ca7>()
    }
}

impl allocator_traits_691e {
    #[inline]
    pub unsafe fn max_size_bc0b(p1: allocator_3b40) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_3f7df>()
    }
}

impl allocator_traits_3432 {
    #[inline]
    pub unsafe fn max_size_3ba8(p1: allocator_1d39) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_494bd>()
    }
}

impl allocator_traits_6563 {
    #[inline]
    pub unsafe fn max_size_ec42(p1: allocator_a283) -> usize {
        usize::MAX / size_of::<__Cr___shared_ptr_emplace_Lambda_allocator_Lambda_d4004>()
    }
}

impl allocator_traits_b4f9 {
    #[inline]
    pub unsafe fn max_size_b77c(p1: allocator_17cc) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_tuple_bool_bool_299d>()
    }
}

impl allocator_traits_40c9 {
    #[inline]
    pub unsafe fn max_size_9bce(p1: allocator_208e) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_1b76>() }
}

impl allocator_traits_233c {
    #[inline]
    pub unsafe fn max_size_736a(p1: allocator_baf7) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_b5db>() }
}

impl allocator_traits_402f {
    #[inline]
    pub unsafe fn max_size_f9b7(p1: allocator_c6eb) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_4d27>() }
}

impl allocator_traits_6373 {
    #[inline]
    pub unsafe fn max_size_a297(p1: allocator_be62) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_8bbb>() }
}

impl allocator_traits_bc3b {
    #[inline]
    pub unsafe fn max_size_d802(p1: allocator_0c7a) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_f34a>() }
}

impl allocator_traits_b14a {
    #[inline]
    pub unsafe fn max_size_c78e(p1: allocator_4abd) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_33cf>() }
}

impl allocator_traits_31a6 {
    #[inline]
    pub unsafe fn max_size_5416(p1: allocator_6aba) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_9193>() }
}

impl allocator_traits_4989 {
    #[inline]
    pub unsafe fn max_size_a199(p1: allocator_046f) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_61c0>()
    }
}

impl allocator_traits_1673 {
    #[inline]
    pub unsafe fn max_size_5895(p1: allocator_6132) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_3e31>()
    }
}

impl allocator_traits_5387 {
    #[inline]
    pub unsafe fn max_size_28c5(p1: allocator_eeef) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_6654>()
    }
}

impl allocator_traits_b4df {
    #[inline]
    pub unsafe fn max_size_5f44(p1: allocator_1ae5) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_e0c9>()
    }
}

impl allocator_traits_6824 {
    #[inline]
    pub unsafe fn max_size_59bb(p1: allocator_7986) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_88de>() }
}

impl allocator_traits_92be {
    #[inline]
    pub unsafe fn max_size_b4d1(p1: allocator_641b) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_1cdc>()
    }
}

impl allocator_traits_16b3 {
    #[inline]
    pub unsafe fn max_size_a7a0(p1: allocator_6e22) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_c866>()
    }
}

impl allocator_traits_5b9b {
    #[inline]
    pub unsafe fn max_size_2d14(p1: allocator_b5bf) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_d780>()
    }
}

impl allocator_traits_525b {
    #[inline]
    pub unsafe fn max_size_856d(p1: allocator_767c) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_5a6a>() }
}

impl allocator_traits_3816 {
    #[inline]
    pub unsafe fn max_size_96e0(p1: allocator_e2ac) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceAction_fn_1e17>()
    }
}

impl allocator_traits_d0fa {
    #[inline]
    pub unsafe fn max_size_5698(p1: allocator_4c58) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_OnceImpl_usize_97bf>()
    }
}

impl allocator_traits_5f1b {
    #[inline]
    pub unsafe fn max_size_f699(p1: allocator_3cba) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_DeleteNative_c9db>()
    }
}

impl allocator_traits_2bea {
    #[inline]
    pub unsafe fn max_size_a6a5(p1: allocator_fdb8) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_e102>() }
}

impl allocator_traits_37a4 {
    #[inline]
    pub unsafe fn max_size_21c5(p1: allocator_5bcc) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MockTaskRunner_f6a6>()
    }
}

impl allocator_traits_139a {
    #[inline]
    pub unsafe fn max_size_8546(p1: allocator_b431) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_DeleteCounter_22f4>()
    }
}

impl allocator_traits_4f5f {
    #[inline]
    pub unsafe fn max_size_422c(p1: allocator_45a4) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_2e6a>() }
}

impl allocator_traits_c27a {
    #[inline]
    pub unsafe fn max_size_b6ab(p1: allocator_b53f) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MockTaskRunner_605d>()
    }
}

impl allocator_traits_1e05 {
    #[inline]
    pub unsafe fn max_size_0501(p1: allocator_f212) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_CompileResolver_b6fb>()
    }
}

impl allocator_traits_2887 {
    #[inline]
    pub unsafe fn max_size_e257(p1: allocator_9669) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MockTaskRunner_a44e>()
    }
}

impl allocator_traits_4cf6 {
    #[inline]
    pub unsafe fn max_size_9706(p1: allocator_f5e3) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MockTaskRunner_68a3>()
    }
}

impl allocator_traits_3aa8 {
    #[inline]
    pub unsafe fn max_size_8b93(p1: allocator_1844) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_TestResolver_86cc>()
    }
}

impl allocator_traits_4c40 {
    #[inline]
    pub unsafe fn max_size_44fb(p1: allocator_2191) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_TestResolver_e693>()
    }
}

impl allocator_traits_4ef9 {
    #[inline]
    pub unsafe fn max_size_f5cf(p1: allocator_c329) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_EmptyResolver_1b3a>()
    }
}

impl allocator_traits_9393 {
    #[inline]
    pub unsafe fn max_size_0175(p1: allocator_8335) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_MetricsRecorder_be78>()
    }
}

impl allocator_traits_c2ce {
    #[inline]
    pub unsafe fn max_size_3081(p1: allocator_6712) -> usize {
        usize::MAX / size_of::<__shared_ptr_emplace_TestResolver_8383>()
    }
}

impl allocator_traits_2c66 {
    #[inline]
    pub unsafe fn max_size_8c13(p1: allocator_7a9c) -> usize { usize::MAX / size_of::<__tree_node_e37d>() }
}

impl allocator_traits_d9f6 {
    #[inline]
    pub unsafe fn max_size_8969(p1: allocator_154b) -> usize { usize::MAX / size_of::<__tree_node_2327>() }
}

impl allocator_traits_1ab6 {
    #[inline]
    pub unsafe fn max_size_3852(p1: allocator_0d14) -> usize {
        usize::MAX / size_of::<__tree_node_const_NotAssignable_ptr_void_ptr>()
    }
}

impl allocator_traits_4f89 {
    #[inline]
    pub unsafe fn max_size_38dc(p1: allocator_1c61) -> usize {
        usize::MAX / size_of::<__tree_node_BasePage_ptr_void_ptr>()
    }
}

impl allocator_traits_b033 {
    #[inline]
    pub unsafe fn max_size_3d3b(p1: allocator___tree_node_f64_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_f64_void_ptr>()
    }
}

impl allocator_traits_087d {
    #[inline]
    pub unsafe fn max_size_9b8f(p1: allocator___tree_node_f32_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_f32_void_ptr>()
    }
}

impl allocator_traits_4237 {
    #[inline]
    pub unsafe fn max_size_4057(p1: allocator___tree_node_i64_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_i64_void_ptr>()
    }
}

impl allocator_traits_21a6 {
    #[inline]
    pub unsafe fn max_size_d35b(p1: allocator___tree_node_isize_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_isize_void_ptr>()
    }
}

impl allocator_traits_72bf {
    #[inline]
    pub unsafe fn max_size_8058(p1: allocator___tree_node_RuneRange_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_RuneRange_void_ptr>()
    }
}

impl allocator_traits_60d7 {
    #[inline]
    pub unsafe fn max_size_ac48(p1: allocator___tree_node_i16_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_i16_void_ptr>()
    }
}

impl allocator_traits_e333 {
    #[inline]
    pub unsafe fn max_size_0db3(p1: allocator___tree_node_i8_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_i8_void_ptr>()
    }
}

impl allocator_traits_a763 {
    #[inline]
    pub unsafe fn max_size_2b53(p1: allocator_d23a) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_i32_string_void_ptr>()
    }
}

impl allocator_traits_3ac8 {
    #[inline]
    pub unsafe fn max_size_ac07(p1: allocator_e7c9) -> usize { usize::MAX / size_of::<__tree_node_d46e>() }
}

impl allocator_traits_289a {
    #[inline]
    pub unsafe fn max_size_fa14(p1: allocator_8295) -> usize { usize::MAX / size_of::<__tree_node_24d6>() }
}

impl allocator_traits_7139 {
    #[inline]
    pub unsafe fn max_size_438e(p1: allocator_c204) -> usize { usize::MAX / size_of::<__tree_node_caf4>() }
}

impl allocator_traits_1842 {
    #[inline]
    pub unsafe fn max_size_db30(p1: allocator_0e9e) -> usize { usize::MAX / size_of::<__tree_node_54d3>() }
}

impl allocator_traits_5ee9 {
    #[inline]
    pub unsafe fn max_size_0dce(p1: allocator_856a) -> usize { usize::MAX / size_of::<__tree_node_40e4>() }
}

impl allocator_traits_d581 {
    #[inline]
    pub unsafe fn max_size_9fac(p1: allocator_c820) -> usize { usize::MAX / size_of::<__tree_node_f348>() }
}

impl allocator_traits_9089 {
    #[inline]
    pub unsafe fn max_size_7362(p1: allocator_176d) -> usize { usize::MAX / size_of::<__tree_node_e372>() }
}

impl allocator_traits_382c {
    #[inline]
    pub unsafe fn max_size_1eeb(p1: allocator_3e41) -> usize { usize::MAX / size_of::<__tree_node_7ddf>() }
}

impl allocator_traits_9a8d {
    #[inline]
    pub unsafe fn max_size_01bd(p1: allocator_5891) -> usize { usize::MAX / size_of::<__tree_node_8d84>() }
}

impl allocator_traits_3b62 {
    #[inline]
    pub unsafe fn max_size_0355(p1: allocator_f882) -> usize { usize::MAX / size_of::<__tree_node_977d>() }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn max_size_87a8(p1: allocator_4e6e) -> usize { usize::MAX / size_of::<__tree_node_c7d7>() }
}

impl allocator_traits_20f0 {
    #[inline]
    pub unsafe fn max_size_8a8d(p1: allocator_36cd) -> usize { usize::MAX / size_of::<__tree_node_ce73>() }
}

impl allocator_traits_7925 {
    #[inline]
    pub unsafe fn max_size_5835(p1: allocator_8435) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_usize_bool_void_ptr>()
    }
}

impl allocator_traits_55f2 {
    #[inline]
    pub unsafe fn max_size_6307(p1: allocator_94d0) -> usize { usize::MAX / size_of::<__tree_node_1750>() }
}

impl allocator_traits_9b20 {
    #[inline]
    pub unsafe fn max_size_25eb(p1: allocator_88eb) -> usize { usize::MAX / size_of::<__tree_node_b088>() }
}

impl allocator_traits_2ebf {
    #[inline]
    pub unsafe fn max_size_34e2(p1: allocator_2c6d) -> usize { usize::MAX / size_of::<__tree_node_dc66>() }
}

impl allocator_traits_43be {
    #[inline]
    pub unsafe fn max_size_4773(p1: allocator_ef4a) -> usize { usize::MAX / size_of::<__tree_node_1bd3>() }
}

impl allocator_traits_1b3c {
    #[inline]
    pub unsafe fn max_size_b49a(p1: allocator_87bb) -> usize { usize::MAX / size_of::<__tree_node_0594>() }
}

impl allocator_traits_f050 {
    #[inline]
    pub unsafe fn max_size_1df2(p1: allocator_6e99) -> usize { usize::MAX / size_of::<__tree_node_5996>() }
}

impl allocator_traits_69af {
    #[inline]
    pub unsafe fn max_size_657d(p1: allocator_910e) -> usize { usize::MAX / size_of::<__tree_node_4573>() }
}

impl allocator_traits_4776 {
    #[inline]
    pub unsafe fn max_size_8ac1(p1: allocator_0e19) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_Key_Key_void_ptr>()
    }
}

impl allocator_traits_e4ce {
    #[inline]
    pub unsafe fn max_size_0826(p1: allocator_e324) -> usize { usize::MAX / size_of::<__tree_node_3c58>() }
}

impl allocator_traits_2da6 {
    #[inline]
    pub unsafe fn max_size_e5db(p1: allocator___tree_node_u8_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_u8_void_ptr>()
    }
}

impl allocator_traits_41ab {
    #[inline]
    pub unsafe fn max_size_f892(p1: allocator___tree_node_u64_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_u64_void_ptr>()
    }
}

impl allocator_traits_87e7 {
    #[inline]
    pub unsafe fn max_size_bfa5(p1: allocator___tree_node_u16_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_u16_void_ptr>()
    }
}

impl allocator_traits_f046 {
    #[inline]
    pub unsafe fn max_size_59f5(p1: allocator_b59d) -> usize {
        usize::MAX / size_of::<__tree_node_NormalPage_ptr_void_ptr>()
    }
}

impl allocator_traits_0a22 {
    #[inline]
    pub unsafe fn max_size_2d3c(p1: allocator_b7cd) -> usize {
        usize::MAX / size_of::<__tree_node_PositionTableEntry_void_ptr>()
    }
}

impl allocator_traits_4bd9 {
    #[inline]
    pub unsafe fn max_size_0cdd(p1: allocator___tree_node_Tagged_Smi_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_Tagged_Smi_void_ptr>()
    }
}

impl allocator_traits_25f8 {
    #[inline]
    pub unsafe fn max_size_aad2(p1: allocator_570f) -> usize {
        usize::MAX / size_of::<__tree_node_InstructionOperand_void_ptr>()
    }
}

impl allocator_traits_d12e {
    #[inline]
    pub unsafe fn max_size_45e3(p1: allocator___tree_node_OpIndex_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_OpIndex_void_ptr>()
    }
}

impl allocator_traits_dd06 {
    #[inline]
    pub unsafe fn max_size_d23f(p1: allocator___tree_node_Node_ptr_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_Node_ptr_void_ptr>()
    }
}

impl allocator_traits_allocator_array_f64_8 {
    #[inline]
    pub unsafe fn max_size_allocator_array_f64_8_0(p1: allocator_array_f64_8) -> usize {
        usize::MAX / size_of::<array_f64_8>()
    }
}

impl allocator_traits_allocator_array_f32_16 {
    #[inline]
    pub unsafe fn max_size_allocator_array_f32_16_0(p1: allocator_array_f32_16) -> usize {
        usize::MAX / size_of::<array_f32_16>()
    }
}

impl allocator_traits_allocator_array_f32_8 {
    #[inline]
    pub unsafe fn max_size_allocator_array_f32_8_0(p1: allocator_array_f32_8) -> usize {
        usize::MAX / size_of::<array_f32_8>()
    }
}

impl allocator_traits_allocator_array_i32_4 {
    #[inline]
    pub unsafe fn max_size_allocator_array_i32_4_0(p1: allocator_array_i32_4) -> usize {
        usize::MAX / size_of::<array_i32_4>()
    }
}

impl allocator_traits_allocator_array_i16_16 {
    #[inline]
    pub unsafe fn max_size_allocator_array_i16_16_0(p1: allocator_array_i16_16) -> usize {
        usize::MAX / size_of::<array_i16_16>()
    }
}

impl allocator_traits_allocator_array_i8_32 {
    #[inline]
    pub unsafe fn max_size_allocator_array_i8_32_0(p1: allocator_array_i8_32) -> usize {
        usize::MAX / size_of::<array_i8_32>()
    }
}

impl allocator_traits_allocator_array_u8_16 {
    #[inline]
    pub unsafe fn max_size_allocator_array_u8_16_0(p1: allocator_array_u8_16) -> usize {
        usize::MAX / size_of::<array_u8_16>()
    }
}

impl allocator_traits_allocator_array_u8_32 {
    #[inline]
    pub unsafe fn max_size_allocator_array_u8_32_0(p1: allocator_array_u8_32) -> usize {
        usize::MAX / size_of::<array_u8_32>()
    }
}

impl allocator_traits_allocator_array_usize_12 {
    #[inline]
    pub unsafe fn max_size_allocator_array_usize_12_0(p1: allocator_array_usize_12) -> usize {
        usize::MAX / size_of::<array_usize_12>()
    }
}

impl allocator_traits_allocator_array_usize_4 {
    #[inline]
    pub unsafe fn max_size_allocator_array_usize_4_0(p1: allocator_array_usize_4) -> usize {
        usize::MAX / size_of::<array_usize_4>()
    }
}

impl allocator_traits_allocator_array_usize_8 {
    #[inline]
    pub unsafe fn max_size_allocator_array_usize_8_0(p1: allocator_array_usize_8) -> usize {
        usize::MAX / size_of::<array_usize_8>()
    }
}

impl allocator_traits_allocator_array_u16_16 {
    #[inline]
    pub unsafe fn max_size_allocator_array_u16_16_0(p1: allocator_array_u16_16) -> usize {
        usize::MAX / size_of::<array_u16_16>()
    }
}

impl allocator_traits_allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn max_size_allocator_list_CopyableAny_0(p1: allocator_list_CopyableAny) -> usize {
        usize::MAX / size_of::<list_CopyableAny>()
    }
}

impl allocator_traits_ae3e {
    #[inline]
    pub unsafe fn max_size_66dc(p1: allocator_list_ElementOfImplCorpusType) -> usize {
        usize::MAX / size_of::<list_ElementOfImplCorpusType>()
    }
}

impl allocator_traits_allocator_list_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_list_i32_0(p1: allocator_list_i32) -> usize { usize::MAX / size_of::<list_i32>() }
}

impl allocator_traits_allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn max_size_allocator_list_tuple_i8_0(p1: allocator_list_tuple_i8) -> usize {
        usize::MAX / size_of::<list_tuple_i8>()
    }
}

impl allocator_traits_03e2 {
    #[inline]
    pub unsafe fn max_size_09a3(p1: allocator_5308) -> usize { usize::MAX / size_of::<list_db77>() }
}

impl allocator_traits_8be0 {
    #[inline]
    pub unsafe fn max_size_5461(p1: allocator_8761) -> usize {
        usize::MAX / size_of::<list_tuple_ElementOfImplCorpusType_u8>()
    }
}

impl allocator_traits_f6d8 {
    #[inline]
    pub unsafe fn max_size_74e4(p1: allocator_1143) -> usize { usize::MAX / size_of::<list_6dd3>() }
}

impl allocator_traits_f3f2 {
    #[inline]
    pub unsafe fn max_size_1a2c(p1: allocator_list_tuple_string_CopyableAny) -> usize {
        usize::MAX / size_of::<list_tuple_string_CopyableAny>()
    }
}

impl allocator_traits_6c13 {
    #[inline]
    pub unsafe fn max_size_f7ce(p1: allocator_a590) -> usize { usize::MAX / size_of::<list_ff33>() }
}

impl allocator_traits_6738 {
    #[inline]
    pub unsafe fn max_size_9fbe(p1: allocator_cf61) -> usize { usize::MAX / size_of::<list_98dd>() }
}

impl allocator_traits_d844 {
    #[inline]
    pub unsafe fn max_size_caf2(p1: allocator_8216) -> usize { usize::MAX / size_of::<list_c7b7>() }
}

impl allocator_traits_010a {
    #[inline]
    pub unsafe fn max_size_8424(p1: allocator_eac5) -> usize { usize::MAX / size_of::<list_c801>() }
}

impl allocator_traits_093e {
    #[inline]
    pub unsafe fn max_size_d40d(p1: allocator_b34d) -> usize {
        usize::MAX / size_of::<list_tuple_u8_ElementOfImplCorpusType>()
    }
}

impl allocator_traits_7a50 {
    #[inline]
    pub unsafe fn max_size_28d4(p1: allocator_d288) -> usize { usize::MAX / size_of::<list_24c3>() }
}

impl allocator_traits_allocator_map_i32_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_map_i32_i32_0(p1: allocator_map_i32_i32) -> usize {
        usize::MAX / size_of::<map_i32_i32>()
    }
}

impl allocator_traits_allocator_optional_ASTNode {
    #[inline]
    pub unsafe fn max_size_allocator_optional_ASTNode_0(p1: allocator_optional_ASTNode) -> usize {
        usize::MAX / size_of::<optional_ASTNode>()
    }
}

impl allocator_traits_allocator_optional_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_optional_i32_0(p1: allocator_optional_i32) -> usize {
        usize::MAX / size_of::<optional_i32>()
    }
}

impl allocator_traits_3b17 {
    #[inline]
    pub unsafe fn max_size_1e3e(p1: allocator_pair_const_i8_ptr_const_i8_ptr) -> usize {
        usize::MAX / size_of::<pair_const_i8_ptr_const_i8_ptr>()
    }
}

impl allocator_traits_4953 {
    #[inline]
    pub unsafe fn max_size_90a2(p1: allocator_pair_const_UseCounterFeature_i32) -> usize {
        usize::MAX / size_of::<pair_const_UseCounterFeature_i32>()
    }
}

impl allocator_traits_c72b {
    #[inline]
    pub unsafe fn max_size_7e8b(p1: allocator_pair_HeapObjectHeader_ptr_bool) -> usize {
        usize::MAX / size_of::<pair_HeapObjectHeader_ptr_bool>()
    }
}

impl allocator_traits_allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn max_size_allocator_pair_f64_usize_0(p1: allocator_pair_f64_usize) -> usize {
        usize::MAX / size_of::<pair_f64_usize>()
    }
}

impl allocator_traits_089f {
    #[inline]
    pub unsafe fn max_size_8d10(p1: allocator_8197) -> usize { usize::MAX / size_of::<pair_span_const_u8_9d38>() }
}

impl allocator_traits_allocator_pair_string_Regexp_ptr {
    #[inline]
    pub unsafe fn max_size_be2b(p1: allocator_pair_string_Regexp_ptr) -> usize {
        usize::MAX / size_of::<pair_string_Regexp_ptr>()
    }
}

impl allocator_traits_allocator_pair_string_usize {
    #[inline]
    pub unsafe fn max_size_allocator_pair_string_usize_0(p1: allocator_pair_string_usize) -> usize {
        usize::MAX / size_of::<pair_string_usize>()
    }
}

impl allocator_traits_allocator_pair_string_ByteSize {
    #[inline]
    pub unsafe fn max_size_allocator_pair_string_ByteSize_0(p1: allocator_pair_string_ByteSize) -> usize {
        usize::MAX / size_of::<pair_string_ByteSize>()
    }
}

impl allocator_traits_4dcf {
    #[inline]
    pub unsafe fn max_size_9b34(p1: allocator_pair_vector_i32_vector_i32) -> usize {
        usize::MAX / size_of::<pair_vector_i32_vector_i32>()
    }
}

impl allocator_traits_8c8a {
    #[inline]
    pub unsafe fn max_size_4ab6(p1: allocator_faa9) -> usize { usize::MAX / size_of::<pair_3bd7>() }
}

impl allocator_traits_allocator_pair_u32_string {
    #[inline]
    pub unsafe fn max_size_allocator_pair_u32_string_0(p1: allocator_pair_u32_string) -> usize {
        usize::MAX / size_of::<pair_u32_string>()
    }
}

impl allocator_traits_allocator_pair_usize_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_pair_usize_i32_0(p1: allocator_pair_usize_i32) -> usize {
        usize::MAX / size_of::<pair_usize_i32>()
    }
}

impl allocator_traits_a888 {
    #[inline]
    pub unsafe fn max_size_9e99(p1: allocator_0420) -> usize {
        usize::MAX / size_of::<pair_LocationOperand_LocationOperand>()
    }
}

impl allocator_traits_allocator_pair_fn_const_void_ptr {
    #[inline]
    pub unsafe fn max_size_ce44(p1: allocator_pair_fn_const_void_ptr) -> usize {
        usize::MAX / size_of::<pair_fn_const_void_ptr>()
    }
}

impl allocator_traits_d4f3 {
    #[inline]
    pub unsafe fn max_size_d419(p1: allocator_shared_ptr_ExpectationBase) -> usize {
        usize::MAX / size_of::<shared_ptr_ExpectationBase>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_df4c4 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_8ccd6) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_32115>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_ca19d {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_e90b8) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_48e9b>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_c95c2 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_3478e) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_a4087>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a1cd0 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_4d600) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_ace03>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_06e94 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_1705b) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_e1c50>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_0e7fa {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_1f10d) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_e090a>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a4f6b {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_41b81) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_70141>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_163db {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_a593d) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_d1edd>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0684 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_584f1) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_dd7a5>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_e335e {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_6a51f) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_292c7>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d34c0 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_cb8e5) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_b1149>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b4396 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_57e34) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_58c94>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_d734c {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_2511b) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_47978>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_9318e {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_9aaa4) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_a4fb9>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_48d21 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_094b5) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_8fbc1>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_dc52b {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_6ce2e) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_acf37>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_69b51 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_14141) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_e733f>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f0bc5 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_1d3bc) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_906d9>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_75542 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_69515) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_36875>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b0621 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_77cfb) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_ac99e>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_80236 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_ded6c) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_d00de>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_85421 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_f08de) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_03b8b>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_8ef71 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_03c28) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_f29e3>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1eb79 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_626b4) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_01db1>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_b7811 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_dd6b8) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_26190>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_65686 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_c9bd9) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_99cfa>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_a204e {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_01699) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_9a36f>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f6eed {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_d9503) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_89a4d>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1651e {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_e0e62) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_22a01>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_28769 {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_fb6b8) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_b693c>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_1692c {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_5f218) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_42626>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f9f2b {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_0f17a) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_4a05c>()
    }
}

impl __Cr_allocator_traits_allocator_shared_ptr_TestInfo_f73ee {
    #[inline]
    pub unsafe fn max_size_allocator_shared_ptr_TestInfo_0(p1: __Cr_allocator_shared_ptr_TestInfo_37044) -> usize {
        usize::MAX / size_of::<__Cr_shared_ptr_TestInfo_012c5>()
    }
}

impl allocator_traits_allocator_tuple_bool {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_bool_0(p1: allocator_tuple_bool) -> usize {
        usize::MAX / size_of::<tuple_bool>()
    }
}

impl allocator_traits_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_i8_0(p1: allocator_tuple_i8) -> usize { usize::MAX / size_of::<tuple_i8>() }
}

impl allocator_traits_allocator_tuple_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn max_size_5fd0(p1: allocator_tuple_const_i8_ptr_i32) -> usize {
        usize::MAX / size_of::<tuple_const_i8_ptr_i32>()
    }
}

impl allocator_traits_allocator_tuple_f64 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_f64_0(p1: allocator_tuple_f64) -> usize {
        usize::MAX / size_of::<tuple_f64>()
    }
}

impl allocator_traits_f9ec {
    #[inline]
    pub unsafe fn max_size_7b8f(p1: allocator_df65) -> usize { usize::MAX / size_of::<tuple_CopyableAny_7dda>() }
}

impl allocator_traits_c6ee {
    #[inline]
    pub unsafe fn max_size_ba05(p1: allocator_0c54) -> usize { usize::MAX / size_of::<tuple_CopyableAny_aefe>() }
}

impl allocator_traits_c2ef {
    #[inline]
    pub unsafe fn max_size_c547(p1: allocator_tuple_CopyableAny_CopyableAny) -> usize {
        usize::MAX / size_of::<tuple_CopyableAny_CopyableAny>()
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_CopyableAny_0(p1: allocator_tuple_CopyableAny) -> usize {
        usize::MAX / size_of::<tuple_CopyableAny>()
    }
}

impl allocator_traits_7765 {
    #[inline]
    pub unsafe fn max_size_e7af(p1: allocator_a6e7) -> usize { usize::MAX / size_of::<tuple_b38f>() }
}

impl allocator_traits_a6b7 {
    #[inline]
    pub unsafe fn max_size_a68b(p1: allocator_cd9a) -> usize { usize::MAX / size_of::<tuple_1705>() }
}

impl allocator_traits_802f {
    #[inline]
    pub unsafe fn max_size_9559(p1: allocator_d5ef) -> usize { usize::MAX / size_of::<tuple_c20e>() }
}

impl allocator_traits_4b9e {
    #[inline]
    pub unsafe fn max_size_3ae4(p1: allocator_b739) -> usize { usize::MAX / size_of::<tuple_5abf>() }
}

impl allocator_traits_c2b1 {
    #[inline]
    pub unsafe fn max_size_9fab(p1: allocator_7c77) -> usize { usize::MAX / size_of::<tuple_8723>() }
}

impl allocator_traits_9f84 {
    #[inline]
    pub unsafe fn max_size_d089(p1: allocator_2225) -> usize { usize::MAX / size_of::<tuple_59c5>() }
}

impl allocator_traits_ecd2 {
    #[inline]
    pub unsafe fn max_size_a064(p1: allocator_2503) -> usize { usize::MAX / size_of::<tuple_cefd>() }
}

impl allocator_traits_f7e8 {
    #[inline]
    pub unsafe fn max_size_eeec(p1: allocator_36b4) -> usize { usize::MAX / size_of::<tuple_225c>() }
}

impl allocator_traits_356e {
    #[inline]
    pub unsafe fn max_size_71de(p1: allocator_7137) -> usize { usize::MAX / size_of::<tuple_292b>() }
}

impl allocator_traits_24e9 {
    #[inline]
    pub unsafe fn max_size_1867(p1: allocator_tuple_ElementOfImplCorpusType_u8) -> usize {
        usize::MAX / size_of::<tuple_ElementOfImplCorpusType_u8>()
    }
}

impl allocator_traits_c93b {
    #[inline]
    pub unsafe fn max_size_bdd5(p1: allocator_tuple_ElementOfImplCorpusType) -> usize {
        usize::MAX / size_of::<tuple_ElementOfImplCorpusType>()
    }
}

impl allocator_traits_1aef {
    #[inline]
    pub unsafe fn max_size_9011(p1: allocator_dc00) -> usize {
        usize::MAX / size_of::<tuple_ASTNode_CopyableAny_CopyableAny>()
    }
}

impl allocator_traits_c21a {
    #[inline]
    pub unsafe fn max_size_a8e7(p1: allocator_tuple_i32_i32_tuple_i32) -> usize {
        usize::MAX / size_of::<tuple_i32_i32_tuple_i32>()
    }
}

impl allocator_traits_fdee {
    #[inline]
    pub unsafe fn max_size_70c8(p1: allocator_tuple_i32_i32_vector_u8_bool) -> usize {
        usize::MAX / size_of::<tuple_i32_i32_vector_u8_bool>()
    }
}

impl allocator_traits_7082 {
    #[inline]
    pub unsafe fn max_size_989d(p1: allocator_tuple_i32_i32_vector_u8) -> usize {
        usize::MAX / size_of::<tuple_i32_i32_vector_u8>()
    }
}

impl allocator_traits_allocator_tuple_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_i32_0(p1: allocator_tuple_i32) -> usize {
        usize::MAX / size_of::<tuple_i32>()
    }
}

impl allocator_traits_allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_array_i32_4_0(p1: allocator_tuple_array_i32_4) -> usize {
        usize::MAX / size_of::<tuple_array_i32_4>()
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn max_size_161b(p1: allocator_tuple_list_CopyableAny) -> usize {
        usize::MAX / size_of::<tuple_list_CopyableAny>()
    }
}

impl allocator_traits_2800 {
    #[inline]
    pub unsafe fn max_size_130f(p1: allocator_tuple_list_i32_list_i32) -> usize {
        usize::MAX / size_of::<tuple_list_i32_list_i32>()
    }
}

impl allocator_traits_453f {
    #[inline]
    pub unsafe fn max_size_b2cf(p1: allocator_d7fb) -> usize { usize::MAX / size_of::<tuple_fff1>() }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn max_size_804e(p1: allocator_24fb) -> usize {
        usize::MAX / size_of::<tuple_list_tuple_string_CopyableAny>()
    }
}

impl allocator_traits_a4e9 {
    #[inline]
    pub unsafe fn max_size_2b9e(p1: allocator_dde4) -> usize { usize::MAX / size_of::<tuple_4b37>() }
}

impl allocator_traits_7e6f {
    #[inline]
    pub unsafe fn max_size_9971(p1: allocator_07af) -> usize { usize::MAX / size_of::<tuple_7018>() }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn max_size_9a86(p1: allocator_1f0c) -> usize { usize::MAX / size_of::<tuple_a178>() }
}

impl allocator_traits_058e {
    #[inline]
    pub unsafe fn max_size_5ac6(p1: allocator_4b70) -> usize { usize::MAX / size_of::<tuple_5bd2>() }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn max_size_83cb(p1: allocator_63d3) -> usize { usize::MAX / size_of::<tuple_44cc>() }
}

impl allocator_traits_8f5b {
    #[inline]
    pub unsafe fn max_size_9261(p1: allocator_tuple_string_CopyableAny) -> usize {
        usize::MAX / size_of::<tuple_string_CopyableAny>()
    }
}

impl allocator_traits_allocator_tuple_string_string {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_string_string_0(p1: allocator_tuple_string_string) -> usize {
        usize::MAX / size_of::<tuple_string_string>()
    }
}

impl allocator_traits_allocator_tuple_string {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_string_0(p1: allocator_tuple_string) -> usize {
        usize::MAX / size_of::<tuple_string>()
    }
}

impl allocator_traits_d037 {
    #[inline]
    pub unsafe fn max_size_2e56(p1: allocator_2c53) -> usize { usize::MAX / size_of::<tuple_8356>() }
}

impl allocator_traits_f319 {
    #[inline]
    pub unsafe fn max_size_636a(p1: allocator_tuple_tuple_CopyableAny) -> usize {
        usize::MAX / size_of::<tuple_tuple_CopyableAny>()
    }
}

impl allocator_traits_6c44 {
    #[inline]
    pub unsafe fn max_size_7057(p1: allocator_419f) -> usize {
        usize::MAX / size_of::<tuple_tuple_ElementOfImplCorpusType>()
    }
}

impl __Cr_allocator_traits_f702_ff702 {
    #[inline]
    pub unsafe fn max_size_5737(p1: allocator_2ed2) -> usize { usize::MAX / size_of::<tuple_59d1>() }
}

impl allocator_traits_1ab5 {
    #[inline]
    pub unsafe fn max_size_7858(p1: allocator_2980) -> usize { usize::MAX / size_of::<tuple_07ea>() }
}

impl allocator_traits_7b2e {
    #[inline]
    pub unsafe fn max_size_75a1(p1: allocator_356a) -> usize { usize::MAX / size_of::<tuple_e895>() }
}

impl allocator_traits_450d {
    #[inline]
    pub unsafe fn max_size_2cb6(p1: allocator_72b9) -> usize { usize::MAX / size_of::<tuple_7caf>() }
}

impl allocator_traits_89aa {
    #[inline]
    pub unsafe fn max_size_6d05(p1: allocator_11ad) -> usize { usize::MAX / size_of::<tuple_8365>() }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn max_size_05da(p1: allocator_cdb2) -> usize { usize::MAX / size_of::<tuple_d73d>() }
}

impl allocator_traits_74ff {
    #[inline]
    pub unsafe fn max_size_be83(p1: allocator_d625) -> usize { usize::MAX / size_of::<tuple_f893>() }
}

impl allocator_traits_b623 {
    #[inline]
    pub unsafe fn max_size_9875(p1: allocator_tuple_variant_Flag_Flag) -> usize {
        usize::MAX / size_of::<tuple_variant_Flag_Flag>()
    }
}

impl allocator_traits_allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_vector_i32_i32_0(p1: allocator_tuple_vector_i32_i32) -> usize {
        usize::MAX / size_of::<tuple_vector_i32_i32>()
    }
}

impl allocator_traits_40bb {
    #[inline]
    pub unsafe fn max_size_f398(p1: allocator_tuple_u8_ElementOfImplCorpusType) -> usize {
        usize::MAX / size_of::<tuple_u8_ElementOfImplCorpusType>()
    }
}

impl allocator_traits_allocator_tuple_u32 {
    #[inline]
    pub unsafe fn max_size_allocator_tuple_u32_0(p1: allocator_tuple_u32) -> usize {
        usize::MAX / size_of::<tuple_u32>()
    }
}

impl allocator_traits_43a1 {
    #[inline]
    pub unsafe fn max_size_33ad(p1: allocator_unique_ptr_MutexTestThread) -> usize {
        usize::MAX / size_of::<unique_ptr_MutexTestThread>()
    }
}

impl allocator_traits_1cb2 {
    #[inline]
    pub unsafe fn max_size_8461(p1: allocator_unique_ptr_CustomSpaceBase) -> usize {
        usize::MAX / size_of::<unique_ptr_CustomSpaceBase>()
    }
}

impl allocator_traits_allocator_unique_ptr_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_i32_0(p1: allocator_unique_ptr_i32) -> usize {
        usize::MAX / size_of::<unique_ptr_i32>()
    }
}

impl allocator_traits_allocator_unique_ptr_u8_array {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_u8_array_0(p1: allocator_unique_ptr_u8_array) -> usize {
        usize::MAX / size_of::<unique_ptr_u8_array>()
    }
}

impl allocator_traits_allocator_unique_ptr_u32 {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_u32_0(p1: allocator_unique_ptr_u32) -> usize {
        usize::MAX / size_of::<unique_ptr_u32>()
    }
}

impl allocator_traits_0caa {
    #[inline]
    pub unsafe fn max_size_3744(p1: allocator_unique_ptr_DeserializeThread) -> usize {
        usize::MAX / size_of::<unique_ptr_DeserializeThread>()
    }
}

impl allocator_traits_allocator_unique_ptr_MergeThread {
    #[inline]
    pub unsafe fn max_size_a07e(p1: allocator_unique_ptr_MergeThread) -> usize {
        usize::MAX / size_of::<unique_ptr_MergeThread>()
    }
}

impl allocator_traits_allocator_unique_ptr_CachedData {
    #[inline]
    pub unsafe fn max_size_6cef(p1: allocator_unique_ptr_CachedData) -> usize {
        usize::MAX / size_of::<unique_ptr_CachedData>()
    }
}

impl allocator_traits_e705 {
    #[inline]
    pub unsafe fn max_size_8a57(p1: allocator_unique_ptr_ConsumeCodeCacheTask) -> usize {
        usize::MAX / size_of::<unique_ptr_ConsumeCodeCacheTask>()
    }
}

impl allocator_traits_8cbf {
    #[inline]
    pub unsafe fn max_size_57da(p1: allocator_a669) -> usize {
        usize::MAX / size_of::<unique_ptr_ConcurrentAllocationThread>()
    }
}

impl allocator_traits_66da {
    #[inline]
    pub unsafe fn max_size_d55d(p1: allocator_1dbf) -> usize {
        usize::MAX / size_of::<unique_ptr_IdentityMapOnClientThread>()
    }
}

impl allocator_traits_0af8 {
    #[inline]
    pub unsafe fn max_size_4426(p1: allocator_unique_ptr_InfiniteLooperThread) -> usize {
        usize::MAX / size_of::<unique_ptr_InfiniteLooperThread>()
    }
}

impl allocator_traits_1331 {
    #[inline]
    pub unsafe fn max_size_c5e8(p1: allocator_1c93) -> usize { usize::MAX / size_of::<unique_ptr_9903>() }
}

impl allocator_traits_44d4 {
    #[inline]
    pub unsafe fn max_size_b5c7(p1: allocator_bedc) -> usize {
        usize::MAX / size_of::<unique_ptr_SharedFixedArrayAllocationThread>()
    }
}

impl allocator_traits_610d {
    #[inline]
    pub unsafe fn max_size_27bc(p1: allocator_2981) -> usize { usize::MAX / size_of::<unique_ptr_c5fa>() }
}

impl allocator_traits_9488 {
    #[inline]
    pub unsafe fn max_size_5a3a(p1: allocator_329d) -> usize {
        usize::MAX / size_of::<unique_ptr_SharedMapSpaceAllocationThread>()
    }
}

impl allocator_traits_ca40 {
    #[inline]
    pub unsafe fn max_size_9e58(p1: allocator_589b) -> usize {
        usize::MAX / size_of::<unique_ptr_SharedOldSpaceAllocationThread>()
    }
}

impl allocator_traits_e258 {
    #[inline]
    pub unsafe fn max_size_de8a(p1: allocator_d9a9) -> usize { usize::MAX / size_of::<unique_ptr_6b6d>() }
}

impl allocator_traits_4ba0 {
    #[inline]
    pub unsafe fn max_size_d898(p1: allocator_e56d) -> usize { usize::MAX / size_of::<unique_ptr_c1d7>() }
}

impl allocator_traits_a5fb {
    #[inline]
    pub unsafe fn max_size_8cb8(p1: allocator_ed8e) -> usize { usize::MAX / size_of::<unique_ptr_b3bc>() }
}

impl allocator_traits_7982 {
    #[inline]
    pub unsafe fn max_size_fae5(p1: allocator_c7f2) -> usize {
        usize::MAX / size_of::<unique_ptr_IsolateAllocatingThread>()
    }
}

impl allocator_traits_a75e {
    #[inline]
    pub unsafe fn max_size_cc75(p1: allocator_8ccc) -> usize {
        usize::MAX / size_of::<variant_i8_ElementOfImplCorpusType>()
    }
}

impl allocator_traits_fc9a {
    #[inline]
    pub unsafe fn max_size_5b37(p1: allocator_32cd) -> usize { usize::MAX / size_of::<variant_CopyableAny_dc04>() }
}

impl allocator_traits_b355 {
    #[inline]
    pub unsafe fn max_size_1d2f(p1: allocator_a290) -> usize { usize::MAX / size_of::<variant_CopyableAny_f486>() }
}

impl allocator_traits_871c {
    #[inline]
    pub unsafe fn max_size_44ba(p1: allocator_6ab5) -> usize { usize::MAX / size_of::<variant_ede0>() }
}

impl allocator_traits_ff94 {
    #[inline]
    pub unsafe fn max_size_0ced(p1: allocator_39d9) -> usize {
        usize::MAX / size_of::<variant_ElementOfImplCorpusType_i32>()
    }
}

impl allocator_traits_7d3b {
    #[inline]
    pub unsafe fn max_size_7d68(p1: allocator_aca7) -> usize { usize::MAX / size_of::<variant_d3fa>() }
}

impl allocator_traits_ce48 {
    #[inline]
    pub unsafe fn max_size_3323(p1: allocator_c0b9) -> usize { usize::MAX / size_of::<variant_e1d0>() }
}

impl allocator_traits_732b {
    #[inline]
    pub unsafe fn max_size_745b(p1: allocator_e7a9) -> usize {
        usize::MAX / size_of::<variant_ElementOfImplCorpusType_u32>()
    }
}

impl allocator_traits_9370 {
    #[inline]
    pub unsafe fn max_size_ef1d(p1: allocator_d56d) -> usize { usize::MAX / size_of::<variant_09ab>() }
}

impl allocator_traits_6ccf {
    #[inline]
    pub unsafe fn max_size_8806(p1: allocator_856f) -> usize { usize::MAX / size_of::<variant_00fe>() }
}

impl allocator_traits_4df1 {
    #[inline]
    pub unsafe fn max_size_221e(p1: allocator_1975) -> usize { usize::MAX / size_of::<variant_37e9>() }
}

impl allocator_traits_a7eb {
    #[inline]
    pub unsafe fn max_size_f19f(p1: allocator_f876) -> usize { usize::MAX / size_of::<variant_1f78>() }
}

impl allocator_traits_allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn max_size_allocator_variant_Flag_Flag_0(p1: allocator_variant_Flag_Flag) -> usize {
        usize::MAX / size_of::<variant_Flag_Flag>()
    }
}

impl allocator_traits_7df7 {
    #[inline]
    pub unsafe fn max_size_866b(p1: allocator_vector_LastEdgeAndCounter) -> usize {
        usize::MAX / size_of::<vector_LastEdgeAndCounter>()
    }
}

impl allocator_traits_allocator_vector_bool {
    #[inline]
    pub unsafe fn max_size_allocator_vector_bool_0(p1: allocator_vector_bool) -> usize {
        usize::MAX / size_of::<vector_bool>()
    }
}

impl allocator_traits_allocator_vector_Edge {
    #[inline]
    pub unsafe fn max_size_allocator_vector_Edge_0(p1: allocator_vector_Edge) -> usize {
        usize::MAX / size_of::<vector_Edge>()
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_vector_string_0_allocator_vector_string_ref_385_3fe9d(
        p1: allocator_vector_string,
    ) -> usize {
        usize::MAX / size_of::<vector_string>()
    }
}

impl allocator_traits_allocator_Matcher_i32_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_i32_ref_0(p1: allocator_Matcher_i32_ref) -> usize {
        usize::MAX / size_of::<Matcher_i32_ref>()
    }
}

impl allocator_traits_e9ea {
    #[inline]
    pub unsafe fn max_size_29c4(p1: allocator_6cb4) -> usize { usize::MAX / size_of::<Matcher_f37d>() }
}

impl allocator_traits_allocator_Matcher_string_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_string_ref_0(p1: allocator_Matcher_string_ref) -> usize {
        usize::MAX / size_of::<Matcher_string_ref>()
    }
}

impl allocator_traits_allocator_Matcher_u8_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_u8_ref_0(p1: allocator_Matcher_u8_ref) -> usize {
        usize::MAX / size_of::<Matcher_u8_ref>()
    }
}

impl allocator_traits_allocator_Matcher_u32_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_u32_ref_0(p1: allocator_Matcher_u32_ref) -> usize {
        usize::MAX / size_of::<Matcher_u32_ref>()
    }
}

impl allocator_traits_allocator_Matcher_u16_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_u16_ref_0(p1: allocator_Matcher_u16_ref) -> usize {
        usize::MAX / size_of::<Matcher_u16_ref>()
    }
}

impl allocator_traits_867a {
    #[inline]
    pub unsafe fn max_size_20fd(p1: allocator_Matcher_TryAbortResult_ref) -> usize {
        usize::MAX / size_of::<Matcher_TryAbortResult_ref>()
    }
}

impl allocator_traits_07c6 {
    #[inline]
    pub unsafe fn max_size_5586(p1: allocator_Matcher_BasicBlock_ptr_ref) -> usize {
        usize::MAX / size_of::<Matcher_BasicBlock_ptr_ref>()
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_Node_ptr_0(p1: allocator_Matcher_Node_ptr) -> usize {
        usize::MAX / size_of::<Matcher_Node_ptr>()
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr_ref {
    #[inline]
    pub unsafe fn max_size_allocator_Matcher_Node_ptr_ref_0(p1: allocator_Matcher_Node_ptr_ref) -> usize {
        usize::MAX / size_of::<Matcher_Node_ptr_ref>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_be760 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_1058b) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_RandomNumberGeneratorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_edb87 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_f7089) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_d072_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_0fb12 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_c6a93) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_ExperimentalFlagImplicationTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_8ed0e {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4c001) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_MicrotaskQueueTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_89f48 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_d342d) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_SlotConstraintTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_fdd5d {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_a0773) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_CommonSharedOperatorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_579d5 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4d724) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_JSSharedOperatorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_06398 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_77d43) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_MachineLoadOperatorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5eb46 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4a470) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_MachineStoreOperatorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_def7f {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_d04da) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_9591_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_5a05c {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4c1fc) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_SimplifiedPureOperatorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_90ced {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_c19dc) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_cc61_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_30dd2 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_c462e) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_1ec9_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_7491c {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_c37ff) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_f291_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cac51 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_b4e96) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_d5b8_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_040f5 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_1c79e) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_e542_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4a39 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_57bc6) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_6b70_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b4343 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_6feea) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_a031_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_51c2b {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_8782a) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_35d5_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_e14cb {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_e7b66) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_86e2_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_4dd1a {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_272bc) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_ab71_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_92613 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_c0681) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_6818_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_b2bbf {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_2ca35) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_ee71_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_cb277 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_b09ba) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_BytecodeGeneratorTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_26d92 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_2600a) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_SourcePositionTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f0682 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_ccda7) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_9090_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_ad493 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_9bea0) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_e22d_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_2b189 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4cebd) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_8d2e_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_1ee71 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_6e622) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_03b1_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_f333a {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_60d85) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_FunctionBodyDecoderTestTable64_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_62fdd {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_e6f6c) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_b4c7_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_3ec31 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_4e9d8) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_TrapHandlerTest_InstantiationInfo>()
    }
}

impl __Cr_allocator_traits_allocator_InstantiationInfo_a31a8 {
    #[inline]
    pub unsafe fn max_size_allocator_InstantiationInfo_0(p1: __Cr_allocator_InstantiationInfo_43040) -> usize {
        usize::MAX / size_of::<ParameterizedTestSuiteInfo_WasmUseCounterTest_InstantiationInfo>()
    }
}

impl allocator_traits_fe66 {
    #[inline]
    pub unsafe fn max_size_2e32(p1: allocator_eb02) -> usize {
        usize::MAX / size_of::<*mut ParameterizedTestSuiteInfoBase>()
    }
}

impl allocator_traits_allocator_DefaultExportKind {
    #[inline]
    pub unsafe fn max_size_allocator_DefaultExportKind_0(p1: allocator_DefaultExportKind) -> usize {
        usize::MAX / size_of::<DefaultExportKind>()
    }
}

impl allocator_traits_allocator_DriverActionKind {
    #[inline]
    pub unsafe fn max_size_allocator_DriverActionKind_0(p1: allocator_DriverActionKind) -> usize {
        usize::MAX / size_of::<DriverActionKind>()
    }
}

impl allocator_traits_allocator_DriverActionSpec {
    #[inline]
    pub unsafe fn max_size_allocator_DriverActionSpec_0(p1: allocator_DriverActionSpec) -> usize {
        usize::MAX / size_of::<DriverActionSpec>()
    }
}

impl allocator_traits_allocator_EdgeKind {
    #[inline]
    pub unsafe fn max_size_allocator_EdgeKind_0(p1: allocator_EdgeKind) -> usize { usize::MAX / size_of::<EdgeKind>() }
}

impl allocator_traits_allocator_EdgeSpec {
    #[inline]
    pub unsafe fn max_size_allocator_EdgeSpec_0(p1: allocator_EdgeSpec) -> usize { usize::MAX / size_of::<EdgeSpec>() }
}

impl allocator_traits_allocator_OpKind {
    #[inline]
    pub unsafe fn max_size_allocator_OpKind_0(p1: allocator_OpKind) -> usize { usize::MAX / size_of::<OpKind>() }
}

impl allocator_traits_allocator_SourceModuleSpec {
    #[inline]
    pub unsafe fn max_size_allocator_SourceModuleSpec_0(p1: allocator_SourceModuleSpec) -> usize {
        usize::MAX / size_of::<SourceModuleSpec>()
    }
}

impl allocator_traits_allocator_StmtSpec {
    #[inline]
    pub unsafe fn max_size_allocator_StmtSpec_0(p1: allocator_StmtSpec) -> usize { usize::MAX / size_of::<StmtSpec>() }
}

impl allocator_traits_allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn max_size_allocator_SyntheticModuleKind_0(p1: allocator_SyntheticModuleKind) -> usize {
        usize::MAX / size_of::<SyntheticModuleKind>()
    }
}

impl allocator_traits_allocator_ThenSettleKind {
    #[inline]
    pub unsafe fn max_size_allocator_ThenSettleKind_0(p1: allocator_ThenSettleKind) -> usize {
        usize::MAX / size_of::<ThenSettleKind>()
    }
}

impl allocator_traits_allocator_WrapperKind {
    #[inline]
    pub unsafe fn max_size_allocator_WrapperKind_0(p1: allocator_WrapperKind) -> usize {
        usize::MAX / size_of::<WrapperKind>()
    }
}

impl allocator_traits_allocator_Global_Function {
    #[inline]
    pub unsafe fn max_size_allocator_Global_Function_0(p1: allocator_Global_Function) -> usize {
        usize::MAX / size_of::<Global_Function>()
    }
}

impl allocator_traits_allocator_Global_Module {
    #[inline]
    pub unsafe fn max_size_allocator_Global_Module_0(p1: allocator_Global_Module) -> usize {
        usize::MAX / size_of::<Global_Module>()
    }
}

impl allocator_traits_allocator_Isolate_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Isolate_ptr_0(p1: allocator_Isolate_ptr) -> usize {
        usize::MAX / size_of::<*mut Isolate>()
    }
}

impl allocator_traits_allocator_Local_String_ {
    #[inline]
    pub unsafe fn max_size_allocator_Local_String__0(p1: allocator_Local_String_) -> usize {
        usize::MAX / size_of::<Local_String_>()
    }
}

impl allocator_traits_allocator_TracedReference_Object {
    #[inline]
    pub unsafe fn max_size_80ff(p1: allocator_TracedReference_Object) -> usize {
        usize::MAX / size_of::<TracedReference_Object>()
    }
}

impl allocator_traits_876c {
    #[inline]
    pub unsafe fn max_size_9272(p1: allocator_7622) -> usize {
        usize::MAX / size_of::<ImplicitLifetimeNonTrivialConstructor>()
    }
}

impl allocator_traits_allocator_NonTrivial_i32 {
    #[inline]
    pub unsafe fn max_size_allocator_NonTrivial_i32_0(p1: allocator_NonTrivial_i32) -> usize {
        usize::MAX / size_of::<NonTrivial_i32>()
    }
}

impl allocator_traits_allocator_SharedFlag {
    #[inline]
    pub unsafe fn max_size_allocator_SharedFlag_0(p1: allocator_SharedFlag) -> usize {
        usize::MAX / size_of::<SharedFlag>()
    }
}

impl allocator_traits_allocator_ThreadId {
    #[inline]
    pub unsafe fn max_size_allocator_ThreadId_0(p1: allocator_ThreadId) -> usize { usize::MAX / size_of::<ThreadId>() }
}

impl allocator_traits_allocator_TestClass1 {
    #[inline]
    pub unsafe fn max_size_allocator_TestClass1_0(p1: allocator_TestClass1) -> usize {
        usize::MAX / size_of::<TestClass1>()
    }
}

impl allocator_traits_allocator_Location {
    #[inline]
    pub unsafe fn max_size_allocator_Location_0(p1: allocator_Location) -> usize { usize::MAX / size_of::<Location>() }
}

impl allocator_traits_allocator_ScopeType {
    #[inline]
    pub unsafe fn max_size_allocator_ScopeType_0(p1: allocator_ScopeType) -> usize {
        usize::MAX / size_of::<ScopeIterator_ScopeType>()
    }
}

impl allocator_traits_allocator_ObjectRequest {
    #[inline]
    pub unsafe fn max_size_allocator_ObjectRequest_0(p1: allocator_ObjectRequest) -> usize {
        usize::MAX / size_of::<InnerPointerResolutionTest_ObjectRequest>()
    }
}

impl allocator_traits_allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn max_size_allocator_SnapshotScopeId_0(p1: allocator_SnapshotScopeId) -> usize {
        usize::MAX / size_of::<SnapshotScopeId>()
    }
}

impl allocator_traits_ee15 {
    #[inline]
    pub unsafe fn max_size_9be2(p1: allocator_SnapshotSourceScopeData_ptr) -> usize {
        usize::MAX / size_of::<*mut SnapshotSourceScopeData>()
    }
}

impl allocator_traits_d8ef {
    #[inline]
    pub unsafe fn max_size_67e7(p1: allocator_SnapshotSourceScopeData) -> usize {
        usize::MAX / size_of::<SnapshotSourceScopeData>()
    }
}

impl allocator_traits_59b6 {
    #[inline]
    pub unsafe fn max_size_c65b(p1: allocator_TracedReferenceWrapper_ptr) -> usize {
        usize::MAX / size_of::<*mut TracedReferenceWrapper>()
    }
}

impl allocator_traits_allocator_VariableDefinition {
    #[inline]
    pub unsafe fn max_size_allocator_VariableDefinition_0(p1: allocator_VariableDefinition) -> usize {
        usize::MAX / size_of::<VariableDefinition>()
    }
}

impl __Cr_allocator_traits_allocator_Chunk_c9432 {
    #[inline]
    pub unsafe fn max_size_allocator_Chunk_0(p1: __Cr_allocator_Chunk_ad100) -> usize {
        usize::MAX / size_of::<Collector_i32_Chunk>()
    }
}

impl allocator_traits_0b82 {
    #[inline]
    pub unsafe fn max_size_0c5d(p1: allocator_DirectHandleUnchecked_HeapNumber) -> usize {
        usize::MAX / size_of::<DirectHandleUnchecked_HeapNumber>()
    }
}

impl allocator_traits_c704 {
    #[inline]
    pub unsafe fn max_size_511a(p1: allocator_DirectHandleUnchecked_JSObject) -> usize {
        usize::MAX / size_of::<DirectHandleUnchecked_JSObject>()
    }
}

impl allocator_traits_allocator_FeedbackSlot {
    #[inline]
    pub unsafe fn max_size_allocator_FeedbackSlot_0(p1: allocator_FeedbackSlot) -> usize {
        usize::MAX / size_of::<FeedbackSlot>()
    }
}

impl allocator_traits_allocator_FlagAndName {
    #[inline]
    pub unsafe fn max_size_allocator_FlagAndName_0(p1: allocator_FlagAndName) -> usize {
        usize::MAX / size_of::<FlagAndName>()
    }
}

impl allocator_traits_allocator_Float32 {
    #[inline]
    pub unsafe fn max_size_allocator_Float32_0(p1: allocator_Float32) -> usize { usize::MAX / size_of::<Float32>() }
}

impl allocator_traits_allocator_Handle_FixedArray {
    #[inline]
    pub unsafe fn max_size_allocator_Handle_FixedArray_0(p1: allocator_Handle_FixedArray) -> usize {
        usize::MAX / size_of::<Handle_FixedArray>()
    }
}

impl allocator_traits_allocator_Handle_HeapNumber {
    #[inline]
    pub unsafe fn max_size_allocator_Handle_HeapNumber_0(p1: allocator_Handle_HeapNumber) -> usize {
        usize::MAX / size_of::<Handle_HeapNumber>()
    }
}

impl allocator_traits_allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn max_size_allocator_Handle_JSArray_0(p1: allocator_Handle_JSArray) -> usize {
        usize::MAX / size_of::<Handle_JSArray>()
    }
}

impl allocator_traits_allocator_Handle_String_ {
    #[inline]
    pub unsafe fn max_size_allocator_Handle_String__0(p1: allocator_Handle_String_) -> usize {
        usize::MAX / size_of::<Handle_String_>()
    }
}

impl allocator_traits_caf0 {
    #[inline]
    pub unsafe fn max_size_2c31(p1: allocator_Handle_WasmExportedFunction) -> usize {
        usize::MAX / size_of::<Handle_WasmExportedFunction>()
    }
}

impl allocator_traits_cbb7 {
    #[inline]
    pub unsafe fn max_size_b0f5(p1: allocator_LocalUnchecked_FixedArray) -> usize {
        usize::MAX / size_of::<LocalUnchecked_FixedArray>()
    }
}

impl allocator_traits_3717 {
    #[inline]
    pub unsafe fn max_size_6bc2(p1: allocator_MicrotaskQueueTestConfig) -> usize {
        usize::MAX / size_of::<MicrotaskQueueTestConfig>()
    }
}

impl allocator_traits_allocator_ParkedThread_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_ParkedThread_ptr_0(p1: allocator_ParkedThread_ptr) -> usize {
        usize::MAX / size_of::<*mut ParkedThread>()
    }
}

impl allocator_traits_allocator_PositionTableEntry {
    #[inline]
    pub unsafe fn max_size_allocator_PositionTableEntry_0(p1: allocator_PositionTableEntry) -> usize {
        usize::MAX / size_of::<PositionTableEntry>()
    }
}

impl allocator_traits_allocator_PropertyDetails {
    #[inline]
    pub unsafe fn max_size_allocator_PropertyDetails_0(p1: allocator_PropertyDetails) -> usize {
        usize::MAX / size_of::<PropertyDetails>()
    }
}

impl allocator_traits_allocator_Register {
    #[inline]
    pub unsafe fn max_size_allocator_Register_0(p1: allocator_Register) -> usize { usize::MAX / size_of::<Register>() }
}

impl allocator_traits_allocator_RunningThread_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_RunningThread_ptr_0(p1: allocator_RunningThread_ptr) -> usize {
        usize::MAX / size_of::<*mut RunningThread>()
    }
}

impl allocator_traits_allocator_FunctionId {
    #[inline]
    pub unsafe fn max_size_allocator_FunctionId_0(p1: allocator_FunctionId) -> usize {
        usize::MAX / size_of::<Runtime_FunctionId>()
    }
}

impl allocator_traits_allocator_Segment_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Segment_ptr_0(p1: allocator_Segment_ptr) -> usize {
        usize::MAX / size_of::<*mut Segment>()
    }
}

impl allocator_traits_allocator_SegmentBase {
    #[inline]
    pub unsafe fn max_size_allocator_SegmentBase_0(p1: allocator_SegmentBase) -> usize {
        usize::MAX / size_of::<SegmentedTableBase_SegmentBase>()
    }
}

impl allocator_traits_allocator_Tagged_FixedArray {
    #[inline]
    pub unsafe fn max_size_allocator_Tagged_FixedArray_0(p1: allocator_Tagged_FixedArray) -> usize {
        usize::MAX / size_of::<Tagged_FixedArray>()
    }
}

impl __Cr_allocator_traits_allocator_Value_c15c0 {
    #[inline]
    pub unsafe fn max_size_allocator_Value_0(p1: __Cr_allocator_Value_e93dc) -> usize {
        usize::MAX / size_of::<Token_Value>()
    }
}

impl allocator_traits_allocator_WasmCodePointer {
    #[inline]
    pub unsafe fn max_size_allocator_WasmCodePointer_0(p1: allocator_WasmCodePointer) -> usize {
        usize::MAX / size_of::<WasmCodePointer>()
    }
}

impl allocator_traits_allocator_XMMRegister {
    #[inline]
    pub unsafe fn max_size_allocator_XMMRegister_0(p1: allocator_XMMRegister) -> usize {
        usize::MAX / size_of::<XMMRegister>()
    }
}

impl allocator_traits_allocator_ParameterType {
    #[inline]
    pub unsafe fn max_size_allocator_ParameterType_0(p1: allocator_ParameterType) -> usize {
        usize::MAX / size_of::<ParameterType>()
    }
}

impl allocator_traits_allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn max_size_allocator_AllocatedOperand_0(p1: allocator_AllocatedOperand) -> usize {
        usize::MAX / size_of::<AllocatedOperand>()
    }
}

impl allocator_traits_allocator_ConstantOperand {
    #[inline]
    pub unsafe fn max_size_allocator_ConstantOperand_0(p1: allocator_ConstantOperand) -> usize {
        usize::MAX / size_of::<ConstantOperand>()
    }
}

impl allocator_traits_allocator_ElementAccess {
    #[inline]
    pub unsafe fn max_size_allocator_ElementAccess_0(p1: allocator_ElementAccess) -> usize {
        usize::MAX / size_of::<ElementAccess>()
    }
}

impl allocator_traits_allocator_FeedbackSource {
    #[inline]
    pub unsafe fn max_size_allocator_FeedbackSource_0(p1: allocator_FeedbackSource) -> usize {
        usize::MAX / size_of::<FeedbackSource>()
    }
}

impl allocator_traits_0e09 {
    #[inline]
    pub unsafe fn max_size_50ec(p1: allocator_FrameStateDescriptor_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut *mut FrameStateDescriptor>()
    }
}

impl allocator_traits_aade {
    #[inline]
    pub unsafe fn max_size_2e55(p1: allocator_FrameStateDescriptor_ptr) -> usize {
        usize::MAX / size_of::<*mut FrameStateDescriptor>()
    }
}

impl allocator_traits_allocator_Instruction_ptr_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Instruction_ptr_ptr_0(p1: allocator_Instruction_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut *mut Instruction>()
    }
}

impl allocator_traits_allocator_Instruction_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Instruction_ptr_0(p1: allocator_Instruction_ptr) -> usize {
        usize::MAX / size_of::<*mut Instruction>()
    }
}

impl allocator_traits_allocator_BlockCompletion {
    #[inline]
    pub unsafe fn max_size_allocator_BlockCompletion_0(p1: allocator_BlockCompletion) -> usize {
        usize::MAX / size_of::<InstructionSequenceTest_BlockCompletion>()
    }
}

impl allocator_traits_allocator_LoopData {
    #[inline]
    pub unsafe fn max_size_allocator_LoopData_0(p1: allocator_LoopData) -> usize {
        usize::MAX / size_of::<InstructionSequenceTest_LoopData>()
    }
}

impl allocator_traits_allocator_PersistentMap_i32_i32 {
    #[inline]
    pub unsafe fn max_size_0ba9(p1: allocator_PersistentMap_i32_i32) -> usize {
        usize::MAX / size_of::<PersistentMap_i32_i32>()
    }
}

impl allocator_traits_allocator_WriteBarrierKind {
    #[inline]
    pub unsafe fn max_size_allocator_WriteBarrierKind_0(p1: allocator_WriteBarrierKind) -> usize {
        usize::MAX / size_of::<WriteBarrierKind>()
    }
}

impl __Cr_allocator_traits_allocator_SharedOperator_196dc {
    #[inline]
    pub unsafe fn max_size_allocator_SharedOperator_0(p1: __Cr_allocator_SharedOperator_e1a16) -> usize {
        usize::MAX / size_of::<SharedOperator>()
    }
}

impl __Cr_allocator_traits_allocator_SharedOperator_c2041 {
    #[inline]
    pub unsafe fn max_size_allocator_SharedOperator_0(p1: __Cr_allocator_SharedOperator_da978) -> usize {
        usize::MAX / size_of::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>()
    }
}

impl allocator_traits_allocator_PureOperator {
    #[inline]
    pub unsafe fn max_size_allocator_PureOperator_0(p1: allocator_PureOperator) -> usize {
        usize::MAX / size_of::<PureOperator>()
    }
}

impl allocator_traits_allocator_BinaryOperation {
    #[inline]
    pub unsafe fn max_size_allocator_BinaryOperation_0(p1: allocator_BinaryOperation) -> usize {
        usize::MAX / size_of::<BinaryOperation>()
    }
}

impl allocator_traits_3d68 {
    #[inline]
    pub unsafe fn max_size_14c3(p1: allocator_LoadWithToInt64Extension) -> usize {
        usize::MAX / size_of::<LoadWithToInt64Extension>()
    }
}

impl allocator_traits_allocator_MachInst2 {
    #[inline]
    pub unsafe fn max_size_allocator_MachInst2_0(p1: allocator_MachInst2) -> usize {
        usize::MAX / size_of::<MachInst2>()
    }
}

impl allocator_traits_allocator_MemoryAccess {
    #[inline]
    pub unsafe fn max_size_allocator_MemoryAccess_0(p1: allocator_MemoryAccess) -> usize {
        usize::MAX / size_of::<MemoryAccess>()
    }
}

impl allocator_traits_allocator_AddOrSub128 {
    #[inline]
    pub unsafe fn max_size_allocator_AddOrSub128_0(p1: allocator_AddOrSub128) -> usize {
        usize::MAX / size_of::<AddOrSub128>()
    }
}

impl allocator_traits_allocator_ArchShuffle {
    #[inline]
    pub unsafe fn max_size_allocator_ArchShuffle_0(p1: allocator_ArchShuffle) -> usize {
        usize::MAX / size_of::<ArchShuffle>()
    }
}

impl allocator_traits_allocator_BoundedLoop {
    #[inline]
    pub unsafe fn max_size_allocator_BoundedLoop_0(p1: allocator_BoundedLoop) -> usize {
        usize::MAX / size_of::<BoundedLoop>()
    }
}

impl allocator_traits_allocator_BoundedPartialLoop {
    #[inline]
    pub unsafe fn max_size_allocator_BoundedPartialLoop_0(p1: allocator_BoundedPartialLoop) -> usize {
        usize::MAX / size_of::<BoundedPartialLoop>()
    }
}

impl allocator_traits_allocator_Float32Type {
    #[inline]
    pub unsafe fn max_size_allocator_Float32Type_0(p1: allocator_Float32Type) -> usize {
        usize::MAX / size_of::<Float32Type>()
    }
}

impl allocator_traits_allocator_Float64Type {
    #[inline]
    pub unsafe fn max_size_allocator_Float64Type_0(p1: allocator_Float64Type) -> usize {
        usize::MAX / size_of::<Float64Type>()
    }
}

impl allocator_traits_allocator_OverflowBinopOp {
    #[inline]
    pub unsafe fn max_size_allocator_OverflowBinopOp_0(p1: allocator_OverflowBinopOp) -> usize {
        usize::MAX / size_of::<OverflowBinopOp>()
    }
}

impl allocator_traits_allocator_ShuffleWithZeroInput {
    #[inline]
    pub unsafe fn max_size_allocator_ShuffleWithZeroInput_0(p1: allocator_ShuffleWithZeroInput) -> usize {
        usize::MAX / size_of::<ShuffleWithZeroInput>()
    }
}

impl allocator_traits_allocator_SwizzleConstants {
    #[inline]
    pub unsafe fn max_size_allocator_SwizzleConstants_0(p1: allocator_SwizzleConstants) -> usize {
        usize::MAX / size_of::<SwizzleConstants>()
    }
}

impl allocator_traits_allocator_Word32Type {
    #[inline]
    pub unsafe fn max_size_allocator_Word32Type_0(p1: allocator_Word32Type) -> usize {
        usize::MAX / size_of::<Word32Type>()
    }
}

impl allocator_traits_allocator_Word64Type {
    #[inline]
    pub unsafe fn max_size_allocator_Word64Type_0(p1: allocator_Word64Type) -> usize {
        usize::MAX / size_of::<Word64Type>()
    }
}

impl allocator_traits_allocator_RegisterTransfer {
    #[inline]
    pub unsafe fn max_size_allocator_RegisterTransfer_0(p1: allocator_RegisterTransfer) -> usize {
        usize::MAX / size_of::<BytecodeRegisterOptimizerTest_RegisterTransfer>()
    }
}

impl allocator_traits_allocator_GoldenCase {
    #[inline]
    pub unsafe fn max_size_allocator_GoldenCase_0(p1: allocator_GoldenCase) -> usize {
        usize::MAX / size_of::<GoldenCase>()
    }
}

impl allocator_traits_allocator_TestCaseData {
    #[inline]
    pub unsafe fn max_size_allocator_TestCaseData_0(p1: allocator_TestCaseData) -> usize {
        usize::MAX / size_of::<TestCaseData>()
    }
}

impl allocator_traits_allocator_StackEntry {
    #[inline]
    pub unsafe fn max_size_allocator_StackEntry_0(p1: allocator_StackEntry) -> usize {
        usize::MAX / size_of::<HAMT_i32_i32_Iterator__StackEntry>()
    }
}

impl __Cr_allocator_traits_allocator_LeafNode_ptr_9237b {
    #[inline]
    pub unsafe fn max_size_allocator_LeafNode_ptr_0(p1: __Cr_allocator_LeafNode_ptr_e0ec2) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_i32_4_LeafNode>()
    }
}

impl __Cr_allocator_traits_allocator_TreeNodeBase_ptr_76a17 {
    #[inline]
    pub unsafe fn max_size_allocator_TreeNodeBase_ptr_0(p1: __Cr_allocator_TreeNodeBase_ptr_84652) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>()
    }
}

impl __Cr_allocator_traits_allocator_LeafNode_ptr_82762 {
    #[inline]
    pub unsafe fn max_size_allocator_LeafNode_ptr_0(p1: __Cr_allocator_LeafNode_ptr_d6e66) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_i32_LeafNode>()
    }
}

impl __Cr_allocator_traits_allocator_TreeNodeBase_ptr_84839 {
    #[inline]
    pub unsafe fn max_size_allocator_TreeNodeBase_ptr_0(p1: __Cr_allocator_TreeNodeBase_ptr_220a8) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_i32_TreeNodeBase>()
    }
}

impl __Cr_allocator_traits_allocator_LeafNode_ptr_80c5c {
    #[inline]
    pub unsafe fn max_size_allocator_LeafNode_ptr_0(p1: __Cr_allocator_LeafNode_ptr_24e06) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_MockNodeInfo_4_LeafNode>()
    }
}

impl __Cr_allocator_traits_allocator_TreeNodeBase_ptr_7bf7d {
    #[inline]
    pub unsafe fn max_size_allocator_TreeNodeBase_ptr_0(p1: __Cr_allocator_TreeNodeBase_ptr_832df) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>()
    }
}

impl __Cr_allocator_traits_allocator_LeafNode_ptr_576b8 {
    #[inline]
    pub unsafe fn max_size_allocator_LeafNode_ptr_0(p1: __Cr_allocator_LeafNode_ptr_44096) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode>()
    }
}

impl __Cr_allocator_traits_allocator_TreeNodeBase_ptr_bae00 {
    #[inline]
    pub unsafe fn max_size_allocator_TreeNodeBase_ptr_0(p1: __Cr_allocator_TreeNodeBase_ptr_7697b) -> usize {
        usize::MAX / size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>()
    }
}

impl __Cr_allocator_traits_allocator_LeafNode_ptr_c3bb9 {
    #[inline]
    pub unsafe fn max_size_allocator_LeafNode_ptr_0(p1: __Cr_allocator_LeafNode_ptr_30386) -> usize {
        usize::MAX / size_of::<*mut KnaMap_u32_MockAvailableExpression_4_LeafNode>()
    }
}

impl __Cr_allocator_traits_allocator_TreeNodeBase_ptr_6f37e {
    #[inline]
    pub unsafe fn max_size_allocator_TreeNodeBase_ptr_0(p1: __Cr_allocator_TreeNodeBase_ptr_0f807) -> usize {
        usize::MAX / size_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>()
    }
}

impl allocator_traits_allocator_Flag {
    #[inline]
    pub unsafe fn max_size_allocator_Flag_0(p1: allocator_Flag) -> usize { usize::MAX / size_of::<Flag>() }
}

impl allocator_traits_allocator_Node_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Node_ptr_0(p1: allocator_Node_ptr) -> usize { usize::MAX / size_of::<*mut Node>() }
}

impl allocator_traits_allocator_InternalFieldData_ptr {
    #[inline]
    pub unsafe fn max_size_e1ad(p1: allocator_InternalFieldData_ptr) -> usize {
        usize::MAX / size_of::<*mut InternalFieldData>()
    }
}

impl allocator_traits_allocator_OneByteResource_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_OneByteResource_ptr_0(p1: allocator_OneByteResource_ptr) -> usize {
        usize::MAX / size_of::<*mut OneByteResource>()
    }
}

impl allocator_traits_allocator_TwoByteResource_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TwoByteResource_ptr_0(p1: allocator_TwoByteResource_ptr) -> usize {
        usize::MAX / size_of::<*mut TwoByteResource>()
    }
}

impl allocator_traits_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_Symbol_ptr_0_allocator_Symbol_ptr_ref_385_18f0b(
        p1: allocator_Symbol_ptr,
    ) -> usize {
        usize::MAX / size_of::<*mut Symbol>()
    }
}

impl allocator_traits_allocator_BreakPoint {
    #[inline]
    pub unsafe fn max_size_allocator_BreakPoint_0(p1: allocator_BreakPoint) -> usize {
        usize::MAX / size_of::<BreakHandler_BreakPoint>()
    }
}

impl allocator_traits_allocator_BreakpointValues {
    #[inline]
    pub unsafe fn max_size_allocator_BreakpointValues_0(p1: allocator_BreakpointValues) -> usize {
        usize::MAX / size_of::<CollectValuesBreakHandler_BreakpointValues>()
    }
}

impl allocator_traits_allocator_DebugSideTableEntry {
    #[inline]
    pub unsafe fn max_size_allocator_DebugSideTableEntry_0(p1: allocator_DebugSideTableEntry) -> usize {
        usize::MAX / size_of::<DebugSideTableEntry>()
    }
}

impl allocator_traits_allocator_AddressType {
    #[inline]
    pub unsafe fn max_size_allocator_AddressType_0(p1: allocator_AddressType) -> usize {
        usize::MAX / size_of::<AddressType>()
    }
}

impl allocator_traits_allocator_CompileType {
    #[inline]
    pub unsafe fn max_size_allocator_CompileType_0(p1: allocator_CompileType) -> usize {
        usize::MAX / size_of::<CompileType>()
    }
}

impl allocator_traits_allocator_FuzzBinopOp {
    #[inline]
    pub unsafe fn max_size_allocator_FuzzBinopOp_0(p1: allocator_FuzzBinopOp) -> usize {
        usize::MAX / size_of::<FuzzBinopOp>()
    }
}

impl allocator_traits_allocator_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn max_size_918d(p1: allocator_FuzzExtMulPairwiseTree) -> usize {
        usize::MAX / size_of::<FuzzExtMulPairwiseTree>()
    }
}

impl allocator_traits_allocator_GenericKind {
    #[inline]
    pub unsafe fn max_size_allocator_GenericKind_0(p1: allocator_GenericKind) -> usize {
        usize::MAX / size_of::<GenericKind>()
    }
}

impl allocator_traits_allocator_Nullability {
    #[inline]
    pub unsafe fn max_size_allocator_Nullability_0(p1: allocator_Nullability) -> usize {
        usize::MAX / size_of::<Nullability>()
    }
}

impl allocator_traits_allocator_TrapHandlerStyle {
    #[inline]
    pub unsafe fn max_size_allocator_TrapHandlerStyle_0(p1: allocator_TrapHandlerStyle) -> usize {
        usize::MAX / size_of::<TrapHandlerStyle>()
    }
}

impl allocator_traits_allocator_WasmCodeRange {
    #[inline]
    pub unsafe fn max_size_allocator_WasmCodeRange_0(p1: allocator_WasmCodeRange) -> usize {
        usize::MAX / size_of::<WasmCodeRange>()
    }
}

impl allocator_traits_allocator_WasmOpcode {
    #[inline]
    pub unsafe fn max_size_allocator_WasmOpcode_0(p1: allocator_WasmOpcode) -> usize {
        usize::MAX / size_of::<WasmOpcode>()
    }
}

impl allocator_traits_allocator_WasmValue {
    #[inline]
    pub unsafe fn max_size_allocator_WasmValue_0(p1: allocator_WasmValue) -> usize {
        usize::MAX / size_of::<WasmValue>()
    }
}

impl allocator_traits_allocator_FieldType {
    #[inline]
    pub unsafe fn max_size_allocator_FieldType_0(p1: allocator_FieldType) -> usize {
        usize::MAX / size_of::<FieldType>()
    }
}

impl allocator_traits_allocator_Module {
    #[inline]
    pub unsafe fn max_size_allocator_Module_0(p1: allocator_Module) -> usize { usize::MAX / size_of::<Module>() }
}

impl allocator_traits_allocator_RecursionGroup {
    #[inline]
    pub unsafe fn max_size_allocator_RecursionGroup_0(p1: allocator_RecursionGroup) -> usize {
        usize::MAX / size_of::<RecursionGroup>()
    }
}

impl allocator_traits_allocator_SubType {
    #[inline]
    pub unsafe fn max_size_allocator_SubType_0(p1: allocator_SubType) -> usize { usize::MAX / size_of::<SubType>() }
}

impl allocator_traits_allocator_ValType {
    #[inline]
    pub unsafe fn max_size_allocator_ValType_0(p1: allocator_ValType) -> usize { usize::MAX / size_of::<ValType>() }
}

impl allocator_traits_allocator_WasmModuleCompiled {
    #[inline]
    pub unsafe fn max_size_allocator_WasmModuleCompiled_0(p1: allocator_WasmModuleCompiled) -> usize {
        usize::MAX / size_of::<WasmModuleCompiled>()
    }
}

impl allocator_traits_allocator_WasmModuleDecoded {
    #[inline]
    pub unsafe fn max_size_allocator_WasmModuleDecoded_0(p1: allocator_WasmModuleDecoded) -> usize {
        usize::MAX / size_of::<WasmModuleDecoded>()
    }
}

impl allocator_traits_allocator_WasmModuleInstantiated {
    #[inline]
    pub unsafe fn max_size_6be5(p1: allocator_WasmModuleInstantiated) -> usize {
        usize::MAX / size_of::<WasmModuleInstantiated>()
    }
}

impl allocator_traits_RecyclingZoneAllocator_i32 {
    #[inline]
    pub unsafe fn max_size_RecyclingZoneAllocator_i32_0(p1: *const RecyclingZoneAllocator_i32) -> usize {
        usize::MAX / size_of::<i32>()
    }
}

impl allocator_traits_StrongRootAllocator_Wrapped {
    #[inline]
    pub unsafe fn max_size_StrongRootAllocator_Wrapped_0(p1: internal_StrongRootAllocator_Wrapped_5e260) -> usize {
        usize::MAX / size_of::<StrongRootAllocatorTest_VectorOfStructNotRetained_Test_TestBody_Wrapped>()
    }
}

impl allocator_traits_ZoneIntAllocator {
    #[inline]
    pub unsafe fn max_size_ZoneIntAllocator_0(p1: *const ZoneIntAllocator) -> usize { usize::MAX / size_of::<i32>() }
}

impl __Cr_allocator_traits_allocator_Value_3ba48 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Value_0(
        __a: __Cr_allocator_Value_56af6,
    ) -> __Cr_allocator_Value_56af6 {
        __a
    }
}

impl allocator_traits_allocator_LastEdgeAndCounter {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_LastEdgeAndCounter_0(
        __a: allocator_LastEdgeAndCounter,
    ) -> allocator_LastEdgeAndCounter {
        __a
    }
}

impl crate::lib::__memory::allocator_traits::allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn __Cr_select_on_container_copy_construction_allocator_i8_0_allocator_i8_ref_396_af299(
        __a: crate::lib::__memory::allocator::allocator_i8,
    ) -> crate::lib::__memory::allocator::allocator_i8 {
        __a
    }
}

impl allocator_traits_allocator_f32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_f32_0(__a: allocator_f32) -> allocator_f32 { __a }
}

impl allocator_traits_allocator_CopyableAny {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_CopyableAny_0(
        __a: allocator_CopyableAny,
    ) -> allocator_CopyableAny {
        __a
    }
}

impl allocator_traits_allocator_DictionaryEntry_string {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_6d4f(
        __a: allocator_DictionaryEntry_string,
    ) -> allocator_DictionaryEntry_string {
        __a
    }
}

impl allocator_traits_08d8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_1b31(
        __a: allocator_DictionaryEntry_vector_i32,
    ) -> allocator_DictionaryEntry_vector_i32 {
        __a
    }
}

impl allocator_traits_a3f5 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7faa(
        __a: allocator_DictionaryEntry_vector_u8,
    ) -> allocator_DictionaryEntry_vector_u8 {
        __a
    }
}

impl allocator_traits_f0ef {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_d9bd(
        __a: allocator_DictionaryEntry_vector_u16,
    ) -> allocator_DictionaryEntry_vector_u16 {
        __a
    }
}

impl allocator_traits_d9bd {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_2918(
        __a: allocator_ElementOfImplCorpusType,
    ) -> allocator_ElementOfImplCorpusType {
        __a
    }
}

impl allocator_traits_allocator_Edge {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Edge_0(__a: allocator_Edge) -> allocator_Edge { __a }
}

impl allocator_traits_allocator_StateTransition {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_StateTransition_0(
        __a: allocator_StateTransition,
    ) -> allocator_StateTransition {
        __a
    }
}

impl allocator_traits_allocator_State {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_State_0(
        __a: __Cr_allocator_State_8f3d0,
    ) -> __Cr_allocator_State_8f3d0 {
        __a
    }
}

impl allocator_traits_allocator_ASTNode {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_ASTNode_0(
        __a: allocator_ASTNode,
    ) -> allocator_ASTNode {
        __a
    }
}

impl allocator_traits_allocator_IRObject {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_IRObject_0(
        __a: allocator_IRObject,
    ) -> allocator_IRObject {
        __a
    }
}

impl allocator_traits_allocator_i16 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_i16_0(__a: allocator_i16) -> allocator_i16 { __a }
}

impl allocator_traits_allocator_i8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_i8_0(__a: allocator_i8) -> allocator_i8 { __a }
}

impl allocator_traits_f7d1 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_98d0(
        __a: allocator___list_node_CopyableAny_void_ptr,
    ) -> allocator___list_node_CopyableAny_void_ptr {
        __a
    }
}

impl allocator_traits_5ed0 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b79b(__a: allocator_dd0b) -> allocator_dd0b { __a }
}

impl allocator_traits_02c3 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_61df(
        __a: allocator___list_node_i32_void_ptr,
    ) -> allocator___list_node_i32_void_ptr {
        __a
    }
}

impl allocator_traits_39c4 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5089(
        __a: allocator___list_node_tuple_i8_void_ptr,
    ) -> allocator___list_node_tuple_i8_void_ptr {
        __a
    }
}

impl allocator_traits_b894 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_1ed9(__a: allocator_2903) -> allocator_2903 { __a }
}

impl allocator_traits_819a {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_a360(__a: allocator_6b8a) -> allocator_6b8a { __a }
}

impl allocator_traits_ddd8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_301a(__a: allocator_92fa) -> allocator_92fa { __a }
}

impl allocator_traits_edd2 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5018(__a: allocator_bf8c) -> allocator_bf8c { __a }
}

impl allocator_traits_a8cc {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_e3e4(__a: allocator_822b) -> allocator_822b { __a }
}

impl allocator_traits_ed03 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_80b4(__a: allocator_0b87) -> allocator_0b87 { __a }
}

impl __Cr_allocator_traits_f1b3_cf1b3 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b7bf(__a: allocator_5221) -> allocator_5221 { __a }
}

impl allocator_traits_8600 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_fa56(__a: allocator_6304) -> allocator_6304 { __a }
}

impl allocator_traits_e009 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_798d(__a: allocator_2d38) -> allocator_2d38 { __a }
}

impl allocator_traits_8403 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_de52(__a: allocator_514c) -> allocator_514c { __a }
}

impl allocator_traits_0544 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5a13(
        __a: allocator___tree_node_i32_void_ptr,
    ) -> allocator___tree_node_i32_void_ptr {
        __a
    }
}

impl allocator_traits_4776 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8422(__a: allocator_0e19) -> allocator_0e19 { __a }
}

impl allocator_traits_allocator_array_i32_4 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_array_i32_4_0(
        __a: allocator_array_i32_4,
    ) -> allocator_array_i32_4 {
        __a
    }
}

impl allocator_traits_allocator_array_u8_16 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_array_u8_16_0(
        __a: allocator_array_u8_16,
    ) -> allocator_array_u8_16 {
        __a
    }
}

impl allocator_traits_allocator_list_CopyableAny {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_list_CopyableAny_0(
        __a: allocator_list_CopyableAny,
    ) -> allocator_list_CopyableAny {
        __a
    }
}

impl allocator_traits_ae3e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_6185(
        __a: allocator_list_ElementOfImplCorpusType,
    ) -> allocator_list_ElementOfImplCorpusType {
        __a
    }
}

impl allocator_traits_allocator_list_i32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_list_i32_0(
        __a: allocator_list_i32,
    ) -> allocator_list_i32 {
        __a
    }
}

impl allocator_traits_allocator_list_tuple_i8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_list_tuple_i8_0(
        __a: allocator_list_tuple_i8,
    ) -> allocator_list_tuple_i8 {
        __a
    }
}

impl allocator_traits_03e2 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_9572(__a: allocator_5308) -> allocator_5308 { __a }
}

impl allocator_traits_8be0 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b98b(__a: allocator_8761) -> allocator_8761 { __a }
}

impl allocator_traits_f6d8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_398a(__a: allocator_1143) -> allocator_1143 { __a }
}

impl allocator_traits_f3f2 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_2d05(
        __a: allocator_list_tuple_string_CopyableAny,
    ) -> allocator_list_tuple_string_CopyableAny {
        __a
    }
}

impl allocator_traits_6c13 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7f04(__a: allocator_a590) -> allocator_a590 { __a }
}

impl allocator_traits_6738 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5b5e(__a: allocator_cf61) -> allocator_cf61 { __a }
}

impl allocator_traits_d844 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_437e(__a: allocator_8216) -> allocator_8216 { __a }
}

impl allocator_traits_010a {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_d3dd(__a: allocator_eac5) -> allocator_eac5 { __a }
}

impl allocator_traits_093e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_e104(__a: allocator_b34d) -> allocator_b34d { __a }
}

impl allocator_traits_7a50 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_f00e(__a: allocator_d288) -> allocator_d288 { __a }
}

impl allocator_traits_allocator_pair_f64_usize {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_pair_f64_usize_0(
        __a: allocator_pair_f64_usize,
    ) -> allocator_pair_f64_usize {
        __a
    }
}

impl allocator_traits_allocator_tuple_bool {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_bool_0(
        __a: allocator_tuple_bool,
    ) -> allocator_tuple_bool {
        __a
    }
}

impl allocator_traits_allocator_tuple_i8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_i8_0(
        __a: allocator_tuple_i8,
    ) -> allocator_tuple_i8 {
        __a
    }
}

impl allocator_traits_allocator_tuple_f64 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_f64_0(
        __a: allocator_tuple_f64,
    ) -> allocator_tuple_f64 {
        __a
    }
}

impl allocator_traits_f9ec {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_0fad(__a: allocator_df65) -> allocator_df65 { __a }
}

impl allocator_traits_c6ee {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5502(__a: allocator_0c54) -> allocator_0c54 { __a }
}

impl allocator_traits_c2ef {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_2f7c(
        __a: allocator_tuple_CopyableAny_CopyableAny,
    ) -> allocator_tuple_CopyableAny_CopyableAny {
        __a
    }
}

impl allocator_traits_allocator_tuple_CopyableAny {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_CopyableAny_0(
        __a: allocator_tuple_CopyableAny,
    ) -> allocator_tuple_CopyableAny {
        __a
    }
}

impl allocator_traits_7765 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_6690(__a: allocator_a6e7) -> allocator_a6e7 { __a }
}

impl allocator_traits_a6b7 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_4fca(__a: allocator_cd9a) -> allocator_cd9a { __a }
}

impl allocator_traits_802f {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_4d48(__a: allocator_d5ef) -> allocator_d5ef { __a }
}

impl allocator_traits_4b9e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_97af(__a: allocator_b739) -> allocator_b739 { __a }
}

impl allocator_traits_c2b1 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_0d61(__a: allocator_7c77) -> allocator_7c77 { __a }
}

impl allocator_traits_9f84 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b922(__a: allocator_2225) -> allocator_2225 { __a }
}

impl allocator_traits_ecd2 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_93b9(__a: allocator_2503) -> allocator_2503 { __a }
}

impl allocator_traits_f7e8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_a30f(__a: allocator_36b4) -> allocator_36b4 { __a }
}

impl allocator_traits_356e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8997(__a: allocator_7137) -> allocator_7137 { __a }
}

impl allocator_traits_24e9 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_c773(
        __a: allocator_tuple_ElementOfImplCorpusType_u8,
    ) -> allocator_tuple_ElementOfImplCorpusType_u8 {
        __a
    }
}

impl allocator_traits_c93b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_3c8f(
        __a: allocator_tuple_ElementOfImplCorpusType,
    ) -> allocator_tuple_ElementOfImplCorpusType {
        __a
    }
}

impl allocator_traits_1aef {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b793(__a: allocator_dc00) -> allocator_dc00 { __a }
}

impl allocator_traits_c21a {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_4a25(
        __a: allocator_tuple_i32_i32_tuple_i32,
    ) -> allocator_tuple_i32_i32_tuple_i32 {
        __a
    }
}

impl allocator_traits_fdee {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_93eb(
        __a: allocator_tuple_i32_i32_vector_u8_bool,
    ) -> allocator_tuple_i32_i32_vector_u8_bool {
        __a
    }
}

impl allocator_traits_7082 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8119(
        __a: allocator_tuple_i32_i32_vector_u8,
    ) -> allocator_tuple_i32_i32_vector_u8 {
        __a
    }
}

impl allocator_traits_allocator_tuple_i32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_i32_0(
        __a: allocator_tuple_i32,
    ) -> allocator_tuple_i32 {
        __a
    }
}

impl allocator_traits_allocator_tuple_array_i32_4 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_array_i32_4_0(
        __a: allocator_tuple_array_i32_4,
    ) -> allocator_tuple_array_i32_4 {
        __a
    }
}

impl allocator_traits_allocator_tuple_list_CopyableAny {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_0eed(
        __a: allocator_tuple_list_CopyableAny,
    ) -> allocator_tuple_list_CopyableAny {
        __a
    }
}

impl allocator_traits_2800 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7406(
        __a: allocator_tuple_list_i32_list_i32,
    ) -> allocator_tuple_list_i32_list_i32 {
        __a
    }
}

impl allocator_traits_453f {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_9147(__a: allocator_d7fb) -> allocator_d7fb { __a }
}

impl allocator_traits_00ca {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_bdb5(__a: allocator_24fb) -> allocator_24fb { __a }
}

impl allocator_traits_a4e9 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_6396(__a: allocator_dde4) -> allocator_dde4 { __a }
}

impl allocator_traits_7e6f {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_65c1(__a: allocator_07af) -> allocator_07af { __a }
}

impl allocator_traits_b670 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_c846(__a: allocator_1f0c) -> allocator_1f0c { __a }
}

impl allocator_traits_058e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_f8d5(__a: allocator_4b70) -> allocator_4b70 { __a }
}

impl allocator_traits_ff4b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5993(__a: allocator_63d3) -> allocator_63d3 { __a }
}

impl allocator_traits_8f5b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_4364(
        __a: allocator_tuple_string_CopyableAny,
    ) -> allocator_tuple_string_CopyableAny {
        __a
    }
}

impl allocator_traits_allocator_tuple_string_string {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_string_string_0(
        __a: allocator_tuple_string_string,
    ) -> allocator_tuple_string_string {
        __a
    }
}

impl allocator_traits_allocator_tuple_string {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_string_0(
        __a: allocator_tuple_string,
    ) -> allocator_tuple_string {
        __a
    }
}

impl allocator_traits_d037 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_ed9c(__a: allocator_2c53) -> allocator_2c53 { __a }
}

impl allocator_traits_f319 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b476(
        __a: allocator_tuple_tuple_CopyableAny,
    ) -> allocator_tuple_tuple_CopyableAny {
        __a
    }
}

impl allocator_traits_6c44 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_c1b9(__a: allocator_419f) -> allocator_419f { __a }
}

impl __Cr_allocator_traits_f702_ff702 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_0bc8(__a: allocator_2ed2) -> allocator_2ed2 { __a }
}

impl allocator_traits_1ab5 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_5bdd(__a: allocator_2980) -> allocator_2980 { __a }
}

impl allocator_traits_7b2e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_a2f8(__a: allocator_356a) -> allocator_356a { __a }
}

impl allocator_traits_450d {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_f8f7(__a: allocator_72b9) -> allocator_72b9 { __a }
}

impl allocator_traits_89aa {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_6c2e(__a: allocator_11ad) -> allocator_11ad { __a }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8d07(__a: allocator_cdb2) -> allocator_cdb2 { __a }
}

impl allocator_traits_74ff {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_fde9(__a: allocator_d625) -> allocator_d625 { __a }
}

impl allocator_traits_b623 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_3f67(
        __a: allocator_tuple_variant_Flag_Flag,
    ) -> allocator_tuple_variant_Flag_Flag {
        __a
    }
}

impl allocator_traits_allocator_tuple_vector_i32_i32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_vector_i32_i32_0(
        __a: allocator_tuple_vector_i32_i32,
    ) -> allocator_tuple_vector_i32_i32 {
        __a
    }
}

impl allocator_traits_40bb {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_4a8c(
        __a: allocator_tuple_u8_ElementOfImplCorpusType,
    ) -> allocator_tuple_u8_ElementOfImplCorpusType {
        __a
    }
}

impl allocator_traits_allocator_tuple_u32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_tuple_u32_0(
        __a: allocator_tuple_u32,
    ) -> allocator_tuple_u32 {
        __a
    }
}

impl allocator_traits_a75e {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_d976(__a: allocator_8ccc) -> allocator_8ccc { __a }
}

impl allocator_traits_fc9a {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_fce6(__a: allocator_32cd) -> allocator_32cd { __a }
}

impl allocator_traits_b355 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_28ea(__a: allocator_a290) -> allocator_a290 { __a }
}

impl allocator_traits_871c {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_ce9b(__a: allocator_6ab5) -> allocator_6ab5 { __a }
}

impl allocator_traits_ff94 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_9c0a(__a: allocator_39d9) -> allocator_39d9 { __a }
}

impl allocator_traits_7d3b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8047(__a: allocator_aca7) -> allocator_aca7 { __a }
}

impl allocator_traits_ce48 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_2d34(__a: allocator_c0b9) -> allocator_c0b9 { __a }
}

impl allocator_traits_732b {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_8488(__a: allocator_e7a9) -> allocator_e7a9 { __a }
}

impl allocator_traits_9370 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_17f9(__a: allocator_d56d) -> allocator_d56d { __a }
}

impl allocator_traits_6ccf {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_45ba(__a: allocator_856f) -> allocator_856f { __a }
}

impl allocator_traits_4df1 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_d0f6(__a: allocator_1975) -> allocator_1975 { __a }
}

impl allocator_traits_a7eb {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_1fab(__a: allocator_f876) -> allocator_f876 { __a }
}

impl allocator_traits_allocator_variant_Flag_Flag {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_variant_Flag_Flag_0(
        __a: allocator_variant_Flag_Flag,
    ) -> allocator_variant_Flag_Flag {
        __a
    }
}

impl allocator_traits_allocator_vector_Edge {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_vector_Edge_0(
        __a: allocator_vector_Edge,
    ) -> allocator_vector_Edge {
        __a
    }
}

impl allocator_traits_allocator_vector_i32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_vector_i32_0(
        __a: allocator_vector_i32,
    ) -> allocator_vector_i32 {
        __a
    }
}

impl allocator_traits_allocator_vector_u8 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_vector_u8_0(
        __a: allocator_vector_u8,
    ) -> allocator_vector_u8 {
        __a
    }
}

impl allocator_traits_allocator_vector_u16 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_vector_u16_0(
        __a: allocator_vector_u16,
    ) -> allocator_vector_u16 {
        __a
    }
}

impl allocator_traits_allocator_Matcher_Node_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Matcher_Node_ptr_0(
        __a: allocator_Matcher_Node_ptr,
    ) -> allocator_Matcher_Node_ptr {
        __a
    }
}

impl allocator_traits_allocator_DefaultExportKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_DefaultExportKind_0(
        __a: allocator_DefaultExportKind,
    ) -> allocator_DefaultExportKind {
        __a
    }
}

impl allocator_traits_allocator_DriverActionKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_DriverActionKind_0(
        __a: allocator_DriverActionKind,
    ) -> allocator_DriverActionKind {
        __a
    }
}

impl allocator_traits_allocator_EdgeKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_EdgeKind_0(
        __a: allocator_EdgeKind,
    ) -> allocator_EdgeKind {
        __a
    }
}

impl allocator_traits_allocator_OpKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_OpKind_0(__a: allocator_OpKind) -> allocator_OpKind {
        __a
    }
}

impl allocator_traits_allocator_SyntheticModuleKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_SyntheticModuleKind_0(
        __a: allocator_SyntheticModuleKind,
    ) -> allocator_SyntheticModuleKind {
        __a
    }
}

impl allocator_traits_allocator_ThenSettleKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_ThenSettleKind_0(
        __a: allocator_ThenSettleKind,
    ) -> allocator_ThenSettleKind {
        __a
    }
}

impl allocator_traits_allocator_WrapperKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_WrapperKind_0(
        __a: allocator_WrapperKind,
    ) -> allocator_WrapperKind {
        __a
    }
}

impl __Cr_allocator_traits_allocator_Chunk_96d65 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Chunk_0(
        __a: __Cr_allocator_Chunk_3b87f,
    ) -> __Cr_allocator_Chunk_3b87f {
        __a
    }
}

impl allocator_traits_allocator_SharedFlag {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_SharedFlag_0(
        __a: allocator_SharedFlag,
    ) -> allocator_SharedFlag {
        __a
    }
}

impl allocator_traits_allocator_SnapshotScopeId {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_SnapshotScopeId_0(
        __a: allocator_SnapshotScopeId,
    ) -> allocator_SnapshotScopeId {
        __a
    }
}

impl allocator_traits_allocator_Handle_JSArray {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Handle_JSArray_0(
        __a: allocator_Handle_JSArray,
    ) -> allocator_Handle_JSArray {
        __a
    }
}

impl allocator_traits_allocator_NumberFormatSpan {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_NumberFormatSpan_0(
        __a: allocator_NumberFormatSpan,
    ) -> allocator_NumberFormatSpan {
        __a
    }
}

impl allocator_traits_allocator_Tagged_Object {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Tagged_Object_0(
        __a: allocator_Tagged_Object,
    ) -> allocator_Tagged_Object {
        __a
    }
}

impl allocator_traits_allocator_AllocatedOperand {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_AllocatedOperand_0(
        __a: allocator_AllocatedOperand,
    ) -> allocator_AllocatedOperand {
        __a
    }
}

impl allocator_traits_allocator_Flag {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Flag_0(__a: allocator_Flag) -> allocator_Flag { __a }
}

impl __Cr_allocator_traits_allocator_Value_76c39 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Value_0(
        __a: __Cr_allocator_Value_dfcb7,
    ) -> __Cr_allocator_Value_dfcb7 {
        __a
    }
}

impl allocator_traits_allocator_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_76b8(
        __a: allocator_FuzzExtMulPairwiseTree,
    ) -> allocator_FuzzExtMulPairwiseTree {
        __a
    }
}

impl allocator_traits_allocator_GenericKind {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_GenericKind_0(
        __a: allocator_GenericKind,
    ) -> allocator_GenericKind {
        __a
    }
}

impl allocator_traits_allocator_Nullability {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Nullability_0(
        __a: allocator_Nullability,
    ) -> allocator_Nullability {
        __a
    }
}

impl allocator_traits_allocator_WasmOpcode {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_WasmOpcode_0(
        __a: allocator_WasmOpcode,
    ) -> allocator_WasmOpcode {
        __a
    }
}

impl allocator_traits_allocator_WasmValue {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_WasmValue_0(
        __a: allocator_WasmValue,
    ) -> allocator_WasmValue {
        __a
    }
}

impl allocator_traits_allocator_FieldType {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_FieldType_0(
        __a: allocator_FieldType,
    ) -> allocator_FieldType {
        __a
    }
}

impl allocator_traits_allocator_RecursionGroup {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_RecursionGroup_0(
        __a: allocator_RecursionGroup,
    ) -> allocator_RecursionGroup {
        __a
    }
}

impl allocator_traits_allocator_SubType {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_SubType_0(
        __a: allocator_SubType,
    ) -> allocator_SubType {
        __a
    }
}

impl allocator_traits_allocator_ValType {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_ValType_0(
        __a: allocator_ValType,
    ) -> allocator_ValType {
        __a
    }
}

impl allocator_traits_ZoneAllocator_u32 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_ZoneAllocator_u32_0(
        __a: ZoneAllocator_u32,
    ) -> ZoneAllocator_u32 {
        __a
    }
}
