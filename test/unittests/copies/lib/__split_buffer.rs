// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::experimental::fuzztests::modules_fuzztest::{DriverActionSpec, EdgeSpec, SourceModuleSpec, StmtSpec};
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember_const_GCed_a77d;
use crate::include::cppgc::persistent::{BasicPersistent, BasicPersistent_GCed_240_StrongPersistentPolicy};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_metrics::{WasmModuleCompiled, WasmModuleDecoded, WasmModuleInstantiated};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::String_;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::__algorithm::move_::{__Cr_move__T_T_T_118_aa873, __Cr_move__T_T_T_118_fe517};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_400bf;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr};
use crate::lib::__memory::allocate_at_least::__Cr___allocate_at_least_T_usize_45_a6fd3;
use crate::lib::__memory::allocator::{
    allocator, allocator_375c, allocator_3db1, allocator_75ea, allocator_77ff, allocator_AnyInvocable_fn,
    allocator_DictionaryEntry_string, allocator_Matcher_BasicBlock_ptr_ref, allocator_Matcher_Node_ptr_ref,
    allocator_Matcher_u16_ref, allocator_Matcher_u32_ref, allocator_Matcher_u8_ref, allocator_ce71,
    allocator_optional_ASTNode, allocator_string_view, allocator_tuple_string, allocator_tuple_tuple_CopyableAny,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_00ca, allocator_traits_a3f5, allocator_traits_allocator_tuple_CopyableAny,
    allocator_traits_allocator_tuple_list_CopyableAny, allocator_traits_b670, allocator_traits_f702,
    allocator_traits_ff4b,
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
    __Cr_shared_ptr_TestInfo_e1c50, __Cr_shared_ptr_TestInfo_e733f, __Cr_shared_ptr_TestInfo_f29e3, shared_ptr,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_6b6d, unique_ptr_9903, unique_ptr_CachedData, unique_ptr_ConcurrentAllocationThread,
    unique_ptr_ConsumeCodeCacheTask, unique_ptr_CustomSpaceBase, unique_ptr_DeserializeThread,
    unique_ptr_IdentityMapOnClientThread, unique_ptr_InfiniteLooperThread, unique_ptr_IsolateAllocatingThread,
    unique_ptr_MergeThread, unique_ptr_SharedFixedArrayAllocationThread, unique_ptr_SharedMapSpaceAllocationThread,
    unique_ptr_SharedOldSpaceAllocationThread, unique_ptr_b3bc, unique_ptr_c1d7, unique_ptr_c5fa, unique_ptr_u32,
    unique_ptr_u8_array,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_ASTNode_0};
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_1b0b7, __Cr___split_buffer_size_layout_4213_34213,
    __Cr___split_buffer_size_layout_7ae8_d7ae8, __Cr___split_buffer_size_layout_7fc1_47fc1,
    __Cr___split_buffer_size_layout_e771_0e771, __split_buffer_005b, __split_buffer_05e1, __split_buffer_079c,
    __split_buffer_08cd, __split_buffer_09b4, __split_buffer_0eb8__ConstructTransaction, __split_buffer_1124,
    __split_buffer_19a6, __split_buffer_1f7b__ConstructTransaction, __split_buffer_21ff, __split_buffer_2248,
    __split_buffer_2795, __split_buffer_2a21, __split_buffer_2fc5, __split_buffer_30b5__ConstructTransaction,
    __split_buffer_320a, __split_buffer_365d__ConstructTransaction, __split_buffer_3f36, __split_buffer_4126,
    __split_buffer_4169, __split_buffer_451a, __split_buffer_45cf, __split_buffer_46fb, __split_buffer_48a6,
    __split_buffer_48de, __split_buffer_511d, __split_buffer_5282__ConstructTransaction, __split_buffer_542d,
    __split_buffer_58e8, __split_buffer_5b4d, __split_buffer_6496, __split_buffer_7ca7, __split_buffer_7d6a,
    __split_buffer_7d83, __split_buffer_8334, __split_buffer_9206, __split_buffer_932d, __split_buffer_9465,
    __split_buffer_9531__ConstructTransaction, __split_buffer_9666, __split_buffer_96a5,
    __split_buffer_9bdb__ConstructTransaction, __split_buffer_9ecf__ConstructTransaction,
    __split_buffer_AnyInvocable_fn_7b9a, __split_buffer_CopyableAny_08cf__ConstructTransaction,
    __split_buffer_DriverActionSpec_4953__ConstructTransaction, __split_buffer_EdgeSpec_a423__ConstructTransaction,
    __split_buffer_Edge_bd7a__ConstructTransaction, __split_buffer_Entry_ca08__ConstructTransaction,
    __split_buffer_FieldType_db25__ConstructTransaction, __split_buffer_FuzzBinopOp_7e6b__ConstructTransaction,
    __split_buffer_FuzzTest_ptr_7525__ConstructTransaction, __split_buffer_Input_ptr_0606__ConstructTransaction,
    __split_buffer_Matcher_u16_ref_0fb9, __split_buffer_Matcher_u32_ref_1a64, __split_buffer_Matcher_u8_ref_4f84,
    __split_buffer_Module_6210__ConstructTransaction, __split_buffer_Prefilter_ptr_8b48__ConstructTransaction,
    __split_buffer_RecursionGroup_aaa8__ConstructTransaction, __split_buffer_Regexp_ptr_dc73__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_2d31__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_a65f__ConstructTransaction,
    __split_buffer_SnapshotData_ptr_c39b__ConstructTransaction,
    __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction, __split_buffer_StackEntry_097f,
    __split_buffer_State_b0d2__ConstructTransaction, __split_buffer_State_ptr_ptr_ad53__ConstructTransaction,
    __split_buffer_StmtSpec_df92__ConstructTransaction, __split_buffer_SubType_0904__ConstructTransaction,
    __split_buffer_Thread_ptr_c500__ConstructTransaction, __split_buffer_ValType_7f4e__ConstructTransaction,
    __split_buffer_Value_cf02__ConstructTransaction, __split_buffer_a5e9__ConstructTransaction,
    __split_buffer_array_i32_4_bb3b, __split_buffer_array_u8_16_a329, __split_buffer_b19e, __split_buffer_ba90,
    __split_buffer_bccc, __split_buffer_c69c__ConstructTransaction, __split_buffer_c6b7,
    __split_buffer_cd79__ConstructTransaction, __split_buffer_cea7, __split_buffer_dc67__ConstructTransaction,
    __split_buffer_e277, __split_buffer_e32f, __split_buffer_e7e6, __split_buffer_e7e6__ConstructTransaction,
    __split_buffer_e804__ConstructTransaction, __split_buffer_f6c1__ConstructTransaction,
    __split_buffer_f77b__ConstructTransaction, __split_buffer_fc3a, __split_buffer_fe6c,
    __split_buffer_i16_cca8__ConstructTransaction, __split_buffer_i32_1aae, __split_buffer_i32_9647,
    __split_buffer_i8_ptr_50b9__ConstructTransaction, __split_buffer_optional_ASTNode_dbb1,
    __split_buffer_pair_f64_usize_4792, __split_buffer_pair_usize_i32_0156, __split_buffer_size_layout_00ca,
    __split_buffer_size_layout_04d8, __split_buffer_size_layout_04e4, __split_buffer_size_layout_0956,
    __split_buffer_size_layout_09b0, __split_buffer_size_layout_0b0b, __split_buffer_size_layout_0d47,
    __split_buffer_size_layout_0d63, __split_buffer_size_layout_0e77, __split_buffer_size_layout_0fa5,
    __split_buffer_size_layout_1403, __split_buffer_size_layout_150c, __split_buffer_size_layout_18e9,
    __split_buffer_size_layout_19de, __split_buffer_size_layout_1a1e, __split_buffer_size_layout_1d76,
    __split_buffer_size_layout_1e35, __split_buffer_size_layout_1e9b, __split_buffer_size_layout_2103,
    __split_buffer_size_layout_2236, __split_buffer_size_layout_2271, __split_buffer_size_layout_28ac,
    __split_buffer_size_layout_2beb, __split_buffer_size_layout_2d4d, __split_buffer_size_layout_2e64,
    __split_buffer_size_layout_3161, __split_buffer_size_layout_344a, __split_buffer_size_layout_358c,
    __split_buffer_size_layout_35f7, __split_buffer_size_layout_37cc, __split_buffer_size_layout_38be,
    __split_buffer_size_layout_39e2, __split_buffer_size_layout_3a03, __split_buffer_size_layout_3c82,
    __split_buffer_size_layout_3f8c, __split_buffer_size_layout_43cb, __split_buffer_size_layout_4445,
    __split_buffer_size_layout_4496, __split_buffer_size_layout_4a94, __split_buffer_size_layout_5212,
    __split_buffer_size_layout_5240, __split_buffer_size_layout_52c6, __split_buffer_size_layout_5663,
    __split_buffer_size_layout_5781, __split_buffer_size_layout_59b6, __split_buffer_size_layout_5bb4,
    __split_buffer_size_layout_64df, __split_buffer_size_layout_659c, __split_buffer_size_layout_6751,
    __split_buffer_size_layout_6846, __split_buffer_size_layout_6aae, __split_buffer_size_layout_6c02,
    __split_buffer_size_layout_6d1e, __split_buffer_size_layout_6f53, __split_buffer_size_layout_6fe3,
    __split_buffer_size_layout_7065, __split_buffer_size_layout_7163, __split_buffer_size_layout_7195,
    __split_buffer_size_layout_7243, __split_buffer_size_layout_745d, __split_buffer_size_layout_76c1,
    __split_buffer_size_layout_7942, __split_buffer_size_layout_79ff, __split_buffer_size_layout_7a2b,
    __split_buffer_size_layout_7afe, __split_buffer_size_layout_7c22, __split_buffer_size_layout_7f58,
    __split_buffer_size_layout_833f, __split_buffer_size_layout_859b, __split_buffer_size_layout_88fd,
    __split_buffer_size_layout_8913, __split_buffer_size_layout_89d5, __split_buffer_size_layout_9215,
    __split_buffer_size_layout_9b9d, __split_buffer_size_layout_a065, __split_buffer_size_layout_a643,
    __split_buffer_size_layout_a6f0, __split_buffer_size_layout_a7af, __split_buffer_size_layout_ae08,
    __split_buffer_size_layout_aec3, __split_buffer_size_layout_b6c5, __split_buffer_size_layout_b780,
    __split_buffer_size_layout_bcc0, __split_buffer_size_layout_bdf2, __split_buffer_size_layout_c5dc,
    __split_buffer_size_layout_c786, __split_buffer_size_layout_c930, __split_buffer_size_layout_cb77,
    __split_buffer_size_layout_cc22, __split_buffer_size_layout_cd98, __split_buffer_size_layout_cf28,
    __split_buffer_size_layout_d011, __split_buffer_size_layout_d05d, __split_buffer_size_layout_d1de,
    __split_buffer_size_layout_d37c, __split_buffer_size_layout_e6d6, __split_buffer_size_layout_e71c,
    __split_buffer_size_layout_e911, __split_buffer_size_layout_ebae, __split_buffer_size_layout_ee0d,
    __split_buffer_size_layout_ef52, __split_buffer_size_layout_f398, __split_buffer_size_layout_f8b9,
    __split_buffer_size_layout_fa19, __split_buffer_string_view_d355,
    __split_buffer_string_view_d355__ConstructTransaction, __split_buffer_tuple_string_6d62,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::pair::{
    pair, pair_const_u32_string, pair_fn_const_void_ptr, pair_span_const_u8_9d38, pair_string_Regexp_ptr,
};
use crate::lib::__vector::vector::{__Cr_vector_Edge_d92ad, vector_JsType, vector_i32, vector_u16};
use crate::lib::json::value::Value;
use crate::lib::list::{
    list_6dd3, list_98dd, list_CopyableAny, list_ElementOfImplCorpusType, list_c7b7, list_c801, list_db77, list_ff33,
    list_i32, list_tuple_ElementOfImplCorpusType_u8, list_tuple_i8, list_tuple_string_CopyableAny,
    list_tuple_u8_ElementOfImplCorpusType,
};
use crate::lib::map::map_i32_i32;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_void_ce91, Impl};
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_split_internal::Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, tuple_1705, tuple_225c, tuple_292b, tuple_4b37, tuple_59c5, tuple_5abf, tuple_5bd2, tuple_7018,
    tuple_7caf, tuple_8356, tuple_8723, tuple_ASTNode_CopyableAny_CopyableAny, tuple_CopyableAny_7dda,
    tuple_CopyableAny_CopyableAny, tuple_CopyableAny_aefe, tuple_ElementOfImplCorpusType_u8, tuple_array_i32_4,
    tuple_b38f, tuple_c20e, tuple_cefd, tuple_d73d, tuple_f893, tuple_fff1, tuple_i32_i32_tuple_i32,
    tuple_i32_i32_vector_u8, tuple_i32_i32_vector_u8_bool, tuple_list_i32_list_i32, tuple_string_CopyableAny,
    tuple_string_string, tuple_u8_ElementOfImplCorpusType, tuple_vector_i32_i32,
};
use crate::lib::variant::{
    variant_00fe, variant_37e9, variant_CopyableAny_dc04, variant_CopyableAny_f486,
    variant_ElementOfImplCorpusType_i32, variant_ElementOfImplCorpusType_u32, variant_ExitCodeT_SignalT, variant_d3fa,
    variant_e1d0, variant_ede0, variant_i8_ElementOfImplCorpusType,
};
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, FrameStateDescriptor, Instruction, InstructionOperand,
};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::persistent_map::compiler_PersistentMap_7814f;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turbofan_types::Type;
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandleUnchecked, Handle};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::profiler::heap_snapshot_generator::HeapGraphEdge;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_objects::WasmExportedFunction;
use crate::src::zone::zone_allocator::{RecyclingZoneAllocator, ZoneAllocator};
use crate::src::zone::zone_segment::Segment;
use crate::test_::common::collector::Collector_Chunk;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest_BlockCompletion, InstructionSequenceTest_LoopData,
};
use crate::test_::unittests::copies::lib::__algorithm::move_::{
    move__600d, move__Module_ptr_Module_ptr, move__SubType_ptr_SubType_ptr, move__Value_ptr_Value_ptr, move__c576,
};
use crate::test_::unittests::copies::lib::__memory::allocate_at_least::__allocate_at_least_ZoneIntAllocator_cccf;
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_02b9, __uninitialized_allocator_relocate_03af,
    __uninitialized_allocator_relocate_0554, __uninitialized_allocator_relocate_066a,
    __uninitialized_allocator_relocate_072f, __uninitialized_allocator_relocate_0c79,
    __uninitialized_allocator_relocate_0d5b, __uninitialized_allocator_relocate_15ad,
    __uninitialized_allocator_relocate_1759, __uninitialized_allocator_relocate_2057,
    __uninitialized_allocator_relocate_22b7, __uninitialized_allocator_relocate_273f,
    __uninitialized_allocator_relocate_2a24, __uninitialized_allocator_relocate_2b99,
    __uninitialized_allocator_relocate_32c2, __uninitialized_allocator_relocate_3374,
    __uninitialized_allocator_relocate_3989, __uninitialized_allocator_relocate_3a08,
    __uninitialized_allocator_relocate_3d6b, __uninitialized_allocator_relocate_3db4,
    __uninitialized_allocator_relocate_40e9, __uninitialized_allocator_relocate_4245,
    __uninitialized_allocator_relocate_490c, __uninitialized_allocator_relocate_4eea,
    __uninitialized_allocator_relocate_549d, __uninitialized_allocator_relocate_6050,
    __uninitialized_allocator_relocate_60ff, __uninitialized_allocator_relocate_6843,
    __uninitialized_allocator_relocate_6c1a, __uninitialized_allocator_relocate_6d65,
    __uninitialized_allocator_relocate_6e7d, __uninitialized_allocator_relocate_798e,
    __uninitialized_allocator_relocate_7a1b, __uninitialized_allocator_relocate_7cf5,
    __uninitialized_allocator_relocate_82c8, __uninitialized_allocator_relocate_85c4,
    __uninitialized_allocator_relocate_89ee, __uninitialized_allocator_relocate_8b13,
    __uninitialized_allocator_relocate_91fc, __uninitialized_allocator_relocate_97fb,
    __uninitialized_allocator_relocate_ac21, __uninitialized_allocator_relocate_ad02,
    __uninitialized_allocator_relocate_add2, __uninitialized_allocator_relocate_ae26,
    __uninitialized_allocator_relocate_allocator_ASTNode_ASTNode_ptr,
    __uninitialized_allocator_relocate_allocator_Block_Block_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_Frame_Frame_ptr,
    __uninitialized_allocator_relocate_allocator_IRObject_IRObject_ptr,
    __uninitialized_allocator_relocate_allocator_Input_Input_ptr,
    __uninitialized_allocator_relocate_allocator_Module_Module_ptr,
    __uninitialized_allocator_relocate_allocator_State_State_ptr,
    __uninitialized_allocator_relocate_allocator_SubType_SubType_ptr,
    __uninitialized_allocator_relocate_allocator_Value_Value_ptr, __uninitialized_allocator_relocate_b71a,
    __uninitialized_allocator_relocate_ba30, __uninitialized_allocator_relocate_bf4a,
    __uninitialized_allocator_relocate_c1d2, __uninitialized_allocator_relocate_c27c,
    __uninitialized_allocator_relocate_c3d5, __uninitialized_allocator_relocate_cc2c,
    __uninitialized_allocator_relocate_cd25, __uninitialized_allocator_relocate_d140,
    __uninitialized_allocator_relocate_d7bd, __uninitialized_allocator_relocate_de1e,
    __uninitialized_allocator_relocate_dfaa, __uninitialized_allocator_relocate_e208,
    __uninitialized_allocator_relocate_e27d, __uninitialized_allocator_relocate_e4a6,
    __uninitialized_allocator_relocate_e529, __uninitialized_allocator_relocate_e7d0,
    __uninitialized_allocator_relocate_ea3f, __uninitialized_allocator_relocate_f0e8,
    __uninitialized_allocator_relocate_f4ed, __uninitialized_allocator_relocate_f5ad,
    __uninitialized_allocator_relocate_f92b, __uninitialized_allocator_relocate_fd6d,
};
use crate::test_::unittests::copies::lib::list::list_24c3;
use crate::test_::unittests::copies::lib::variant::{variant_09ab, variant_1f78};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::TestAllocationSampler_Allocation;
use crate::test_::unittests::heap::cppgc::free_list_unittest::Block;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::global_handles_unittest::TracedReferenceWrapper;
use crate::test_::unittests::heap::inner_pointer_resolution_unittest::InnerPointerResolutionTest_ObjectRequest;
use crate::test_::unittests::heap::safepoint_unittest::{ParkedThread, RunningThread};
use crate::test_::unittests::interpreter::bytecode_generator_unittest::GoldenCase;
use crate::test_::unittests::interpreter::bytecode_register_optimizer_unittest::BytecodeRegisterOptimizerTest_RegisterTransfer;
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
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherDescriberInterface, Matcher_f37d, Matcher_string_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::re2::src::re2::compile::Frag;
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;
use crate::third_party::re2::src::re2::parse::{Frame, Splice};
use crate::third_party::re2::src::re2::prefilter::{Prefilter, Prefilter_Info};
use crate::third_party::re2::src::re2::prefilter_tree::PrefilterTree_Entry;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::re2::RE2;
use crate::third_party::re2::src::re2::regexp::{Regexp, RuneRange};
use crate::third_party::re2::src::re2::walker::WalkState;

impl __split_buffer_size_layout_859b {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_AnyInvocable_fn_ptr_ref(
        this: *mut Self,
        __first: *mut *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7a1b(
            &raw mut (*this).__front_cap_ as *mut allocator_AnyInvocable_fn,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d011 {
    #[inline]
    pub unsafe fn __relocate_Block_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Block,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Block_Block_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Block>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0e77 {
    #[inline]
    pub unsafe fn __relocate_BasicCrossThreadPersistent_GCed_69a7_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e4a6(
            &raw mut (*this).__front_cap_ as *mut allocator_375c,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7942 {
    #[inline]
    pub unsafe fn __relocate_BasicCrossThreadPersistent_GCed_e4e9_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_072f(
            &raw mut (*this).__front_cap_ as *mut allocator_3db1,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0956 {
    #[inline]
    pub unsafe fn __relocate_BasicMember_GCed_50b4_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicMember_const_GCed_a77d,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fd6d(
            &raw mut (*this).__front_cap_ as *mut allocator<BasicMember_const_GCed_a77d>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_bcc0 {
    #[inline]
    pub unsafe fn __relocate_BasicPersistent_GCed_StrongPersistentPolicy_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicPersistent<GCed, StrongPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ba30(
            &raw mut (*this).__front_cap_ as *mut allocator_ce71,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7f58 {
    #[inline]
    pub unsafe fn __relocate_BasicPersistent_GCed_WeakPersistentPolicy_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicPersistent<GCed, WeakPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2057(
            &raw mut (*this).__front_cap_ as *mut allocator_75ea,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_00ca {
    #[inline]
    pub unsafe fn __relocate_BasicPersistent_GCed_240_StrongPersistentPolicy_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicPersistent_GCed_240_StrongPersistentPolicy,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1759(
            &raw mut (*this).__front_cap_ as *mut allocator<BasicPersistent_GCed_240_StrongPersistentPolicy>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_358c {
    #[inline]
    pub unsafe fn __relocate_BasicPersistent_EphemeronKey_9f7d_ptr_ref(
        this: *mut Self,
        __first: *mut *mut BasicPersistent<EphemeronKey, StrongPersistentPolicy>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6050(
            &raw mut (*this).__front_cap_ as *mut allocator_77ff,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_833f {
    #[inline]
    pub unsafe fn __relocate_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2a24(
            &raw mut (*this).__front_cap_ as *mut allocator<CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_CopyableAny_ptr(
        this: *mut Self,
        __pivot: *mut CopyableAny,
        __first: *mut *mut CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut CopyableAny {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_2a24(
            &raw mut (*this).__front_cap_ as *mut allocator<CopyableAny>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_2a24(
            &raw mut (*this).__front_cap_ as *mut allocator<CopyableAny>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_150c {
    #[inline]
    pub unsafe fn __relocate_DictionaryEntry_string_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DictionaryEntry<basic_string<i8>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d140(
            &raw mut (*this).__front_cap_ as *mut allocator_DictionaryEntry_string,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_DictionaryEntry_string_ptr(
        this: *mut Self,
        __pivot: *mut DictionaryEntry<basic_string<i8>>,
        __first: *mut *mut DictionaryEntry<basic_string<i8>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut DictionaryEntry<basic_string<i8>> {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_d140(
            &raw mut (*this).__front_cap_ as *mut allocator_DictionaryEntry_string,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_d140(
            &raw mut (*this).__front_cap_ as *mut allocator_DictionaryEntry_string,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_59b6 {
    #[inline]
    pub unsafe fn __relocate_FilePathAndData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut FilePathAndData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cd25(
            &raw mut (*this).__front_cap_ as *mut allocator<FilePathAndData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8913 {
    #[inline]
    pub unsafe fn __relocate_Input_ptr_ref(
        this: *mut Self,
        __first: *mut *mut FuzzTestFuzzerImpl_Input,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Input_Input_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<FuzzTestFuzzerImpl_Input>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0b0b {
    #[inline]
    pub unsafe fn __relocate_State_ptr_ref(
        this: *mut Self,
        __first: *mut *mut RegexpDFA_State,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_State_State_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<RegexpDFA_State>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e6d6 {
    #[inline]
    pub unsafe fn __relocate_StateTransition_ptr_ref(
        this: *mut Self,
        __first: *mut *mut RegexpDFA_State_StateTransition,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6843(
            &raw mut (*this).__front_cap_ as *mut allocator<RegexpDFA_State_StateTransition>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3a03 {
    #[inline]
    pub unsafe fn __relocate_ASTNode_ptr_ref(
        this: *mut Self,
        __first: *mut *mut ASTNode,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_ASTNode_ASTNode_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<ASTNode>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cb77 {
    #[inline]
    pub unsafe fn __relocate_IRObject_ptr_ref(
        this: *mut Self,
        __first: *mut *mut IRObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_IRObject_IRObject_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<IRObject>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7c22 {
    #[inline]
    pub unsafe fn __relocate_Frame_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Frame,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Frame_Frame_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Frame>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ee0d {
    #[inline]
    pub unsafe fn __Cr___relocate_Entry_ptr_ref_usize_ref_usize_ref_d6a68(
        this: *mut Self,
        __first: *mut *mut PrefilterTree_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<PrefilterTree_Entry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_37cc {
    #[inline]
    pub unsafe fn __relocate_list_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut list_CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ae26(
            &raw mut (*this).__front_cap_ as *mut allocator<list_CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1d76 {
    #[inline]
    pub unsafe fn __relocate_list_6dd3_ptr_ref(
        this: *mut Self,
        __first: *mut *mut list_6dd3,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e208(
            &raw mut (*this).__front_cap_ as *mut allocator<list_6dd3>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5240 {
    #[inline]
    pub unsafe fn __relocate_list_tuple_string_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut list_tuple_string_CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_85c4(
            &raw mut (*this).__front_cap_ as *mut allocator<list_tuple_string_CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1e35 {
    #[inline]
    pub unsafe fn __relocate_list_c7b7_ptr_ref(
        this: *mut Self,
        __first: *mut *mut list_c7b7,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0d5b(
            &raw mut (*this).__front_cap_ as *mut allocator<list_c7b7>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3c82 {
    #[inline]
    pub unsafe fn __relocate_list_24c3_ptr_ref(
        this: *mut Self,
        __first: *mut *mut list_24c3,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c27c(
            &raw mut (*this).__front_cap_ as *mut allocator<list_24c3>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b6c5 {
    #[inline]
    pub unsafe fn __relocate_map_i32_i32_ptr_ref(
        this: *mut Self,
        __first: *mut *mut map_i32_i32,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f5ad(
            &raw mut (*this).__front_cap_ as *mut allocator<map_i32_i32>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_aec3 {
    #[inline]
    pub unsafe fn __relocate_optional_ASTNode_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_82c8(
            &raw mut (*this).__front_cap_ as *mut allocator_optional_ASTNode,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5781 {
    #[inline]
    pub unsafe fn __relocate_tuple_CopyableAny_7dda_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_CopyableAny_7dda,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_add2(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_CopyableAny_7dda>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __Cr___split_buffer_size_layout_4213_34213 {
    #[inline]
    pub unsafe fn __relocate_tuple_CopyableAny_aefe_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_CopyableAny_aefe,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_22b7(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_CopyableAny_aefe>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_35f7 {
    #[inline]
    pub unsafe fn __relocate_tuple_CopyableAny_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_CopyableAny_CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_91fc(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_CopyableAny_CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f8b9 {
    #[inline]
    pub unsafe fn __relocate_tuple_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3374(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<CopyableAny>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_09b0 {
    #[inline]
    pub unsafe fn __relocate_tuple_b38f_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_b38f,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cc2c(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_b38f>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_19de {
    #[inline]
    pub unsafe fn __relocate_tuple_1705_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_1705,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0c79(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_1705>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c786 {
    #[inline]
    pub unsafe fn __relocate_tuple_c20e_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_c20e,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_40e9(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_c20e>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4496 {
    #[inline]
    pub unsafe fn __relocate_tuple_5abf_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_5abf,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_dfaa(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_5abf>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e71c {
    #[inline]
    pub unsafe fn __relocate_tuple_8723_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_8723,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3a08(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_8723>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_76c1 {
    #[inline]
    pub unsafe fn __relocate_tuple_292b_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_292b,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_273f(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_292b>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7243 {
    #[inline]
    pub unsafe fn __relocate_tuple_ASTNode_CopyableAny_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_ASTNode_CopyableAny_CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e529(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_ASTNode_CopyableAny_CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_04d8 {
    #[inline]
    pub unsafe fn __relocate_tuple_list_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<list_CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ac21(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<list_CopyableAny>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_659c {
    #[inline]
    pub unsafe fn __relocate_tuple_list_i32_list_i32_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_list_i32_list_i32,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_89ee(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_list_i32_list_i32>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2beb {
    #[inline]
    pub unsafe fn __relocate_tuple_fff1_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_fff1,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3d6b(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_fff1>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a643 {
    #[inline]
    pub unsafe fn __relocate_tuple_list_tuple_string_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7cf5(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6fe3 {
    #[inline]
    pub unsafe fn __relocate_tuple_4b37_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_4b37,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c3d5(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_4b37>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_04e4 {
    #[inline]
    pub unsafe fn __relocate_tuple_7018_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_7018,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_60ff(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_7018>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cf28 {
    #[inline]
    pub unsafe fn __relocate_tuple_a178_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<list_c801>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_02b9(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<list_c801>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2271 {
    #[inline]
    pub unsafe fn __relocate_tuple_5bd2_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_5bd2,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4245(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_5bd2>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cc22 {
    #[inline]
    pub unsafe fn __relocate_tuple_44cc_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<list_24c3>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_32c2(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<list_24c3>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e911 {
    #[inline]
    pub unsafe fn __relocate_tuple_string_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_string_CopyableAny,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e27d(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_string_CopyableAny>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_43cb {
    #[inline]
    pub unsafe fn __relocate_tuple_8356_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_8356,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6d65(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_8356>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0d47 {
    #[inline]
    pub unsafe fn __relocate_tuple_tuple_CopyableAny_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_15ad(
            &raw mut (*this).__front_cap_ as *mut allocator_tuple_tuple_CopyableAny,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5663 {
    #[inline]
    pub unsafe fn __relocate_tuple_59d1_ptr_ref(
        this: *mut Self,
        __first: *mut *mut __Cr_tuple_39ed7<tuple_fff1>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f4ed(
            &raw mut (*this).__front_cap_ as *mut allocator<__Cr_tuple_39ed7<tuple_fff1>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_fa19 {
    #[inline]
    pub unsafe fn __relocate_tuple_d73d_ptr_ref(
        this: *mut Self,
        __first: *mut *mut tuple_d73d,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ad02(
            &raw mut (*this).__front_cap_ as *mut allocator<tuple_d73d>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d37c {
    #[inline]
    pub unsafe fn __relocate_variant_CopyableAny_dc04_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_CopyableAny_dc04,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c1d2(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_CopyableAny_dc04>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1403 {
    #[inline]
    pub unsafe fn __relocate_variant_CopyableAny_f486_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_CopyableAny_f486,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_03af(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_CopyableAny_f486>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c930 {
    #[inline]
    pub unsafe fn __relocate_variant_d3fa_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_d3fa,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4eea(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_d3fa>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7195 {
    #[inline]
    pub unsafe fn __relocate_variant_e1d0_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_e1d0,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0554(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_e1d0>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1e9b {
    #[inline]
    pub unsafe fn __relocate_variant_00fe_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_00fe,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_97fb(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_00fe>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6c02 {
    #[inline]
    pub unsafe fn __relocate_variant_37e9_ptr_ref(
        this: *mut Self,
        __first: *mut *mut variant_37e9,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e7d0(
            &raw mut (*this).__front_cap_ as *mut allocator<variant_37e9>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_18e9 {
    #[inline]
    pub unsafe fn __relocate_Matcher_i32_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher_i32_ref,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_b71a(
            &raw mut (*this).__front_cap_ as *mut allocator<Matcher_i32_ref>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f398 {
    #[inline]
    pub unsafe fn __relocate_Matcher_f37d_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher_f37d,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6e7d(
            &raw mut (*this).__front_cap_ as *mut allocator<Matcher_f37d>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6846 {
    #[inline]
    pub unsafe fn __relocate_Matcher_string_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher_string_ref,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f92b(
            &raw mut (*this).__front_cap_ as *mut allocator<Matcher_string_ref>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3f8c {
    #[inline]
    pub unsafe fn __relocate_Matcher_u8_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*const u8, u8>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f0e8(
            &raw mut (*this).__front_cap_ as *mut allocator_Matcher_u8_ref,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d05d {
    #[inline]
    pub unsafe fn __relocate_Matcher_u32_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*const u32, u32>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ea3f(
            &raw mut (*this).__front_cap_ as *mut allocator_Matcher_u32_ref,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_4445 {
    #[inline]
    pub unsafe fn __relocate_Matcher_u16_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*const u16, u16>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_798e(
            &raw mut (*this).__front_cap_ as *mut allocator_Matcher_u16_ref,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ebae {
    #[inline]
    pub unsafe fn __relocate_Matcher_TryAbortResult_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher_TryAbortResult_ref,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_549d(
            &raw mut (*this).__front_cap_ as *mut allocator<Matcher_TryAbortResult_ref>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ae08 {
    #[inline]
    pub unsafe fn __relocate_Matcher_BasicBlock_ptr_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d7bd(
            &raw mut (*this).__front_cap_ as *mut allocator_Matcher_BasicBlock_ptr_ref,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_39e2 {
    #[inline]
    pub unsafe fn __relocate_Matcher_Node_ptr_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*mut Node>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6c1a(
            &raw mut (*this).__front_cap_ as *mut allocator<Matcher<*mut Node>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_64df {
    #[inline]
    pub unsafe fn __relocate_Matcher_Node_ptr_ref_ptr_ref(
        this: *mut Self,
        __first: *mut *mut Matcher<*const *mut Node, *mut Node>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3db4(
            &raw mut (*this).__front_cap_ as *mut allocator_Matcher_Node_ptr_ref,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a065 {
    #[inline]
    pub unsafe fn __relocate_TracedReference_Object_ptr_ref(
        this: *mut Self,
        __first: *mut *mut TracedReference<Object>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3989(
            &raw mut (*this).__front_cap_ as *mut allocator<TracedReference<Object>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_bdf2 {
    #[inline]
    pub unsafe fn __relocate_SnapshotSourceScopeData_ptr_ref(
        this: *mut Self,
        __first: *mut *mut SnapshotSourceScopeData,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_490c(
            &raw mut (*this).__front_cap_ as *mut allocator<SnapshotSourceScopeData>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6d1e {
    #[inline]
    pub unsafe fn __relocate_VariableDefinition_ptr_ref(
        this: *mut Self,
        __first: *mut *mut VariableDefinition,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_de1e(
            &raw mut (*this).__front_cap_ as *mut allocator<VariableDefinition>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7163 {
    #[inline]
    pub unsafe fn __relocate_GoldenCase_ptr_ref(
        this: *mut Self,
        __first: *mut *mut GoldenCase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_bf4a(
            &raw mut (*this).__front_cap_ as *mut allocator<GoldenCase>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cd98 {
    #[inline]
    pub unsafe fn __relocate_DebugSideTableEntry_ptr_ref(
        this: *mut Self,
        __first: *mut *mut DebugSideTableEntry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8b13(
            &raw mut (*this).__front_cap_ as *mut allocator<DebugSideTableEntry>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1a1e {
    #[inline]
    pub unsafe fn __relocate_with_pivot_Value_ptr(
        this: *mut Self,
        __pivot: *mut Value,
        __first: *mut *mut Value,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Value {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Value_Value_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Value>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Value_Value_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Value>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_745d {
    #[inline]
    pub unsafe fn __relocate_with_pivot_SourceModuleSpec_ptr(
        this: *mut Self,
        __pivot: *mut SourceModuleSpec,
        __first: *mut *mut SourceModuleSpec,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut SourceModuleSpec {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_2b99(
            &raw mut (*this).__front_cap_ as *mut allocator<SourceModuleSpec>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_2b99(
            &raw mut (*this).__front_cap_ as *mut allocator<SourceModuleSpec>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __Cr___split_buffer_size_layout_7fc1_47fc1 {
    #[inline]
    pub unsafe fn __relocate_with_pivot_Module_ptr(
        this: *mut Self,
        __pivot: *mut Module,
        __first: *mut *mut Module,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Module {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Module_Module_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Module>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Module_Module_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<Module>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_79ff {
    #[inline]
    pub unsafe fn __relocate_with_pivot_RecursionGroup_ptr(
        this: *mut Self,
        __pivot: *mut RecursionGroup,
        __first: *mut *mut RecursionGroup,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut RecursionGroup {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_066a(
            &raw mut (*this).__front_cap_ as *mut allocator<RecursionGroup>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_066a(
            &raw mut (*this).__front_cap_ as *mut allocator<RecursionGroup>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_0fa5 {
    #[inline]
    pub unsafe fn __relocate_with_pivot_SubType_ptr(
        this: *mut Self,
        __pivot: *mut SubType,
        __first: *mut *mut SubType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut SubType {
        let result = (*this).__begin_;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_SubType_SubType_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<SubType>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_SubType_SubType_ptr(
            &raw mut (*this).__front_cap_ as *mut allocator<SubType>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
///
impl rt::Destroy for __Cr___split_buffer_03b59<ChunkSource_Chunk> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ChunkSource_Chunk>) {
        __Cr___split_buffer_03b59::<ChunkSource_Chunk>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Value>) {
        __Cr___split_buffer_03b59::<Value>::__Cr_dtor_9fd67(this)
    }
}

impl rt::Destroy for __split_buffer_AnyInvocable_fn_7b9a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_AnyInvocable_fn_7b9a) {
        __split_buffer_AnyInvocable_fn_7b9a::__Cr_dtor_1a7bb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const basic_string<i8>>) {
        __Cr___split_buffer_03b59::<*const basic_string<i8>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const MatcherDescriberInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const MatcherDescriberInterface>) {
        __Cr___split_buffer_03b59::<*const MatcherDescriberInterface>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const TestInfo> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const TestInfo>) {
        __Cr___split_buffer_03b59::<*const TestInfo>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const SnapshotSourceScopeData>) {
        __Cr___split_buffer_03b59::<*const SnapshotSourceScopeData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const HeapGraphEdge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const HeapGraphEdge>) {
        __Cr___split_buffer_03b59::<*const HeapGraphEdge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const Operator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const Operator>) {
        __Cr___split_buffer_03b59::<*const Operator>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const SubType>) {
        __Cr___split_buffer_03b59::<*const SubType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*const rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*const rt::c_void>) {
        __Cr___split_buffer_03b59::<*const rt::c_void>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Block>) {
        __Cr___split_buffer_03b59::<Block>::__Cr_dtor_9a07b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TestAllocationSampler_Allocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TestAllocationSampler_Allocation>) {
        __Cr___split_buffer_03b59::<TestAllocationSampler_Allocation>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_7d83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7d83) { __split_buffer_7d83::__Cr_dtor_82359(this) }
}

impl rt::Destroy for __split_buffer_e277 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e277) { __split_buffer_e277::__Cr_dtor_f6be6(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BasicMember_const_GCed_a77d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BasicMember_const_GCed_a77d>) {
        __Cr___split_buffer_03b59::<BasicMember_const_GCed_a77d>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_cea7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cea7) { __split_buffer_cea7::__Cr_dtor_51527(this) }
}

impl rt::Destroy for __split_buffer_8334 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8334) { __split_buffer_8334::__Cr_dtor_f4ee5(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BasicPersistent_GCed_240_StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BasicPersistent_GCed_240_StrongPersistentPolicy>) {
        __Cr___split_buffer_03b59::<BasicPersistent_GCed_240_StrongPersistentPolicy>::__Cr_dtor_51527(this)
    }
}

impl rt::Destroy for __split_buffer_5b4d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_5b4d) { __split_buffer_5b4d::__Cr_dtor_51527(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut HeapObjectHeader> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut HeapObjectHeader>) {
        __Cr___split_buffer_03b59::<*mut HeapObjectHeader>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<CopyableAny>) {
        __Cr___split_buffer_03b59::<CopyableAny>::__Cr_dtor_3bc71(this)
    }
}

impl rt::Destroy for __split_buffer_e7e6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e7e6) { __split_buffer_e7e6::__Cr_dtor_6b120(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DictionaryEntry<vector_i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DictionaryEntry<vector_i32>>) {
        __Cr___split_buffer_03b59::<DictionaryEntry<vector_i32>>::__Cr_dtor_3ba09(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>>) {
        __Cr___split_buffer_03b59::<DictionaryEntry<vector_JsType>>::__Cr_dtor_3ba09(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DictionaryEntry<vector_u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DictionaryEntry<vector_u16>>) {
        __Cr___split_buffer_03b59::<DictionaryEntry<vector_u16>>::__Cr_dtor_3ba09(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<ElementOfImplCorpusType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FilePathAndData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FilePathAndData>) {
        __Cr___split_buffer_03b59::<FilePathAndData>::__Cr_dtor_63a8b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut FuzzTest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut FuzzTest>) {
        __Cr___split_buffer_1b0b7::<*mut FuzzTest>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut FuzzTestFuzzerImpl_Input> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut FuzzTestFuzzerImpl_Input>) {
        __Cr___split_buffer_1b0b7::<*mut FuzzTestFuzzerImpl_Input>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input>) {
        __Cr___split_buffer_03b59::<FuzzTestFuzzerImpl_Input>::__Cr_dtor_90a27(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RegexpDFA_Edge> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RegexpDFA_Edge>) {
        __Cr___split_buffer_03b59::<RegexpDFA_Edge>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RegexpDFA_State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RegexpDFA_State>) {
        __Cr___split_buffer_03b59::<RegexpDFA_State>::__Cr_dtor_326b8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition>) {
        __Cr___split_buffer_03b59::<RegexpDFA_State_StateTransition>::__Cr_dtor_5b359(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ASTNode>) {
        __Cr___split_buffer_03b59::<*mut ASTNode>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ASTNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ASTNode>) {
        __Cr___split_buffer_03b59::<ASTNode>::__Cr_dtor_0fed2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<IRObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<IRObject>) {
        __Cr___split_buffer_03b59::<IRObject>::__Cr_dtor_dc3d5(this)
    }
}

impl rt::Destroy for __split_buffer_i32_1aae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i32_1aae) { __split_buffer_i32_1aae::__Cr_dtor_2429b(this) }
}

impl rt::Destroy for __split_buffer_i32_9647 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i32_9647) { __split_buffer_i32_9647::__Cr_dtor_9c740(this) }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut DFA_State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut DFA_State>) {
        __Cr___split_buffer_1b0b7::<*mut *mut DFA_State>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Frame> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Frame>) {
        __Cr___split_buffer_03b59::<Frame>::__Cr_dtor_940bb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut NFA_Thread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut NFA_Thread>) {
        __Cr___split_buffer_1b0b7::<*mut NFA_Thread>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Prefilter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Prefilter>) {
        __Cr___split_buffer_03b59::<*mut Prefilter>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PrefilterTree_Entry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PrefilterTree_Entry>) {
        __Cr___split_buffer_03b59::<PrefilterTree_Entry>::__Cr_dtor_1948f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Prog_Inst> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Prog_Inst>) {
        __Cr___split_buffer_03b59::<Prog_Inst>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut RE2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut RE2>) {
        __Cr___split_buffer_03b59::<*mut RE2>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Regexp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Regexp>) {
        __Cr___split_buffer_03b59::<*mut Regexp>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RuneRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RuneRange>) {
        __Cr___split_buffer_03b59::<RuneRange>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Splice> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Splice>) {
        __Cr___split_buffer_03b59::<Splice>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut WalkState<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut WalkState<bool>>) {
        __Cr___split_buffer_1b0b7::<*mut WalkState<bool>>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut WalkState<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut WalkState<i32>>) {
        __Cr___split_buffer_1b0b7::<*mut WalkState<i32>>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut WalkState<Frag>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut WalkState<Frag>>) {
        __Cr___split_buffer_1b0b7::<*mut WalkState<Frag>>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut WalkState<*mut Prefilter_Info>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut WalkState<*mut Prefilter_Info>>) {
        __Cr___split_buffer_1b0b7::<*mut WalkState<*mut Prefilter_Info>>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut WalkState<*mut Regexp>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut WalkState<*mut Regexp>>) {
        __Cr___split_buffer_1b0b7::<*mut WalkState<*mut Regexp>>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<i16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<i16>) {
        __Cr___split_buffer_03b59::<i16>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_array_i32_4_bb3b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_array_i32_4_bb3b) {
        __split_buffer_array_i32_4_bb3b::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_array_u8_16_a329 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_array_u8_16_a329) {
        __split_buffer_array_u8_16_a329::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_CopyableAny>) {
        __Cr___split_buffer_03b59::<list_CopyableAny>::__Cr_dtor_7e29c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<list_ElementOfImplCorpusType>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_i32>) {
        __Cr___split_buffer_03b59::<list_i32>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_tuple_i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_tuple_i8>) {
        __Cr___split_buffer_03b59::<list_tuple_i8>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_db77> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_db77>) {
        __Cr___split_buffer_03b59::<list_db77>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_tuple_ElementOfImplCorpusType_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_tuple_ElementOfImplCorpusType_u8>) {
        __Cr___split_buffer_03b59::<list_tuple_ElementOfImplCorpusType_u8>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_6dd3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_6dd3>) {
        __Cr___split_buffer_03b59::<list_6dd3>::__Cr_dtor_d3b71(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_tuple_string_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_tuple_string_CopyableAny>) {
        __Cr___split_buffer_03b59::<list_tuple_string_CopyableAny>::__Cr_dtor_4b86f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_ff33> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_ff33>) {
        __Cr___split_buffer_03b59::<list_ff33>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_98dd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_98dd>) {
        __Cr___split_buffer_03b59::<list_98dd>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_c7b7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_c7b7>) {
        __Cr___split_buffer_03b59::<list_c7b7>::__Cr_dtor_17fc2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_c801> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_c801>) {
        __Cr___split_buffer_03b59::<list_c801>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_tuple_u8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_tuple_u8_ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<list_tuple_u8_ElementOfImplCorpusType>::__Cr_dtor_00bdb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<list_24c3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<list_24c3>) {
        __Cr___split_buffer_03b59::<list_24c3>::__Cr_dtor_fb262(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<map_i32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<map_i32_i32>) {
        __Cr___split_buffer_03b59::<map_i32_i32>::__Cr_dtor_d7b05(this)
    }
}

impl rt::Destroy for __split_buffer_optional_ASTNode_dbb1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_optional_ASTNode_dbb1) {
        __split_buffer_optional_ASTNode_dbb1::__Cr_dtor_4bd6e(this)
    }
}

impl rt::Destroy for __split_buffer_c6b7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c6b7) { __split_buffer_c6b7::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __split_buffer_pair_f64_usize_4792 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_f64_usize_4792) {
        __split_buffer_pair_f64_usize_4792::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_span_const_u8_9d38> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_span_const_u8_9d38>) {
        __Cr___split_buffer_03b59::<pair_span_const_u8_9d38>::__Cr_dtor_aded5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_string_Regexp_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_string_Regexp_ptr>) {
        __Cr___split_buffer_03b59::<pair_string_Regexp_ptr>::__Cr_dtor_63f4f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_const_u32_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_const_u32_string>) {
        __Cr___split_buffer_03b59::<pair_const_u32_string>::__Cr_dtor_51eb3(this)
    }
}

impl rt::Destroy for __split_buffer_pair_usize_i32_0156 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_pair_usize_i32_0156) {
        __split_buffer_pair_usize_i32_0156::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __split_buffer_48de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_48de) { __split_buffer_48de::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<pair_fn_const_void_ptr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<pair_fn_const_void_ptr>) {
        __Cr___split_buffer_03b59::<pair_fn_const_void_ptr>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<shared_ptr<ExpectationBase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<shared_ptr<ExpectationBase>>) {
        __Cr___split_buffer_03b59::<shared_ptr<ExpectationBase>>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_32115> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_32115>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_32115>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_48e9b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_48e9b>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_48e9b>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4087> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4087>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_a4087>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ace03> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ace03>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_ace03>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e1c50> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e1c50>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e1c50>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e090a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e090a>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e090a>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_70141> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_70141>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_70141>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d1edd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d1edd>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_d1edd>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_dd7a5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_dd7a5>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_dd7a5>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_292c7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_292c7>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_292c7>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b1149> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b1149>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_b1149>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_58c94> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_58c94>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_58c94>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_47978> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_47978>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_47978>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4fb9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_a4fb9>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_a4fb9>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_8fbc1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_8fbc1>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_8fbc1>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_acf37> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_acf37>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_acf37>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e733f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_e733f>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_e733f>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_906d9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_906d9>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_906d9>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_36875> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_36875>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_36875>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ac99e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_ac99e>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_ac99e>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d00de> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_d00de>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_d00de>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_03b8b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_03b8b>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_03b8b>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_f29e3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_f29e3>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_f29e3>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_01db1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_01db1>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_01db1>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_26190> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_26190>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_26190>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_99cfa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_99cfa>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_99cfa>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_9a36f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_9a36f>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_9a36f>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_89a4d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_89a4d>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_89a4d>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_22a01> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_22a01>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_22a01>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b693c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_b693c>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_b693c>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_42626> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_42626>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_42626>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_4a05c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_4a05c>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_4a05c>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_012c5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_shared_ptr_TestInfo_012c5>) {
        __Cr___split_buffer_03b59::<__Cr_shared_ptr_TestInfo_012c5>::__Cr_dtor_f1385(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<bool>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<bool>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<i8>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<i8>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<f64>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<f64>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<f64>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_CopyableAny_7dda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_CopyableAny_7dda>) {
        __Cr___split_buffer_03b59::<tuple_CopyableAny_7dda>::__Cr_dtor_4443a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_CopyableAny_aefe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_CopyableAny_aefe>) {
        __Cr___split_buffer_03b59::<tuple_CopyableAny_aefe>::__Cr_dtor_3952c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny>) {
        __Cr___split_buffer_03b59::<tuple_CopyableAny_CopyableAny>::__Cr_dtor_5a399(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<CopyableAny>>::__Cr_dtor_781f2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_b38f> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_b38f>) {
        __Cr___split_buffer_03b59::<tuple_b38f>::__Cr_dtor_de07b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_1705> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_1705>) {
        __Cr___split_buffer_03b59::<tuple_1705>::__Cr_dtor_54d7c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_c20e> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_c20e>) {
        __Cr___split_buffer_03b59::<tuple_c20e>::__Cr_dtor_83539(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_5abf> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_5abf>) {
        __Cr___split_buffer_03b59::<tuple_5abf>::__Cr_dtor_5589d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_8723> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_8723>) {
        __Cr___split_buffer_03b59::<tuple_8723>::__Cr_dtor_06e05(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_59c5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_59c5>) {
        __Cr___split_buffer_03b59::<tuple_59c5>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_cefd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_cefd>) {
        __Cr___split_buffer_03b59::<tuple_cefd>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_225c> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_225c>) {
        __Cr___split_buffer_03b59::<tuple_225c>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_292b> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_292b>) {
        __Cr___split_buffer_03b59::<tuple_292b>::__Cr_dtor_ab349(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_ElementOfImplCorpusType_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_ElementOfImplCorpusType_u8>) {
        __Cr___split_buffer_03b59::<tuple_ElementOfImplCorpusType_u8>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<usize>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<usize>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny>) {
        __Cr___split_buffer_03b59::<tuple_ASTNode_CopyableAny_CopyableAny>::__Cr_dtor_22a73(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_i32_i32_tuple_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_i32_i32_tuple_i32>) {
        __Cr___split_buffer_03b59::<tuple_i32_i32_tuple_i32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool>) {
        __Cr___split_buffer_03b59::<tuple_i32_i32_vector_u8_bool>::__Cr_dtor_1cc38(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8>) {
        __Cr___split_buffer_03b59::<tuple_i32_i32_vector_u8>::__Cr_dtor_bba39(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<i32>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<i32>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_array_i32_4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_array_i32_4>) {
        __Cr___split_buffer_03b59::<tuple_array_i32_4>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_CopyableAny>>::__Cr_dtor_c8314(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_list_i32_list_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_list_i32_list_i32>) {
        __Cr___split_buffer_03b59::<tuple_list_i32_list_i32>::__Cr_dtor_f6e8b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_fff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_fff1>) {
        __Cr___split_buffer_03b59::<tuple_fff1>::__Cr_dtor_7331a(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>>::__Cr_dtor_f4bfa(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_4b37> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_4b37>) {
        __Cr___split_buffer_03b59::<tuple_4b37>::__Cr_dtor_11a14(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_7018> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_7018>) {
        __Cr___split_buffer_03b59::<tuple_7018>::__Cr_dtor_cc6a7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_c801>>::__Cr_dtor_4e8ec(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_5bd2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_5bd2>) {
        __Cr___split_buffer_03b59::<tuple_5bd2>::__Cr_dtor_c0010(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<list_24c3>>::__Cr_dtor_f6124(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_string_CopyableAny> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_string_CopyableAny>) {
        __Cr___split_buffer_03b59::<tuple_string_CopyableAny>::__Cr_dtor_84dc6(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_string_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_string_string>) {
        __Cr___split_buffer_03b59::<tuple_string_string>::__Cr_dtor_0b014(this)
    }
}

impl rt::Destroy for __split_buffer_tuple_string_6d62 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_tuple_string_6d62) {
        __split_buffer_tuple_string_6d62::__Cr_dtor_9bdd6(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_8356> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_8356>) {
        __Cr___split_buffer_03b59::<tuple_8356>::__Cr_dtor_c83e5(this)
    }
}

impl rt::Destroy for __split_buffer_21ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_21ff) { __split_buffer_21ff::__Cr_dtor_55c67(this) }
}

impl rt::Destroy for __split_buffer_9206 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9206) { __split_buffer_9206::__Cr_dtor_ac4b1(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<tuple_fff1>>::__Cr_dtor_405f1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_f893>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_f893>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<tuple_f893>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<variant_i8_ElementOfImplCorpusType>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_7caf> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_7caf>) {
        __Cr___split_buffer_03b59::<tuple_7caf>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_09ab>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_09ab>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<variant_09ab>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_d73d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_d73d>) {
        __Cr___split_buffer_03b59::<tuple_d73d>::__Cr_dtor_0966f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_f893> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_f893>) {
        __Cr___split_buffer_03b59::<tuple_f893>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<variant_ExitCodeT_SignalT>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_vector_i32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_vector_i32_i32>) {
        __Cr___split_buffer_03b59::<tuple_vector_i32_i32>::__Cr_dtor_d9ff8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<tuple_u8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<tuple_u8_ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<tuple_u8_ElementOfImplCorpusType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_tuple_39ed7<u32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_tuple_39ed7<u32>>) {
        __Cr___split_buffer_03b59::<__Cr_tuple_39ed7<u32>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase>) {
        __Cr___split_buffer_03b59::<unique_ptr_CustomSpaceBase>::__Cr_dtor_56848(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_u8_array> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_u8_array>) {
        __Cr___split_buffer_03b59::<unique_ptr_u8_array>::__Cr_dtor_27a2f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_u32>) {
        __Cr___split_buffer_03b59::<unique_ptr_u32>::__Cr_dtor_07d8d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_DeserializeThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_DeserializeThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_DeserializeThread>::__Cr_dtor_46b56(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_MergeThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_MergeThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_MergeThread>::__Cr_dtor_9e48c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_CachedData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_CachedData>) {
        __Cr___split_buffer_03b59::<unique_ptr_CachedData>::__Cr_dtor_0e0e8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ConsumeCodeCacheTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ConsumeCodeCacheTask>) {
        __Cr___split_buffer_03b59::<unique_ptr_ConsumeCodeCacheTask>::__Cr_dtor_64443(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_ConcurrentAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_ConcurrentAllocationThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_ConcurrentAllocationThread>::__Cr_dtor_5e289(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_IdentityMapOnClientThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_IdentityMapOnClientThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_IdentityMapOnClientThread>::__Cr_dtor_8f202(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_InfiniteLooperThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_InfiniteLooperThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_InfiniteLooperThread>::__Cr_dtor_196a1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_9903> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_9903>) {
        __Cr___split_buffer_03b59::<unique_ptr_9903>::__Cr_dtor_fb608(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SharedFixedArrayAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SharedFixedArrayAllocationThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_SharedFixedArrayAllocationThread>::__Cr_dtor_d904b(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_c5fa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_c5fa>) {
        __Cr___split_buffer_03b59::<unique_ptr_c5fa>::__Cr_dtor_ab2cb(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SharedMapSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SharedMapSpaceAllocationThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_SharedMapSpaceAllocationThread>::__Cr_dtor_413c2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_SharedOldSpaceAllocationThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_SharedOldSpaceAllocationThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_SharedOldSpaceAllocationThread>::__Cr_dtor_13179(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_6b6d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_6b6d>) {
        __Cr___split_buffer_03b59::<unique_ptr_6b6d>::__Cr_dtor_7820c(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_c1d7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_c1d7>) {
        __Cr___split_buffer_03b59::<unique_ptr_c1d7>::__Cr_dtor_40b71(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_b3bc> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_b3bc>) {
        __Cr___split_buffer_03b59::<unique_ptr_b3bc>::__Cr_dtor_bc61e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<unique_ptr_IsolateAllocatingThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<unique_ptr_IsolateAllocatingThread>) {
        __Cr___split_buffer_03b59::<unique_ptr_IsolateAllocatingThread>::__Cr_dtor_ce2b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_i8_ElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_i8_ElementOfImplCorpusType>) {
        __Cr___split_buffer_03b59::<variant_i8_ElementOfImplCorpusType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_CopyableAny_dc04> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_CopyableAny_dc04>) {
        __Cr___split_buffer_03b59::<variant_CopyableAny_dc04>::__Cr_dtor_c7a6e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_CopyableAny_f486> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_CopyableAny_f486>) {
        __Cr___split_buffer_03b59::<variant_CopyableAny_f486>::__Cr_dtor_db191(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_ede0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_ede0>) {
        __Cr___split_buffer_03b59::<variant_ede0>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_i32>) {
        __Cr___split_buffer_03b59::<variant_ElementOfImplCorpusType_i32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_d3fa> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_d3fa>) {
        __Cr___split_buffer_03b59::<variant_d3fa>::__Cr_dtor_183bf(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_e1d0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_e1d0>) {
        __Cr___split_buffer_03b59::<variant_e1d0>::__Cr_dtor_e7c97(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_ElementOfImplCorpusType_u32>) {
        __Cr___split_buffer_03b59::<variant_ElementOfImplCorpusType_u32>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_09ab> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_09ab>) {
        __Cr___split_buffer_03b59::<variant_09ab>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_00fe> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_00fe>) {
        __Cr___split_buffer_03b59::<variant_00fe>::__Cr_dtor_7b58d(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_37e9> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_37e9>) {
        __Cr___split_buffer_03b59::<variant_37e9>::__Cr_dtor_11d34(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_1f78> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_1f78>) {
        __Cr___split_buffer_03b59::<variant_1f78>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<variant_ExitCodeT_SignalT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<variant_ExitCodeT_SignalT>) {
        __Cr___split_buffer_03b59::<variant_ExitCodeT_SignalT>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<__Cr_vector_Edge_d92ad> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<__Cr_vector_Edge_d92ad>) {
        __Cr___split_buffer_03b59::<__Cr_vector_Edge_d92ad>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<vector_u16>) {
        __Cr___split_buffer_03b59::<vector_u16>::__Cr_dtor_625b7(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Matcher_i32_ref> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Matcher_i32_ref>) {
        __Cr___split_buffer_03b59::<Matcher_i32_ref>::__Cr_dtor_5a249::<*const i32>(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Matcher_f37d> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Matcher_f37d>) {
        __Cr___split_buffer_03b59::<Matcher_f37d>::__Cr_dtor_5a249::<*const pair<u32, i32>>(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Matcher_string_ref> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Matcher_string_ref>) {
        __Cr___split_buffer_03b59::<Matcher_string_ref>::__Cr_dtor_f4ac7(this)
    }
}

impl rt::Destroy for __split_buffer_Matcher_u8_ref_4f84 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Matcher_u8_ref_4f84) {
        __split_buffer_Matcher_u8_ref_4f84::__Cr_dtor_5a249::<*const u8>(this)
    }
}

impl rt::Destroy for __split_buffer_Matcher_u32_ref_1a64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Matcher_u32_ref_1a64) {
        __split_buffer_Matcher_u32_ref_1a64::__Cr_dtor_5a249::<*const u32>(this)
    }
}

impl rt::Destroy for __split_buffer_Matcher_u16_ref_0fb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Matcher_u16_ref_0fb9) {
        __split_buffer_Matcher_u16_ref_0fb9::__Cr_dtor_5a249::<*const u16>(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Matcher_TryAbortResult_ref> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Matcher_TryAbortResult_ref>) {
        __Cr___split_buffer_03b59::<Matcher_TryAbortResult_ref>::__Cr_dtor_5a249::<*const TryAbortResult>(this)
    }
}

impl rt::Destroy for __split_buffer_fe6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fe6c) {
        __split_buffer_fe6c::__Cr_dtor_5a249::<*const *mut BasicBlock>(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Matcher<*mut Node>>) {
        __Cr___split_buffer_03b59::<Matcher<*mut Node>>::__Cr_dtor_5a249::<*mut Node>(this)
    }
}

impl rt::Destroy for __split_buffer_b19e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b19e) { __split_buffer_b19e::__Cr_dtor_5a249::<*const *mut Node>(this) }
}

impl rt::Destroy for __split_buffer_2248 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2248) { __split_buffer_2248::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_e32f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e32f) { __split_buffer_e32f::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_4126 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4126) { __split_buffer_4126::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_1124 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1124) { __split_buffer_1124::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_9465 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9465) { __split_buffer_9465::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_19a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_19a6) { __split_buffer_19a6::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_542d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_542d) { __split_buffer_542d::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_3f36 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3f36) { __split_buffer_3f36::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_58e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_58e8) { __split_buffer_58e8::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_9666 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9666) { __split_buffer_9666::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_320a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_320a) { __split_buffer_320a::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_45cf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_45cf) { __split_buffer_45cf::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_4169 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_4169) { __split_buffer_4169::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_ba90 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ba90) { __split_buffer_ba90::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_7ca7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7ca7) { __split_buffer_7ca7::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_46fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_46fb) { __split_buffer_46fb::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_08cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_08cd) { __split_buffer_08cd::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_932d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_932d) { __split_buffer_932d::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_005b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_005b) { __split_buffer_005b::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_7d6a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7d6a) { __split_buffer_7d6a::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_6496 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6496) { __split_buffer_6496::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_2fc5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2fc5) { __split_buffer_2fc5::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_451a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_451a) { __split_buffer_451a::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_05e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_05e1) { __split_buffer_05e1::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_fc3a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fc3a) { __split_buffer_fc3a::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_09b4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_09b4) { __split_buffer_09b4::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_2795 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2795) { __split_buffer_2795::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_48a6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_48a6) { __split_buffer_48a6::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_bccc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_bccc) { __split_buffer_bccc::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_96a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_96a5) { __split_buffer_96a5::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_511d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_511d) { __split_buffer_511d::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_2a21 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_2a21) { __split_buffer_2a21::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __split_buffer_079c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_079c) { __split_buffer_079c::__Cr_dtor_3d097(this) }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ParameterizedTestSuiteInfoBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ParameterizedTestSuiteInfoBase>) {
        __Cr___split_buffer_03b59::<*mut ParameterizedTestSuiteInfoBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DriverActionSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DriverActionSpec>) {
        __Cr___split_buffer_03b59::<DriverActionSpec>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<EdgeSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<EdgeSpec>) {
        __Cr___split_buffer_03b59::<EdgeSpec>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SourceModuleSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SourceModuleSpec>) {
        __Cr___split_buffer_03b59::<SourceModuleSpec>::__Cr_dtor_6ea46(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<StmtSpec> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<StmtSpec>) {
        __Cr___split_buffer_03b59::<StmtSpec>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Global<crate::include::v8_script::Module>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Global<crate::include::v8_script::Module>>) {
        __Cr___split_buffer_03b59::<Global<crate::include::v8_script::Module>>::__Cr_dtor_79863(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Isolate>) {
        __Cr___split_buffer_03b59::<*mut Isolate>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Local<String_>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Local<String_>>) {
        __Cr___split_buffer_03b59::<Local<String_>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<TracedReference<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<TracedReference<Object>>) {
        __Cr___split_buffer_03b59::<TracedReference<Object>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Location> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Location>) {
        __Cr___split_buffer_03b59::<Location>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InnerPointerResolutionTest_ObjectRequest> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InnerPointerResolutionTest_ObjectRequest>) {
        __Cr___split_buffer_03b59::<InnerPointerResolutionTest_ObjectRequest>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SnapshotScopeId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SnapshotScopeId>) {
        __Cr___split_buffer_03b59::<SnapshotScopeId>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut SnapshotSourceScopeData>) {
        __Cr___split_buffer_03b59::<*mut SnapshotSourceScopeData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SnapshotSourceScopeData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SnapshotSourceScopeData>) {
        __Cr___split_buffer_03b59::<SnapshotSourceScopeData>::__Cr_dtor_d29b5(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TracedReferenceWrapper> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TracedReferenceWrapper>) {
        __Cr___split_buffer_03b59::<*mut TracedReferenceWrapper>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<VariableDefinition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<VariableDefinition>) {
        __Cr___split_buffer_03b59::<VariableDefinition>::__Cr_dtor_25dd9(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Collector_Chunk<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Collector_Chunk<i32>>) {
        __Cr___split_buffer_03b59::<Collector_Chunk<i32>>::__Cr_dtor_5ca1f(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<HeapNumber>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<HeapNumber>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DirectHandleUnchecked<JSObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DirectHandleUnchecked<JSObject>>) {
        __Cr___split_buffer_03b59::<DirectHandleUnchecked<JSObject>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FeedbackSlot> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FeedbackSlot>) {
        __Cr___split_buffer_03b59::<FeedbackSlot>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<FixedArray>>) {
        __Cr___split_buffer_03b59::<Handle<FixedArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<HeapNumber>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<HeapNumber>>) {
        __Cr___split_buffer_03b59::<Handle<HeapNumber>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<JSArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<JSArray>>) {
        __Cr___split_buffer_03b59::<Handle<JSArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<Map>>) {
        __Cr___split_buffer_03b59::<Handle<Map>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<crate::src::objects::string::String_>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<crate::src::objects::string::String_>>) {
        __Cr___split_buffer_03b59::<Handle<crate::src::objects::string::String_>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Handle<WasmExportedFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Handle<WasmExportedFunction>>) {
        __Cr___split_buffer_03b59::<Handle<WasmExportedFunction>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut ParkedThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut ParkedThread>) {
        __Cr___split_buffer_03b59::<*mut ParkedThread>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PositionTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PositionTableEntry>) {
        __Cr___split_buffer_03b59::<PositionTableEntry>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<PropertyDetails> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<PropertyDetails>) {
        __Cr___split_buffer_03b59::<PropertyDetails>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Register> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Register>) {
        __Cr___split_buffer_03b59::<Register>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut RunningThread> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut RunningThread>) {
        __Cr___split_buffer_03b59::<*mut RunningThread>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut Segment> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut Segment>) {
        __Cr___split_buffer_03b59::<*mut Segment>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SegmentedTableBase_SegmentBase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SegmentedTableBase_SegmentBase>) {
        __Cr___split_buffer_03b59::<SegmentedTableBase_SegmentBase>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<internal_Tagged_c3d49<FixedArray>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<internal_Tagged_c3d49<FixedArray>>) {
        __Cr___split_buffer_03b59::<internal_Tagged_c3d49<FixedArray>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmCodePointer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmCodePointer>) {
        __Cr___split_buffer_03b59::<WasmCodePointer>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<XMMRegister> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<XMMRegister>) {
        __Cr___split_buffer_03b59::<XMMRegister>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<AllocatedOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<AllocatedOperand>) {
        __Cr___split_buffer_03b59::<AllocatedOperand>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ConstantOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ConstantOperand>) {
        __Cr___split_buffer_03b59::<ConstantOperand>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FeedbackSource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FeedbackSource>) {
        __Cr___split_buffer_03b59::<FeedbackSource>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut FrameStateDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut FrameStateDescriptor>) {
        __Cr___split_buffer_1b0b7::<*mut *mut FrameStateDescriptor>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_1b0b7<*mut *mut Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_1b0b7<*mut *mut Instruction>) {
        __Cr___split_buffer_1b0b7::<*mut *mut Instruction>::__Cr_dtor_2dbef(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InstructionOperand> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InstructionOperand>) {
        __Cr___split_buffer_03b59::<InstructionOperand>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InstructionSequenceTest_BlockCompletion> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InstructionSequenceTest_BlockCompletion>) {
        __Cr___split_buffer_03b59::<InstructionSequenceTest_BlockCompletion>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<InstructionSequenceTest_LoopData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<InstructionSequenceTest_LoopData>) {
        __Cr___split_buffer_03b59::<InstructionSequenceTest_LoopData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<compiler_PersistentMap_7814f<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<compiler_PersistentMap_7814f<i32>>) {
        __Cr___split_buffer_03b59::<compiler_PersistentMap_7814f<i32>>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Type>) {
        __Cr___split_buffer_03b59::<Type>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut crate::src::compiler::turboshaft::graph::Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut crate::src::compiler::turboshaft::graph::Block>) {
        __Cr___split_buffer_03b59::<*mut crate::src::compiler::turboshaft::graph::Block>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<BytecodeRegisterOptimizerTest_RegisterTransfer> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<BytecodeRegisterOptimizerTest_RegisterTransfer>) {
        __Cr___split_buffer_03b59::<BytecodeRegisterOptimizerTest_RegisterTransfer>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<GoldenCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<GoldenCase>) {
        __Cr___split_buffer_03b59::<GoldenCase>::__Cr_dtor_c6eac(this)
    }
}

impl rt::Destroy for __split_buffer_StackEntry_097f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_StackEntry_097f) {
        __split_buffer_StackEntry_097f::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut crate::src::regexp::regexp_nodes::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut crate::src::regexp::regexp_nodes::Node>) {
        __Cr___split_buffer_03b59::<*mut crate::src::regexp::regexp_nodes::Node>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut InternalFieldData> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut InternalFieldData>) {
        __Cr___split_buffer_03b59::<*mut InternalFieldData>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut OneByteResource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut OneByteResource>) {
        __Cr___split_buffer_03b59::<*mut OneByteResource>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<*mut TwoByteResource> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<*mut TwoByteResource>) {
        __Cr___split_buffer_03b59::<*mut TwoByteResource>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<DebugSideTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<DebugSideTableEntry>) {
        __Cr___split_buffer_03b59::<DebugSideTableEntry>::__Cr_dtor_bfbb2(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FuzzBinopOp> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FuzzBinopOp>) {
        __Cr___split_buffer_03b59::<FuzzBinopOp>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<FieldType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<FieldType>) {
        __Cr___split_buffer_03b59::<FieldType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<Module> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<Module>) {
        __Cr___split_buffer_03b59::<Module>::__Cr_dtor_2d64e(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<RecursionGroup> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<RecursionGroup>) {
        __Cr___split_buffer_03b59::<RecursionGroup>::__Cr_dtor_e3de4(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<SubType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<SubType>) {
        __Cr___split_buffer_03b59::<SubType>::__Cr_dtor_dd6b8(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<ValType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<ValType>) {
        __Cr___split_buffer_03b59::<ValType>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmModuleCompiled> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmModuleCompiled>) {
        __Cr___split_buffer_03b59::<WasmModuleCompiled>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmModuleDecoded> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmModuleDecoded>) {
        __Cr___split_buffer_03b59::<WasmModuleDecoded>::__Cr_dtor_ac4b1(this)
    }
}

impl rt::Destroy for __Cr___split_buffer_03b59<WasmModuleInstantiated> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___split_buffer_03b59<WasmModuleInstantiated>) {
        __Cr___split_buffer_03b59::<WasmModuleInstantiated>::__Cr_dtor_ac4b1(this)
    }
}

impl __Cr___split_buffer_03b59<Value> {
    #[inline]
    pub unsafe fn __Cr_clear_2f2d7(this: *mut Self) {
        Self::__destruct_at_end_Value_ptr(
            this,
            __split_buffer_size_layout_1a1e::begin(this as *mut __split_buffer_size_layout_1a1e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Value_ptr(this: *mut Self, __new_last: *mut Value) {
        Self::__destruct_at_end_Value_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Value_ptr_0(
        this: *mut Self,
        __first: move_iterator<*mut Value>,
        __last: move_iterator<*mut Value>,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Value_ptr(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<Value>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Value_ptr(
        this: *mut Self,
        mut __first: move_iterator<*mut Value>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Value_cf02__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_1a1e::end(this as *mut __split_buffer_size_layout_1a1e),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<Value>>::construct_Value_Value_0(
                *__split_buffer_size_layout_1a1e::__get_allocator(this as *mut __split_buffer_size_layout_1a1e),
                tx.__pos_,
                move_iterator::<*mut Value>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut Value>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Value_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Value,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1a1e::end(this as *mut __split_buffer_size_layout_1a1e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Value>>::destroy_Value_0(
                *__split_buffer_size_layout_1a1e::__get_allocator(this as *mut __split_buffer_size_layout_1a1e),
                end,
            );
        }
        __split_buffer_size_layout_1a1e::__set_sentinel(this as *mut __split_buffer_size_layout_1a1e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9fd67(this: *mut Self) {
        Self::__Cr_clear_2f2d7(this);
        if !__split_buffer_size_layout_1a1e::__front_cap(this as *mut __split_buffer_size_layout_1a1e).is_null() {
            allocator_traits::<allocator<Value>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1a1e::__get_allocator(this as *mut __split_buffer_size_layout_1a1e),
                __split_buffer_size_layout_1a1e::__front_cap(this as *mut __split_buffer_size_layout_1a1e),
                __split_buffer_size_layout_1a1e::capacity(this as *const __split_buffer_size_layout_1a1e),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_Value(this: *mut Self, __args: *mut Value) {
        let mut end = __split_buffer_size_layout_1a1e::end(this as *mut __split_buffer_size_layout_1a1e);
        if __split_buffer_size_layout_1a1e::__back_spare(this as *const __split_buffer_size_layout_1a1e) == 0 {
            if __split_buffer_size_layout_1a1e::__front_spare(this as *const __split_buffer_size_layout_1a1e) > 0 {
                let mut d =
                    __split_buffer_size_layout_1a1e::__front_spare(this as *const __split_buffer_size_layout_1a1e)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Value_ptr_Value_ptr(
                    __split_buffer_size_layout_1a1e::begin(this as *mut __split_buffer_size_layout_1a1e),
                    end,
                    __split_buffer_size_layout_1a1e::begin(this as *mut __split_buffer_size_layout_1a1e)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_1a1e::__set_valid_range(
                    this as *mut __split_buffer_size_layout_1a1e,
                    __split_buffer_size_layout_1a1e::begin(this as *mut __split_buffer_size_layout_1a1e)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_1a1e::capacity(
                        this as *const __split_buffer_size_layout_1a1e,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_1a1e::__get_allocator(this as *mut __split_buffer_size_layout_1a1e),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_move_iterator_Value_ptr_0(
                    t,
                    move_iterator::<*mut Value>::new(__split_buffer_size_layout_1a1e::begin(
                        this as *mut __split_buffer_size_layout_1a1e,
                    )),
                    move_iterator::<*mut Value>::new(end),
                );
                __split_buffer_size_layout_1a1e::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_1a1e,
                    t as *mut __split_buffer_size_layout_1a1e,
                );
            }
        }
        allocator_traits::<allocator<Value>>::construct_Value_Value_0(
            *__split_buffer_size_layout_1a1e::__get_allocator(this as *mut __split_buffer_size_layout_1a1e),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1a1e::__set_sentinel(this as *mut __split_buffer_size_layout_1a1e, end);
    }
}

impl __split_buffer_AnyInvocable_fn_7b9a {
    #[inline]
    pub unsafe fn __Cr_clear_15e1d(this: *mut Self) {
        Self::__destruct_at_end_AnyInvocable_fn_ptr(
            this,
            __split_buffer_size_layout_859b::begin(this as *mut __split_buffer_size_layout_859b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_AnyInvocable_fn_ptr(
        this: *mut Self,
        __new_last: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
    ) {
        Self::__destruct_at_end_AnyInvocable_fn_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_AnyInvocable_fn_ptr_false_type(
        this: *mut Self,
        __new_last: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_859b::end(this as *mut __split_buffer_size_layout_859b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_AnyInvocable_fn>::destroy_AnyInvocable_fn_0(
                *__split_buffer_size_layout_859b::__get_allocator(this as *mut __split_buffer_size_layout_859b),
                end,
            );
        }
        __split_buffer_size_layout_859b::__set_sentinel(this as *mut __split_buffer_size_layout_859b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1a7bb(this: *mut Self) {
        Self::__Cr_clear_15e1d(this);
        if !__split_buffer_size_layout_859b::__front_cap(this as *mut __split_buffer_size_layout_859b).is_null() {
            allocator_traits::<allocator_AnyInvocable_fn>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_859b::__get_allocator(this as *mut __split_buffer_size_layout_859b),
                __split_buffer_size_layout_859b::__front_cap(this as *mut __split_buffer_size_layout_859b),
                __split_buffer_size_layout_859b::capacity(this as *const __split_buffer_size_layout_859b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Block> {
    #[inline]
    pub unsafe fn __Cr_clear_591f8(this: *mut Self) {
        Self::__destruct_at_end_Block_ptr(
            this,
            __split_buffer_size_layout_d011::begin(this as *mut __split_buffer_size_layout_d011),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Block_ptr(this: *mut Self, __new_last: *mut Block) {
        Self::__destruct_at_end_Block_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Block_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Block,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d011::end(this as *mut __split_buffer_size_layout_d011);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Block>>::destroy_Block_0(
                *__split_buffer_size_layout_d011::__get_allocator(this as *mut __split_buffer_size_layout_d011),
                end,
            );
        }
        __split_buffer_size_layout_d011::__set_sentinel(this as *mut __split_buffer_size_layout_d011, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9a07b(this: *mut Self) {
        Self::__Cr_clear_591f8(this);
        if !__split_buffer_size_layout_d011::__front_cap(this as *mut __split_buffer_size_layout_d011).is_null() {
            allocator_traits::<allocator<Block>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d011::__get_allocator(this as *mut __split_buffer_size_layout_d011),
                __split_buffer_size_layout_d011::__front_cap(this as *mut __split_buffer_size_layout_d011),
                __split_buffer_size_layout_d011::capacity(this as *const __split_buffer_size_layout_d011),
            );
        }
    }
}

impl __split_buffer_7d83 {
    #[inline]
    pub unsafe fn __Cr_clear_1c42e(this: *mut Self) {
        Self::__destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr(
            this,
            __split_buffer_size_layout_0e77::begin(this as *mut __split_buffer_size_layout_0e77),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        Self::__destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr_false_(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BasicCrossThreadPersistent_GCed_69a7_ptr_false_(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0e77::end(this as *mut __split_buffer_size_layout_0e77);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_375c>::destroy_2e84(
                *__split_buffer_size_layout_0e77::__get_allocator(this as *mut __split_buffer_size_layout_0e77),
                end,
            );
        }
        __split_buffer_size_layout_0e77::__set_sentinel(this as *mut __split_buffer_size_layout_0e77, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_82359(this: *mut Self) {
        Self::__Cr_clear_1c42e(this);
        if !__split_buffer_size_layout_0e77::__front_cap(this as *mut __split_buffer_size_layout_0e77).is_null() {
            allocator_traits::<allocator_375c>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0e77::__get_allocator(this as *mut __split_buffer_size_layout_0e77),
                __split_buffer_size_layout_0e77::__front_cap(this as *mut __split_buffer_size_layout_0e77),
                __split_buffer_size_layout_0e77::capacity(this as *const __split_buffer_size_layout_0e77),
            );
        }
    }
}

impl __split_buffer_e277 {
    #[inline]
    pub unsafe fn __Cr_clear_f8210(this: *mut Self) {
        Self::__destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr(
            this,
            __split_buffer_size_layout_7942::begin(this as *mut __split_buffer_size_layout_7942),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        Self::__destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr_false_(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_BasicCrossThreadPersistent_GCed_e4e9_ptr_false_(
        this: *mut Self,
        __new_last: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7942::end(this as *mut __split_buffer_size_layout_7942);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_3db1>::destroy_6d7d(
                *__split_buffer_size_layout_7942::__get_allocator(this as *mut __split_buffer_size_layout_7942),
                end,
            );
        }
        __split_buffer_size_layout_7942::__set_sentinel(this as *mut __split_buffer_size_layout_7942, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6be6(this: *mut Self) {
        Self::__Cr_clear_f8210(this);
        if !__split_buffer_size_layout_7942::__front_cap(this as *mut __split_buffer_size_layout_7942).is_null() {
            allocator_traits::<allocator_3db1>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7942::__get_allocator(this as *mut __split_buffer_size_layout_7942),
                __split_buffer_size_layout_7942::__front_cap(this as *mut __split_buffer_size_layout_7942),
                __split_buffer_size_layout_7942::capacity(this as *const __split_buffer_size_layout_7942),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_630ef(this: *mut Self) {
        Self::__destruct_at_end_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_833f::begin(this as *mut __split_buffer_size_layout_833f),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CopyableAny_ptr(this: *mut Self, __new_last: *mut CopyableAny) {
        Self::__destruct_at_end_CopyableAny_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_f0ba(
        this: *mut Self,
        mut __first: __wrap_iter<*const CopyableAny>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_CopyableAny_08cf__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_833f::end(this as *mut __split_buffer_size_layout_833f),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<CopyableAny>>::__Cr_construct_T_CopyableAny_ptr_CopyableAny_ref_361_4cfc7(
                *__split_buffer_size_layout_833f::__get_allocator(this as *mut __split_buffer_size_layout_833f),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const CopyableAny>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_833f::end(this as *mut __split_buffer_size_layout_833f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<CopyableAny>>::destroy_CopyableAny_ptr(
                *__split_buffer_size_layout_833f::__get_allocator(this as *mut __split_buffer_size_layout_833f),
                end,
            );
        }
        __split_buffer_size_layout_833f::__set_sentinel(this as *mut __split_buffer_size_layout_833f, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3bc71(this: *mut Self) {
        Self::__Cr_clear_630ef(this);
        if !__split_buffer_size_layout_833f::__front_cap(this as *mut __split_buffer_size_layout_833f).is_null() {
            allocator_traits::<allocator<CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_833f::__get_allocator(this as *mut __split_buffer_size_layout_833f),
                __split_buffer_size_layout_833f::__front_cap(this as *mut __split_buffer_size_layout_833f),
                __split_buffer_size_layout_833f::capacity(this as *const __split_buffer_size_layout_833f),
            );
        }
    }
}

impl __split_buffer_e7e6 {
    #[inline]
    pub unsafe fn __Cr_clear_bc718(this: *mut Self) {
        Self::__destruct_at_end_DictionaryEntry_string_ptr(
            this,
            __split_buffer_size_layout_150c::begin(this as *mut __split_buffer_size_layout_150c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DictionaryEntry_string_ptr(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<basic_string<i8>>,
    ) {
        Self::__destruct_at_end_DictionaryEntry_string_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_aee5(
        this: *mut Self,
        mut __first: __wrap_iter_const_DictionaryEntry_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_e7e6__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_150c::end(this as *mut __split_buffer_size_layout_150c),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_DictionaryEntry_string>::construct_b5e4(
                *__split_buffer_size_layout_150c::__get_allocator(this as *mut __split_buffer_size_layout_150c),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_const_DictionaryEntry_string_ptr::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DictionaryEntry_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DictionaryEntry<basic_string<i8>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_150c::end(this as *mut __split_buffer_size_layout_150c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_DictionaryEntry_string>::destroy_DictionaryEntry_string_0(
                *__split_buffer_size_layout_150c::__get_allocator(this as *mut __split_buffer_size_layout_150c),
                end,
            );
        }
        __split_buffer_size_layout_150c::__set_sentinel(this as *mut __split_buffer_size_layout_150c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6b120(this: *mut Self) {
        Self::__Cr_clear_bc718(this);
        if !__split_buffer_size_layout_150c::__front_cap(this as *mut __split_buffer_size_layout_150c).is_null() {
            allocator_traits::<allocator_DictionaryEntry_string>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_150c::__get_allocator(this as *mut __split_buffer_size_layout_150c),
                __split_buffer_size_layout_150c::__front_cap(this as *mut __split_buffer_size_layout_150c),
                __split_buffer_size_layout_150c::capacity(this as *const __split_buffer_size_layout_150c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<FilePathAndData> {
    #[inline]
    pub unsafe fn __Cr_clear_7932e(this: *mut Self) {
        Self::__destruct_at_end_FilePathAndData_ptr(
            this,
            __split_buffer_size_layout_59b6::begin(this as *mut __split_buffer_size_layout_59b6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_FilePathAndData_ptr(this: *mut Self, __new_last: *mut FilePathAndData) {
        Self::__destruct_at_end_FilePathAndData_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_FilePathAndData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut FilePathAndData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_59b6::end(this as *mut __split_buffer_size_layout_59b6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<FilePathAndData>>::destroy_FilePathAndData_0(
                *__split_buffer_size_layout_59b6::__get_allocator(this as *mut __split_buffer_size_layout_59b6),
                end,
            );
        }
        __split_buffer_size_layout_59b6::__set_sentinel(this as *mut __split_buffer_size_layout_59b6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63a8b(this: *mut Self) {
        Self::__Cr_clear_7932e(this);
        if !__split_buffer_size_layout_59b6::__front_cap(this as *mut __split_buffer_size_layout_59b6).is_null() {
            allocator_traits::<allocator<FilePathAndData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_59b6::__get_allocator(this as *mut __split_buffer_size_layout_59b6),
                __split_buffer_size_layout_59b6::__front_cap(this as *mut __split_buffer_size_layout_59b6),
                __split_buffer_size_layout_59b6::capacity(this as *const __split_buffer_size_layout_59b6),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<FuzzTestFuzzerImpl_Input> {
    #[inline]
    pub unsafe fn __Cr_clear_94389(this: *mut Self) {
        Self::__destruct_at_end_Input_ptr(
            this,
            __split_buffer_size_layout_8913::begin(this as *mut __split_buffer_size_layout_8913),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Input_ptr(this: *mut Self, __new_last: *mut FuzzTestFuzzerImpl_Input) {
        Self::__destruct_at_end_Input_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Input_ptr_false_type(
        this: *mut Self,
        __new_last: *mut FuzzTestFuzzerImpl_Input,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_8913::end(this as *mut __split_buffer_size_layout_8913);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::destroy_Input_0(
                *__split_buffer_size_layout_8913::__get_allocator(this as *mut __split_buffer_size_layout_8913),
                end,
            );
        }
        __split_buffer_size_layout_8913::__set_sentinel(this as *mut __split_buffer_size_layout_8913, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_90a27(this: *mut Self) {
        Self::__Cr_clear_94389(this);
        if !__split_buffer_size_layout_8913::__front_cap(this as *mut __split_buffer_size_layout_8913).is_null() {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_8913::__get_allocator(this as *mut __split_buffer_size_layout_8913),
                __split_buffer_size_layout_8913::__front_cap(this as *mut __split_buffer_size_layout_8913),
                __split_buffer_size_layout_8913::capacity(this as *const __split_buffer_size_layout_8913),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<RegexpDFA_State> {
    #[inline]
    pub unsafe fn __Cr_clear_e9146(this: *mut Self) {
        Self::__destruct_at_end_State_ptr(
            this,
            __split_buffer_size_layout_0b0b::begin(this as *mut __split_buffer_size_layout_0b0b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_State_ptr(this: *mut Self, __new_last: *mut RegexpDFA_State) {
        Self::__destruct_at_end_State_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_e7905(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_State_b0d2__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_0b0b::end(this as *mut __split_buffer_size_layout_0b0b),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<RegexpDFA_State>>::construct_State_0(
                *__split_buffer_size_layout_0b0b::__get_allocator(this as *mut __split_buffer_size_layout_0b0b),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_State_ptr_false_type(
        this: *mut Self,
        __new_last: *mut RegexpDFA_State,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0b0b::end(this as *mut __split_buffer_size_layout_0b0b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<RegexpDFA_State>>::destroy_State_0(
                *__split_buffer_size_layout_0b0b::__get_allocator(this as *mut __split_buffer_size_layout_0b0b),
                end,
            );
        }
        __split_buffer_size_layout_0b0b::__set_sentinel(this as *mut __split_buffer_size_layout_0b0b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_326b8(this: *mut Self) {
        Self::__Cr_clear_e9146(this);
        if !__split_buffer_size_layout_0b0b::__front_cap(this as *mut __split_buffer_size_layout_0b0b).is_null() {
            allocator_traits::<allocator<RegexpDFA_State>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0b0b::__get_allocator(this as *mut __split_buffer_size_layout_0b0b),
                __split_buffer_size_layout_0b0b::__front_cap(this as *mut __split_buffer_size_layout_0b0b),
                __split_buffer_size_layout_0b0b::capacity(this as *const __split_buffer_size_layout_0b0b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<RegexpDFA_State_StateTransition> {
    #[inline]
    pub unsafe fn __Cr_clear_3b1de(this: *mut Self) {
        Self::__destruct_at_end_StateTransition_ptr(
            this,
            __split_buffer_size_layout_e6d6::begin(this as *mut __split_buffer_size_layout_e6d6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_StateTransition_ptr(
        this: *mut Self,
        __new_last: *mut RegexpDFA_State_StateTransition,
    ) {
        Self::__destruct_at_end_StateTransition_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_StateTransition_ptr_false_type(
        this: *mut Self,
        __new_last: *mut RegexpDFA_State_StateTransition,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e6d6::end(this as *mut __split_buffer_size_layout_e6d6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::destroy_StateTransition_0(
                *__split_buffer_size_layout_e6d6::__get_allocator(this as *mut __split_buffer_size_layout_e6d6),
                end,
            );
        }
        __split_buffer_size_layout_e6d6::__set_sentinel(this as *mut __split_buffer_size_layout_e6d6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5b359(this: *mut Self) {
        Self::__Cr_clear_3b1de(this);
        if !__split_buffer_size_layout_e6d6::__front_cap(this as *mut __split_buffer_size_layout_e6d6).is_null() {
            allocator_traits::<allocator<RegexpDFA_State_StateTransition>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e6d6::__get_allocator(this as *mut __split_buffer_size_layout_e6d6),
                __split_buffer_size_layout_e6d6::__front_cap(this as *mut __split_buffer_size_layout_e6d6),
                __split_buffer_size_layout_e6d6::capacity(this as *const __split_buffer_size_layout_e6d6),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<ASTNode> {
    #[inline]
    pub unsafe fn __Cr_clear_4547d(this: *mut Self) {
        Self::__destruct_at_end_ASTNode_ptr(
            this,
            __split_buffer_size_layout_3a03::begin(this as *mut __split_buffer_size_layout_3a03),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ASTNode_ptr(this: *mut Self, __new_last: *mut ASTNode) {
        Self::__destruct_at_end_ASTNode_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ASTNode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut ASTNode,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3a03::end(this as *mut __split_buffer_size_layout_3a03);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<ASTNode>>::destroy_ASTNode_0(
                *__split_buffer_size_layout_3a03::__get_allocator(this as *mut __split_buffer_size_layout_3a03),
                end,
            );
        }
        __split_buffer_size_layout_3a03::__set_sentinel(this as *mut __split_buffer_size_layout_3a03, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0fed2(this: *mut Self) {
        Self::__Cr_clear_4547d(this);
        if !__split_buffer_size_layout_3a03::__front_cap(this as *mut __split_buffer_size_layout_3a03).is_null() {
            allocator_traits::<allocator<ASTNode>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3a03::__get_allocator(this as *mut __split_buffer_size_layout_3a03),
                __split_buffer_size_layout_3a03::__front_cap(this as *mut __split_buffer_size_layout_3a03),
                __split_buffer_size_layout_3a03::capacity(this as *const __split_buffer_size_layout_3a03),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<IRObject> {
    #[inline]
    pub unsafe fn __Cr_clear_71665(this: *mut Self) {
        Self::__destruct_at_end_IRObject_ptr(
            this,
            __split_buffer_size_layout_cb77::begin(this as *mut __split_buffer_size_layout_cb77),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_IRObject_ptr(this: *mut Self, __new_last: *mut IRObject) {
        Self::__destruct_at_end_IRObject_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_IRObject_ptr_false_type(
        this: *mut Self,
        __new_last: *mut IRObject,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cb77::end(this as *mut __split_buffer_size_layout_cb77);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<IRObject>>::destroy_IRObject_0(
                *__split_buffer_size_layout_cb77::__get_allocator(this as *mut __split_buffer_size_layout_cb77),
                end,
            );
        }
        __split_buffer_size_layout_cb77::__set_sentinel(this as *mut __split_buffer_size_layout_cb77, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dc3d5(this: *mut Self) {
        Self::__Cr_clear_71665(this);
        if !__split_buffer_size_layout_cb77::__front_cap(this as *mut __split_buffer_size_layout_cb77).is_null() {
            allocator_traits::<allocator<IRObject>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cb77::__get_allocator(this as *mut __split_buffer_size_layout_cb77),
                __split_buffer_size_layout_cb77::__front_cap(this as *mut __split_buffer_size_layout_cb77),
                __split_buffer_size_layout_cb77::capacity(this as *const __split_buffer_size_layout_cb77),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Frame> {
    #[inline]
    pub unsafe fn __Cr_clear_1ed3e(this: *mut Self) {
        Self::__destruct_at_end_Frame_ptr(
            this,
            __split_buffer_size_layout_7c22::begin(this as *mut __split_buffer_size_layout_7c22),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Frame_ptr(this: *mut Self, __new_last: *mut Frame) {
        Self::__destruct_at_end_Frame_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Frame_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Frame,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7c22::end(this as *mut __split_buffer_size_layout_7c22);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Frame>>::destroy_Frame_0(
                *__split_buffer_size_layout_7c22::__get_allocator(this as *mut __split_buffer_size_layout_7c22),
                end,
            );
        }
        __split_buffer_size_layout_7c22::__set_sentinel(this as *mut __split_buffer_size_layout_7c22, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_940bb(this: *mut Self) {
        Self::__Cr_clear_1ed3e(this);
        if !__split_buffer_size_layout_7c22::__front_cap(this as *mut __split_buffer_size_layout_7c22).is_null() {
            allocator_traits::<allocator<Frame>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7c22::__get_allocator(this as *mut __split_buffer_size_layout_7c22),
                __split_buffer_size_layout_7c22::__front_cap(this as *mut __split_buffer_size_layout_7c22),
                __split_buffer_size_layout_7c22::capacity(this as *const __split_buffer_size_layout_7c22),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<PrefilterTree_Entry> {
    #[inline]
    pub unsafe fn __Cr_clear_46b10(this: *mut Self) {
        Self::__Cr___destruct_at_end_Entry_ptr_f9a1c(
            this,
            __split_buffer_size_layout_ee0d::begin(this as *mut __split_buffer_size_layout_ee0d),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_f9a1c(this: *mut Self, __new_last: *mut PrefilterTree_Entry) {
        Self::__Cr___destruct_at_end_Entry_ptr_false_type_8b4a5(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_23271(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_Entry_ca08__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_ee0d::end(this as *mut __split_buffer_size_layout_ee0d),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<PrefilterTree_Entry>>::construct_Entry_0(
                *__split_buffer_size_layout_ee0d::__get_allocator(this as *mut __split_buffer_size_layout_ee0d),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_Entry_ptr_false_type_8b4a5(
        this: *mut Self,
        __new_last: *mut PrefilterTree_Entry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ee0d::end(this as *mut __split_buffer_size_layout_ee0d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_d2edb(*__split_buffer_size_layout_ee0d::__get_allocator(this as *mut __split_buffer_size_layout_ee0d), end);
        }
        __split_buffer_size_layout_ee0d::__set_sentinel(this as *mut __split_buffer_size_layout_ee0d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1948f(this: *mut Self) {
        Self::__Cr_clear_46b10(this);
        if !__split_buffer_size_layout_ee0d::__front_cap(this as *mut __split_buffer_size_layout_ee0d).is_null() {
            allocator_traits::<allocator<PrefilterTree_Entry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ee0d::__get_allocator(this as *mut __split_buffer_size_layout_ee0d),
                __split_buffer_size_layout_ee0d::__front_cap(this as *mut __split_buffer_size_layout_ee0d),
                __split_buffer_size_layout_ee0d::capacity(this as *const __split_buffer_size_layout_ee0d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<list_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_947c7(this: *mut Self) {
        Self::__destruct_at_end_list_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_37cc::begin(this as *mut __split_buffer_size_layout_37cc),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_CopyableAny_ptr(this: *mut Self, __new_last: *mut list_CopyableAny) {
        Self::__destruct_at_end_list_CopyableAny_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut list_CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_37cc::end(this as *mut __split_buffer_size_layout_37cc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list_CopyableAny>>::destroy_list_CopyableAny_0(
                *__split_buffer_size_layout_37cc::__get_allocator(this as *mut __split_buffer_size_layout_37cc),
                end,
            );
        }
        __split_buffer_size_layout_37cc::__set_sentinel(this as *mut __split_buffer_size_layout_37cc, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7e29c(this: *mut Self) {
        Self::__Cr_clear_947c7(this);
        if !__split_buffer_size_layout_37cc::__front_cap(this as *mut __split_buffer_size_layout_37cc).is_null() {
            allocator_traits::<allocator<list_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_37cc::__get_allocator(this as *mut __split_buffer_size_layout_37cc),
                __split_buffer_size_layout_37cc::__front_cap(this as *mut __split_buffer_size_layout_37cc),
                __split_buffer_size_layout_37cc::capacity(this as *const __split_buffer_size_layout_37cc),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<list_6dd3> {
    #[inline]
    pub unsafe fn __Cr_clear_d0ba7(this: *mut Self) {
        Self::__destruct_at_end_list_6dd3_ptr(
            this,
            __split_buffer_size_layout_1d76::begin(this as *mut __split_buffer_size_layout_1d76),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_6dd3_ptr(this: *mut Self, __new_last: *mut list_6dd3) {
        Self::__destruct_at_end_list_6dd3_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_6dd3_ptr_false_type(
        this: *mut Self,
        __new_last: *mut list_6dd3,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1d76::end(this as *mut __split_buffer_size_layout_1d76);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list_6dd3>>::destroy_0794(
                *__split_buffer_size_layout_1d76::__get_allocator(this as *mut __split_buffer_size_layout_1d76),
                end,
            );
        }
        __split_buffer_size_layout_1d76::__set_sentinel(this as *mut __split_buffer_size_layout_1d76, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d3b71(this: *mut Self) {
        Self::__Cr_clear_d0ba7(this);
        if !__split_buffer_size_layout_1d76::__front_cap(this as *mut __split_buffer_size_layout_1d76).is_null() {
            allocator_traits::<allocator<list_6dd3>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1d76::__get_allocator(this as *mut __split_buffer_size_layout_1d76),
                __split_buffer_size_layout_1d76::__front_cap(this as *mut __split_buffer_size_layout_1d76),
                __split_buffer_size_layout_1d76::capacity(this as *const __split_buffer_size_layout_1d76),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<list_tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_12af1(this: *mut Self) {
        Self::__destruct_at_end_list_tuple_string_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_5240::begin(this as *mut __split_buffer_size_layout_5240),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut list_tuple_string_CopyableAny,
    ) {
        Self::__destruct_at_end_list_tuple_string_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_tuple_string_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut list_tuple_string_CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5240::end(this as *mut __split_buffer_size_layout_5240);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::destroy_list_tuple_string_CopyableAny_0(
                *__split_buffer_size_layout_5240::__get_allocator(this as *mut __split_buffer_size_layout_5240),
                end,
            );
        }
        __split_buffer_size_layout_5240::__set_sentinel(this as *mut __split_buffer_size_layout_5240, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4b86f(this: *mut Self) {
        Self::__Cr_clear_12af1(this);
        if !__split_buffer_size_layout_5240::__front_cap(this as *mut __split_buffer_size_layout_5240).is_null() {
            allocator_traits::<allocator<list_tuple_string_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5240::__get_allocator(this as *mut __split_buffer_size_layout_5240),
                __split_buffer_size_layout_5240::__front_cap(this as *mut __split_buffer_size_layout_5240),
                __split_buffer_size_layout_5240::capacity(this as *const __split_buffer_size_layout_5240),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<list_c7b7> {
    #[inline]
    pub unsafe fn __Cr_clear_3a6b9(this: *mut Self) {
        Self::__destruct_at_end_list_c7b7_ptr(
            this,
            __split_buffer_size_layout_1e35::begin(this as *mut __split_buffer_size_layout_1e35),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_c7b7_ptr(this: *mut Self, __new_last: *mut list_c7b7) {
        Self::__destruct_at_end_list_c7b7_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_c7b7_ptr_false_type(
        this: *mut Self,
        __new_last: *mut list_c7b7,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1e35::end(this as *mut __split_buffer_size_layout_1e35);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list_c7b7>>::destroy_cb63(
                *__split_buffer_size_layout_1e35::__get_allocator(this as *mut __split_buffer_size_layout_1e35),
                end,
            );
        }
        __split_buffer_size_layout_1e35::__set_sentinel(this as *mut __split_buffer_size_layout_1e35, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_17fc2(this: *mut Self) {
        Self::__Cr_clear_3a6b9(this);
        if !__split_buffer_size_layout_1e35::__front_cap(this as *mut __split_buffer_size_layout_1e35).is_null() {
            allocator_traits::<allocator<list_c7b7>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1e35::__get_allocator(this as *mut __split_buffer_size_layout_1e35),
                __split_buffer_size_layout_1e35::__front_cap(this as *mut __split_buffer_size_layout_1e35),
                __split_buffer_size_layout_1e35::capacity(this as *const __split_buffer_size_layout_1e35),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<list_24c3> {
    #[inline]
    pub unsafe fn __Cr_clear_29f4b(this: *mut Self) {
        Self::__destruct_at_end_list_24c3_ptr(
            this,
            __split_buffer_size_layout_3c82::begin(this as *mut __split_buffer_size_layout_3c82),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_24c3_ptr(this: *mut Self, __new_last: *mut list_24c3) {
        Self::__destruct_at_end_list_24c3_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_list_24c3_ptr_false_type(
        this: *mut Self,
        __new_last: *mut list_24c3,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3c82::end(this as *mut __split_buffer_size_layout_3c82);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<list_24c3>>::destroy_e316(
                *__split_buffer_size_layout_3c82::__get_allocator(this as *mut __split_buffer_size_layout_3c82),
                end,
            );
        }
        __split_buffer_size_layout_3c82::__set_sentinel(this as *mut __split_buffer_size_layout_3c82, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fb262(this: *mut Self) {
        Self::__Cr_clear_29f4b(this);
        if !__split_buffer_size_layout_3c82::__front_cap(this as *mut __split_buffer_size_layout_3c82).is_null() {
            allocator_traits::<allocator<list_24c3>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3c82::__get_allocator(this as *mut __split_buffer_size_layout_3c82),
                __split_buffer_size_layout_3c82::__front_cap(this as *mut __split_buffer_size_layout_3c82),
                __split_buffer_size_layout_3c82::capacity(this as *const __split_buffer_size_layout_3c82),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<map_i32_i32> {
    #[inline]
    pub unsafe fn __Cr_clear_74660(this: *mut Self) {
        Self::__destruct_at_end_map_i32_i32_ptr(
            this,
            __split_buffer_size_layout_b6c5::begin(this as *mut __split_buffer_size_layout_b6c5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_map_i32_i32_ptr(this: *mut Self, __new_last: *mut map_i32_i32) {
        Self::__destruct_at_end_map_i32_i32_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_map_i32_i32_ptr_false_type(
        this: *mut Self,
        __new_last: *mut map_i32_i32,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b6c5::end(this as *mut __split_buffer_size_layout_b6c5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<map_i32_i32>>::destroy_map_i32_i32_0(
                *__split_buffer_size_layout_b6c5::__get_allocator(this as *mut __split_buffer_size_layout_b6c5),
                end,
            );
        }
        __split_buffer_size_layout_b6c5::__set_sentinel(this as *mut __split_buffer_size_layout_b6c5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d7b05(this: *mut Self) {
        Self::__Cr_clear_74660(this);
        if !__split_buffer_size_layout_b6c5::__front_cap(this as *mut __split_buffer_size_layout_b6c5).is_null() {
            allocator_traits::<allocator<map_i32_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b6c5::__get_allocator(this as *mut __split_buffer_size_layout_b6c5),
                __split_buffer_size_layout_b6c5::__front_cap(this as *mut __split_buffer_size_layout_b6c5),
                __split_buffer_size_layout_b6c5::capacity(this as *const __split_buffer_size_layout_b6c5),
            );
        }
    }
}

impl __split_buffer_optional_ASTNode_dbb1 {
    #[inline]
    pub unsafe fn __Cr_clear_8dc97(this: *mut Self) {
        Self::__destruct_at_end_optional_ASTNode_ptr(
            this,
            __split_buffer_size_layout_aec3::begin(this as *mut __split_buffer_size_layout_aec3),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_optional_ASTNode_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
    ) {
        Self::__destruct_at_end_optional_ASTNode_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_optional_ASTNode_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_optional_695cf<ASTNode, __optional_move_base_ASTNode_0>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_aec3::end(this as *mut __split_buffer_size_layout_aec3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_optional_ASTNode>::destroy_optional_ASTNode_0(
                *__split_buffer_size_layout_aec3::__get_allocator(this as *mut __split_buffer_size_layout_aec3),
                end,
            );
        }
        __split_buffer_size_layout_aec3::__set_sentinel(this as *mut __split_buffer_size_layout_aec3, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4bd6e(this: *mut Self) {
        Self::__Cr_clear_8dc97(this);
        if !__split_buffer_size_layout_aec3::__front_cap(this as *mut __split_buffer_size_layout_aec3).is_null() {
            allocator_traits::<allocator_optional_ASTNode>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_aec3::__get_allocator(this as *mut __split_buffer_size_layout_aec3),
                __split_buffer_size_layout_aec3::__front_cap(this as *mut __split_buffer_size_layout_aec3),
                __split_buffer_size_layout_aec3::capacity(this as *const __split_buffer_size_layout_aec3),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_span_const_u8_9d38> {
    #[inline]
    pub unsafe fn __Cr_clear_4b245(this: *mut Self) {
        Self::__destruct_at_end_pair_span_const_u8_9d38_ptr(
            this,
            __split_buffer_size_layout_0d63::begin(this as *mut __split_buffer_size_layout_0d63),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_span_const_u8_9d38_ptr(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_9d38,
    ) {
        Self::__destruct_at_end_pair_span_const_u8_9d38_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_span_const_u8_9d38_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_span_const_u8_9d38,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0d63::end(this as *mut __split_buffer_size_layout_0d63);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_span_const_u8_9d38>>::destroy_d9d3(
                *__split_buffer_size_layout_0d63::__get_allocator(this as *mut __split_buffer_size_layout_0d63),
                end,
            );
        }
        __split_buffer_size_layout_0d63::__set_sentinel(this as *mut __split_buffer_size_layout_0d63, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_aded5(this: *mut Self) {
        Self::__Cr_clear_4b245(this);
        if !__split_buffer_size_layout_0d63::__front_cap(this as *mut __split_buffer_size_layout_0d63).is_null() {
            allocator_traits::<allocator<pair_span_const_u8_9d38>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0d63::__get_allocator(this as *mut __split_buffer_size_layout_0d63),
                __split_buffer_size_layout_0d63::__front_cap(this as *mut __split_buffer_size_layout_0d63),
                __split_buffer_size_layout_0d63::capacity(this as *const __split_buffer_size_layout_0d63),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<pair_const_u32_string> {
    #[inline]
    pub unsafe fn __Cr_clear_7d151(this: *mut Self) {
        Self::__destruct_at_end_pair_u32_string_ptr(
            this,
            __split_buffer_size_layout_89d5::begin(this as *mut __split_buffer_size_layout_89d5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_u32_string_ptr(this: *mut Self, __new_last: *mut pair_const_u32_string) {
        Self::__destruct_at_end_pair_u32_string_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_pair_u32_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut pair_const_u32_string,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_89d5::end(this as *mut __split_buffer_size_layout_89d5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<pair_const_u32_string>>::__Cr_destroy_T_T_372_477a5::<u32>(
                *__split_buffer_size_layout_89d5::__get_allocator(this as *mut __split_buffer_size_layout_89d5),
                end,
            );
        }
        __split_buffer_size_layout_89d5::__set_sentinel(this as *mut __split_buffer_size_layout_89d5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_51eb3(this: *mut Self) {
        Self::__Cr_clear_7d151(this);
        if !__split_buffer_size_layout_89d5::__front_cap(this as *mut __split_buffer_size_layout_89d5).is_null() {
            allocator_traits::<allocator<pair_const_u32_string>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_89d5::__get_allocator(this as *mut __split_buffer_size_layout_89d5),
                __split_buffer_size_layout_89d5::__front_cap(this as *mut __split_buffer_size_layout_89d5),
                __split_buffer_size_layout_89d5::capacity(this as *const __split_buffer_size_layout_89d5),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_CopyableAny_7dda> {
    #[inline]
    pub unsafe fn __Cr_clear_ab042(this: *mut Self) {
        Self::__destruct_at_end_tuple_CopyableAny_7dda_ptr(
            this,
            __split_buffer_size_layout_5781::begin(this as *mut __split_buffer_size_layout_5781),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_7dda_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_7dda,
    ) {
        Self::__destruct_at_end_tuple_CopyableAny_7dda_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_7dda_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_7dda,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5781::end(this as *mut __split_buffer_size_layout_5781);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::destroy_6899(
                *__split_buffer_size_layout_5781::__get_allocator(this as *mut __split_buffer_size_layout_5781),
                end,
            );
        }
        __split_buffer_size_layout_5781::__set_sentinel(this as *mut __split_buffer_size_layout_5781, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4443a(this: *mut Self) {
        Self::__Cr_clear_ab042(this);
        if !__split_buffer_size_layout_5781::__front_cap(this as *mut __split_buffer_size_layout_5781).is_null() {
            allocator_traits::<allocator<tuple_CopyableAny_7dda>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5781::__get_allocator(this as *mut __split_buffer_size_layout_5781),
                __split_buffer_size_layout_5781::__front_cap(this as *mut __split_buffer_size_layout_5781),
                __split_buffer_size_layout_5781::capacity(this as *const __split_buffer_size_layout_5781),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_CopyableAny_aefe> {
    #[inline]
    pub unsafe fn __Cr_clear_7b7fc(this: *mut Self) {
        Self::__destruct_at_end_tuple_CopyableAny_aefe_ptr(
            this,
            __Cr___split_buffer_size_layout_4213_34213::begin(this as *mut __Cr___split_buffer_size_layout_4213_34213),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_aefe_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_aefe,
    ) {
        Self::__destruct_at_end_tuple_CopyableAny_aefe_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_aefe_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_aefe,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_4213_34213::end(this as *mut __Cr___split_buffer_size_layout_4213_34213);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::destroy_eb58(
                *__Cr___split_buffer_size_layout_4213_34213::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_4213_34213,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_4213_34213::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_4213_34213,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3952c(this: *mut Self) {
        Self::__Cr_clear_7b7fc(this);
        if !__Cr___split_buffer_size_layout_4213_34213::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_4213_34213,
        )
        .is_null()
        {
            allocator_traits::<allocator<tuple_CopyableAny_aefe>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_4213_34213::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_4213_34213,
                ),
                __Cr___split_buffer_size_layout_4213_34213::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_4213_34213,
                ),
                __Cr___split_buffer_size_layout_4213_34213::capacity(
                    this as *const __Cr___split_buffer_size_layout_4213_34213,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_44f9b(this: *mut Self) {
        Self::__destruct_at_end_tuple_CopyableAny_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_35f7::begin(this as *mut __split_buffer_size_layout_35f7),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_CopyableAny,
    ) {
        Self::__destruct_at_end_tuple_CopyableAny_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_CopyableAny_CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_35f7::end(this as *mut __split_buffer_size_layout_35f7);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::destroy_tuple_CopyableAny_CopyableAny_0(
                *__split_buffer_size_layout_35f7::__get_allocator(this as *mut __split_buffer_size_layout_35f7),
                end,
            );
        }
        __split_buffer_size_layout_35f7::__set_sentinel(this as *mut __split_buffer_size_layout_35f7, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5a399(this: *mut Self) {
        Self::__Cr_clear_44f9b(this);
        if !__split_buffer_size_layout_35f7::__front_cap(this as *mut __split_buffer_size_layout_35f7).is_null() {
            allocator_traits::<allocator<tuple_CopyableAny_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_35f7::__get_allocator(this as *mut __split_buffer_size_layout_35f7),
                __split_buffer_size_layout_35f7::__front_cap(this as *mut __split_buffer_size_layout_35f7),
                __split_buffer_size_layout_35f7::capacity(this as *const __split_buffer_size_layout_35f7),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_clear_e5c1e(this: *mut Self) {
        Self::__destruct_at_end_tuple_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_f8b9::begin(this as *mut __split_buffer_size_layout_f8b9),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<CopyableAny>,
    ) {
        Self::__destruct_at_end_tuple_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<CopyableAny>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_f8b9::end(this as *mut __split_buffer_size_layout_f8b9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_tuple_CopyableAny::destroy_tuple_CopyableAny_0(
                *__split_buffer_size_layout_f8b9::__get_allocator(this as *mut __split_buffer_size_layout_f8b9),
                end,
            );
        }
        __split_buffer_size_layout_f8b9::__set_sentinel(this as *mut __split_buffer_size_layout_f8b9, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_781f2(this: *mut Self) {
        Self::__Cr_clear_e5c1e(this);
        if !__split_buffer_size_layout_f8b9::__front_cap(this as *mut __split_buffer_size_layout_f8b9).is_null() {
            allocator_traits_allocator_tuple_CopyableAny::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_f8b9::__get_allocator(this as *mut __split_buffer_size_layout_f8b9),
                __split_buffer_size_layout_f8b9::__front_cap(this as *mut __split_buffer_size_layout_f8b9),
                __split_buffer_size_layout_f8b9::capacity(this as *const __split_buffer_size_layout_f8b9),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_b38f> {
    #[inline]
    pub unsafe fn __Cr_clear_4f5f6(this: *mut Self) {
        Self::__destruct_at_end_tuple_b38f_ptr(
            this,
            __split_buffer_size_layout_09b0::begin(this as *mut __split_buffer_size_layout_09b0),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_b38f_ptr(this: *mut Self, __new_last: *mut tuple_b38f) {
        Self::__destruct_at_end_tuple_b38f_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_b38f_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_b38f,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_09b0::end(this as *mut __split_buffer_size_layout_09b0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_b38f>>::destroy_d465(
                *__split_buffer_size_layout_09b0::__get_allocator(this as *mut __split_buffer_size_layout_09b0),
                end,
            );
        }
        __split_buffer_size_layout_09b0::__set_sentinel(this as *mut __split_buffer_size_layout_09b0, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_de07b(this: *mut Self) {
        Self::__Cr_clear_4f5f6(this);
        if !__split_buffer_size_layout_09b0::__front_cap(this as *mut __split_buffer_size_layout_09b0).is_null() {
            allocator_traits::<allocator<tuple_b38f>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_09b0::__get_allocator(this as *mut __split_buffer_size_layout_09b0),
                __split_buffer_size_layout_09b0::__front_cap(this as *mut __split_buffer_size_layout_09b0),
                __split_buffer_size_layout_09b0::capacity(this as *const __split_buffer_size_layout_09b0),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_1705> {
    #[inline]
    pub unsafe fn __Cr_clear_e19aa(this: *mut Self) {
        Self::__destruct_at_end_tuple_1705_ptr(
            this,
            __split_buffer_size_layout_19de::begin(this as *mut __split_buffer_size_layout_19de),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_1705_ptr(this: *mut Self, __new_last: *mut tuple_1705) {
        Self::__destruct_at_end_tuple_1705_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_1705_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_1705,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_19de::end(this as *mut __split_buffer_size_layout_19de);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_1705>>::destroy_1121(
                *__split_buffer_size_layout_19de::__get_allocator(this as *mut __split_buffer_size_layout_19de),
                end,
            );
        }
        __split_buffer_size_layout_19de::__set_sentinel(this as *mut __split_buffer_size_layout_19de, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_54d7c(this: *mut Self) {
        Self::__Cr_clear_e19aa(this);
        if !__split_buffer_size_layout_19de::__front_cap(this as *mut __split_buffer_size_layout_19de).is_null() {
            allocator_traits::<allocator<tuple_1705>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_19de::__get_allocator(this as *mut __split_buffer_size_layout_19de),
                __split_buffer_size_layout_19de::__front_cap(this as *mut __split_buffer_size_layout_19de),
                __split_buffer_size_layout_19de::capacity(this as *const __split_buffer_size_layout_19de),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_c20e> {
    #[inline]
    pub unsafe fn __Cr_clear_54f18(this: *mut Self) {
        Self::__destruct_at_end_tuple_c20e_ptr(
            this,
            __split_buffer_size_layout_c786::begin(this as *mut __split_buffer_size_layout_c786),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_c20e_ptr(this: *mut Self, __new_last: *mut tuple_c20e) {
        Self::__destruct_at_end_tuple_c20e_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_c20e_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_c20e,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c786::end(this as *mut __split_buffer_size_layout_c786);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_c20e>>::destroy_cda6(
                *__split_buffer_size_layout_c786::__get_allocator(this as *mut __split_buffer_size_layout_c786),
                end,
            );
        }
        __split_buffer_size_layout_c786::__set_sentinel(this as *mut __split_buffer_size_layout_c786, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_83539(this: *mut Self) {
        Self::__Cr_clear_54f18(this);
        if !__split_buffer_size_layout_c786::__front_cap(this as *mut __split_buffer_size_layout_c786).is_null() {
            allocator_traits::<allocator<tuple_c20e>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c786::__get_allocator(this as *mut __split_buffer_size_layout_c786),
                __split_buffer_size_layout_c786::__front_cap(this as *mut __split_buffer_size_layout_c786),
                __split_buffer_size_layout_c786::capacity(this as *const __split_buffer_size_layout_c786),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_5abf> {
    #[inline]
    pub unsafe fn __Cr_clear_1b523(this: *mut Self) {
        Self::__destruct_at_end_tuple_5abf_ptr(
            this,
            __split_buffer_size_layout_4496::begin(this as *mut __split_buffer_size_layout_4496),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_5abf_ptr(this: *mut Self, __new_last: *mut tuple_5abf) {
        Self::__destruct_at_end_tuple_5abf_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_5abf_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_5abf,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4496::end(this as *mut __split_buffer_size_layout_4496);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_5abf>>::destroy_5a77(
                *__split_buffer_size_layout_4496::__get_allocator(this as *mut __split_buffer_size_layout_4496),
                end,
            );
        }
        __split_buffer_size_layout_4496::__set_sentinel(this as *mut __split_buffer_size_layout_4496, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5589d(this: *mut Self) {
        Self::__Cr_clear_1b523(this);
        if !__split_buffer_size_layout_4496::__front_cap(this as *mut __split_buffer_size_layout_4496).is_null() {
            allocator_traits::<allocator<tuple_5abf>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4496::__get_allocator(this as *mut __split_buffer_size_layout_4496),
                __split_buffer_size_layout_4496::__front_cap(this as *mut __split_buffer_size_layout_4496),
                __split_buffer_size_layout_4496::capacity(this as *const __split_buffer_size_layout_4496),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_8723> {
    #[inline]
    pub unsafe fn __Cr_clear_69146(this: *mut Self) {
        Self::__destruct_at_end_tuple_8723_ptr(
            this,
            __split_buffer_size_layout_e71c::begin(this as *mut __split_buffer_size_layout_e71c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_8723_ptr(this: *mut Self, __new_last: *mut tuple_8723) {
        Self::__destruct_at_end_tuple_8723_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_8723_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_8723,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e71c::end(this as *mut __split_buffer_size_layout_e71c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_8723>>::destroy_fc4e(
                *__split_buffer_size_layout_e71c::__get_allocator(this as *mut __split_buffer_size_layout_e71c),
                end,
            );
        }
        __split_buffer_size_layout_e71c::__set_sentinel(this as *mut __split_buffer_size_layout_e71c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_06e05(this: *mut Self) {
        Self::__Cr_clear_69146(this);
        if !__split_buffer_size_layout_e71c::__front_cap(this as *mut __split_buffer_size_layout_e71c).is_null() {
            allocator_traits::<allocator<tuple_8723>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e71c::__get_allocator(this as *mut __split_buffer_size_layout_e71c),
                __split_buffer_size_layout_e71c::__front_cap(this as *mut __split_buffer_size_layout_e71c),
                __split_buffer_size_layout_e71c::capacity(this as *const __split_buffer_size_layout_e71c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_292b> {
    #[inline]
    pub unsafe fn __Cr_clear_97cf3(this: *mut Self) {
        Self::__destruct_at_end_tuple_292b_ptr(
            this,
            __split_buffer_size_layout_76c1::begin(this as *mut __split_buffer_size_layout_76c1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_292b_ptr(this: *mut Self, __new_last: *mut tuple_292b) {
        Self::__destruct_at_end_tuple_292b_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_292b_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_292b,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_76c1::end(this as *mut __split_buffer_size_layout_76c1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_292b>>::destroy_baa0(
                *__split_buffer_size_layout_76c1::__get_allocator(this as *mut __split_buffer_size_layout_76c1),
                end,
            );
        }
        __split_buffer_size_layout_76c1::__set_sentinel(this as *mut __split_buffer_size_layout_76c1, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab349(this: *mut Self) {
        Self::__Cr_clear_97cf3(this);
        if !__split_buffer_size_layout_76c1::__front_cap(this as *mut __split_buffer_size_layout_76c1).is_null() {
            allocator_traits::<allocator<tuple_292b>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_76c1::__get_allocator(this as *mut __split_buffer_size_layout_76c1),
                __split_buffer_size_layout_76c1::__front_cap(this as *mut __split_buffer_size_layout_76c1),
                __split_buffer_size_layout_76c1::capacity(this as *const __split_buffer_size_layout_76c1),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_ASTNode_CopyableAny_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_9c17d(this: *mut Self) {
        Self::__destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_7243::begin(this as *mut __split_buffer_size_layout_7243),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
    ) {
        Self::__destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr_false(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_ASTNode_CopyableAny_CopyableAny_ptr_false(
        this: *mut Self,
        __new_last: *mut tuple_ASTNode_CopyableAny_CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7243::end(this as *mut __split_buffer_size_layout_7243);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::destroy_a97c(
                *__split_buffer_size_layout_7243::__get_allocator(this as *mut __split_buffer_size_layout_7243),
                end,
            );
        }
        __split_buffer_size_layout_7243::__set_sentinel(this as *mut __split_buffer_size_layout_7243, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_22a73(this: *mut Self) {
        Self::__Cr_clear_9c17d(this);
        if !__split_buffer_size_layout_7243::__front_cap(this as *mut __split_buffer_size_layout_7243).is_null() {
            allocator_traits::<allocator<tuple_ASTNode_CopyableAny_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7243::__get_allocator(this as *mut __split_buffer_size_layout_7243),
                __split_buffer_size_layout_7243::__front_cap(this as *mut __split_buffer_size_layout_7243),
                __split_buffer_size_layout_7243::capacity(this as *const __split_buffer_size_layout_7243),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8_bool> {
    #[inline]
    pub unsafe fn __Cr_clear_0e677(this: *mut Self) {
        Self::__destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr(
            this,
            __split_buffer_size_layout_6aae::begin(this as *mut __split_buffer_size_layout_6aae),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8_bool,
    ) {
        Self::__destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_i32_i32_vector_u8_bool_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8_bool,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6aae::end(this as *mut __split_buffer_size_layout_6aae);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::destroy_tuple_i32_i32_vector_u8_bool_0(
                *__split_buffer_size_layout_6aae::__get_allocator(this as *mut __split_buffer_size_layout_6aae),
                end,
            );
        }
        __split_buffer_size_layout_6aae::__set_sentinel(this as *mut __split_buffer_size_layout_6aae, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1cc38(this: *mut Self) {
        Self::__Cr_clear_0e677(this);
        if !__split_buffer_size_layout_6aae::__front_cap(this as *mut __split_buffer_size_layout_6aae).is_null() {
            allocator_traits::<allocator<tuple_i32_i32_vector_u8_bool>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6aae::__get_allocator(this as *mut __split_buffer_size_layout_6aae),
                __split_buffer_size_layout_6aae::__front_cap(this as *mut __split_buffer_size_layout_6aae),
                __split_buffer_size_layout_6aae::capacity(this as *const __split_buffer_size_layout_6aae),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_i32_i32_vector_u8> {
    #[inline]
    pub unsafe fn __Cr_clear_0d367(this: *mut Self) {
        Self::__destruct_at_end_tuple_i32_i32_vector_u8_ptr(
            this,
            __split_buffer_size_layout_5212::begin(this as *mut __split_buffer_size_layout_5212),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_i32_i32_vector_u8_ptr(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8,
    ) {
        Self::__destruct_at_end_tuple_i32_i32_vector_u8_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_i32_i32_vector_u8_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_i32_i32_vector_u8,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5212::end(this as *mut __split_buffer_size_layout_5212);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::destroy_tuple_i32_i32_vector_u8_0(
                *__split_buffer_size_layout_5212::__get_allocator(this as *mut __split_buffer_size_layout_5212),
                end,
            );
        }
        __split_buffer_size_layout_5212::__set_sentinel(this as *mut __split_buffer_size_layout_5212, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bba39(this: *mut Self) {
        Self::__Cr_clear_0d367(this);
        if !__split_buffer_size_layout_5212::__front_cap(this as *mut __split_buffer_size_layout_5212).is_null() {
            allocator_traits::<allocator<tuple_i32_i32_vector_u8>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5212::__get_allocator(this as *mut __split_buffer_size_layout_5212),
                __split_buffer_size_layout_5212::__front_cap(this as *mut __split_buffer_size_layout_5212),
                __split_buffer_size_layout_5212::capacity(this as *const __split_buffer_size_layout_5212),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_clear_2c99d(this: *mut Self) {
        Self::__destruct_at_end_tuple_list_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_04d8::begin(this as *mut __split_buffer_size_layout_04d8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_CopyableAny>,
    ) {
        Self::__destruct_at_end_tuple_list_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_CopyableAny>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_04d8::end(this as *mut __split_buffer_size_layout_04d8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_tuple_list_CopyableAny::destroy_tuple_list_CopyableAny_0(
                *__split_buffer_size_layout_04d8::__get_allocator(this as *mut __split_buffer_size_layout_04d8),
                end,
            );
        }
        __split_buffer_size_layout_04d8::__set_sentinel(this as *mut __split_buffer_size_layout_04d8, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c8314(this: *mut Self) {
        Self::__Cr_clear_2c99d(this);
        if !__split_buffer_size_layout_04d8::__front_cap(this as *mut __split_buffer_size_layout_04d8).is_null() {
            allocator_traits_allocator_tuple_list_CopyableAny::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_04d8::__get_allocator(this as *mut __split_buffer_size_layout_04d8),
                __split_buffer_size_layout_04d8::__front_cap(this as *mut __split_buffer_size_layout_04d8),
                __split_buffer_size_layout_04d8::capacity(this as *const __split_buffer_size_layout_04d8),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_list_i32_list_i32> {
    #[inline]
    pub unsafe fn __Cr_clear_73449(this: *mut Self) {
        Self::__destruct_at_end_tuple_list_i32_list_i32_ptr(
            this,
            __split_buffer_size_layout_659c::begin(this as *mut __split_buffer_size_layout_659c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_i32_list_i32_ptr(
        this: *mut Self,
        __new_last: *mut tuple_list_i32_list_i32,
    ) {
        Self::__destruct_at_end_tuple_list_i32_list_i32_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_i32_list_i32_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_list_i32_list_i32,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_659c::end(this as *mut __split_buffer_size_layout_659c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::destroy_tuple_list_i32_list_i32_0(
                *__split_buffer_size_layout_659c::__get_allocator(this as *mut __split_buffer_size_layout_659c),
                end,
            );
        }
        __split_buffer_size_layout_659c::__set_sentinel(this as *mut __split_buffer_size_layout_659c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6e8b(this: *mut Self) {
        Self::__Cr_clear_73449(this);
        if !__split_buffer_size_layout_659c::__front_cap(this as *mut __split_buffer_size_layout_659c).is_null() {
            allocator_traits::<allocator<tuple_list_i32_list_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_659c::__get_allocator(this as *mut __split_buffer_size_layout_659c),
                __split_buffer_size_layout_659c::__front_cap(this as *mut __split_buffer_size_layout_659c),
                __split_buffer_size_layout_659c::capacity(this as *const __split_buffer_size_layout_659c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_fff1> {
    #[inline]
    pub unsafe fn __Cr_clear_29de1(this: *mut Self) {
        Self::__destruct_at_end_tuple_fff1_ptr(
            this,
            __split_buffer_size_layout_2beb::begin(this as *mut __split_buffer_size_layout_2beb),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_fff1_ptr(this: *mut Self, __new_last: *mut tuple_fff1) {
        Self::__destruct_at_end_tuple_fff1_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_fff1_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_fff1,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2beb::end(this as *mut __split_buffer_size_layout_2beb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_fff1>>::destroy_6918(
                *__split_buffer_size_layout_2beb::__get_allocator(this as *mut __split_buffer_size_layout_2beb),
                end,
            );
        }
        __split_buffer_size_layout_2beb::__set_sentinel(this as *mut __split_buffer_size_layout_2beb, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7331a(this: *mut Self) {
        Self::__Cr_clear_29de1(this);
        if !__split_buffer_size_layout_2beb::__front_cap(this as *mut __split_buffer_size_layout_2beb).is_null() {
            allocator_traits::<allocator<tuple_fff1>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2beb::__get_allocator(this as *mut __split_buffer_size_layout_2beb),
                __split_buffer_size_layout_2beb::__front_cap(this as *mut __split_buffer_size_layout_2beb),
                __split_buffer_size_layout_2beb::capacity(this as *const __split_buffer_size_layout_2beb),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_tuple_string_CopyableAny>> {
    #[inline]
    pub unsafe fn __Cr_clear_d556f(this: *mut Self) {
        Self::__destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_a643::begin(this as *mut __split_buffer_size_layout_a643),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
    ) {
        Self::__destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr_false_t(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_list_tuple_string_CopyableAny_ptr_false_t(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_tuple_string_CopyableAny>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a643::end(this as *mut __split_buffer_size_layout_a643);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_00ca::destroy_08da(
                *__split_buffer_size_layout_a643::__get_allocator(this as *mut __split_buffer_size_layout_a643),
                end,
            );
        }
        __split_buffer_size_layout_a643::__set_sentinel(this as *mut __split_buffer_size_layout_a643, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f4bfa(this: *mut Self) {
        Self::__Cr_clear_d556f(this);
        if !__split_buffer_size_layout_a643::__front_cap(this as *mut __split_buffer_size_layout_a643).is_null() {
            allocator_traits_00ca::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a643::__get_allocator(this as *mut __split_buffer_size_layout_a643),
                __split_buffer_size_layout_a643::__front_cap(this as *mut __split_buffer_size_layout_a643),
                __split_buffer_size_layout_a643::capacity(this as *const __split_buffer_size_layout_a643),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_4b37> {
    #[inline]
    pub unsafe fn __Cr_clear_03350(this: *mut Self) {
        Self::__destruct_at_end_tuple_4b37_ptr(
            this,
            __split_buffer_size_layout_6fe3::begin(this as *mut __split_buffer_size_layout_6fe3),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_4b37_ptr(this: *mut Self, __new_last: *mut tuple_4b37) {
        Self::__destruct_at_end_tuple_4b37_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_4b37_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_4b37,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6fe3::end(this as *mut __split_buffer_size_layout_6fe3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_4b37>>::destroy_ae6e(
                *__split_buffer_size_layout_6fe3::__get_allocator(this as *mut __split_buffer_size_layout_6fe3),
                end,
            );
        }
        __split_buffer_size_layout_6fe3::__set_sentinel(this as *mut __split_buffer_size_layout_6fe3, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_11a14(this: *mut Self) {
        Self::__Cr_clear_03350(this);
        if !__split_buffer_size_layout_6fe3::__front_cap(this as *mut __split_buffer_size_layout_6fe3).is_null() {
            allocator_traits::<allocator<tuple_4b37>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6fe3::__get_allocator(this as *mut __split_buffer_size_layout_6fe3),
                __split_buffer_size_layout_6fe3::__front_cap(this as *mut __split_buffer_size_layout_6fe3),
                __split_buffer_size_layout_6fe3::capacity(this as *const __split_buffer_size_layout_6fe3),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_7018> {
    #[inline]
    pub unsafe fn __Cr_clear_4ce32(this: *mut Self) {
        Self::__destruct_at_end_tuple_7018_ptr(
            this,
            __split_buffer_size_layout_04e4::begin(this as *mut __split_buffer_size_layout_04e4),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_7018_ptr(this: *mut Self, __new_last: *mut tuple_7018) {
        Self::__destruct_at_end_tuple_7018_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_7018_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_7018,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_04e4::end(this as *mut __split_buffer_size_layout_04e4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_7018>>::destroy_eb8f(
                *__split_buffer_size_layout_04e4::__get_allocator(this as *mut __split_buffer_size_layout_04e4),
                end,
            );
        }
        __split_buffer_size_layout_04e4::__set_sentinel(this as *mut __split_buffer_size_layout_04e4, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cc6a7(this: *mut Self) {
        Self::__Cr_clear_4ce32(this);
        if !__split_buffer_size_layout_04e4::__front_cap(this as *mut __split_buffer_size_layout_04e4).is_null() {
            allocator_traits::<allocator<tuple_7018>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_04e4::__get_allocator(this as *mut __split_buffer_size_layout_04e4),
                __split_buffer_size_layout_04e4::__front_cap(this as *mut __split_buffer_size_layout_04e4),
                __split_buffer_size_layout_04e4::capacity(this as *const __split_buffer_size_layout_04e4),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_c801>> {
    #[inline]
    pub unsafe fn __Cr_clear_c7f86(this: *mut Self) {
        Self::__destruct_at_end_tuple_a178_ptr(
            this,
            __split_buffer_size_layout_cf28::begin(this as *mut __split_buffer_size_layout_cf28),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_a178_ptr(this: *mut Self, __new_last: *mut __Cr_tuple_39ed7<list_c801>) {
        Self::__destruct_at_end_tuple_a178_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_a178_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_c801>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cf28::end(this as *mut __split_buffer_size_layout_cf28);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_b670::destroy_608e(
                *__split_buffer_size_layout_cf28::__get_allocator(this as *mut __split_buffer_size_layout_cf28),
                end,
            );
        }
        __split_buffer_size_layout_cf28::__set_sentinel(this as *mut __split_buffer_size_layout_cf28, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4e8ec(this: *mut Self) {
        Self::__Cr_clear_c7f86(this);
        if !__split_buffer_size_layout_cf28::__front_cap(this as *mut __split_buffer_size_layout_cf28).is_null() {
            allocator_traits_b670::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cf28::__get_allocator(this as *mut __split_buffer_size_layout_cf28),
                __split_buffer_size_layout_cf28::__front_cap(this as *mut __split_buffer_size_layout_cf28),
                __split_buffer_size_layout_cf28::capacity(this as *const __split_buffer_size_layout_cf28),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_5bd2> {
    #[inline]
    pub unsafe fn __Cr_clear_6d0cb(this: *mut Self) {
        Self::__destruct_at_end_tuple_5bd2_ptr(
            this,
            __split_buffer_size_layout_2271::begin(this as *mut __split_buffer_size_layout_2271),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_5bd2_ptr(this: *mut Self, __new_last: *mut tuple_5bd2) {
        Self::__destruct_at_end_tuple_5bd2_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_5bd2_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_5bd2,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2271::end(this as *mut __split_buffer_size_layout_2271);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_5bd2>>::destroy_tuple_5bd2_ptr(
                *__split_buffer_size_layout_2271::__get_allocator(this as *mut __split_buffer_size_layout_2271),
                end,
            );
        }
        __split_buffer_size_layout_2271::__set_sentinel(this as *mut __split_buffer_size_layout_2271, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c0010(this: *mut Self) {
        Self::__Cr_clear_6d0cb(this);
        if !__split_buffer_size_layout_2271::__front_cap(this as *mut __split_buffer_size_layout_2271).is_null() {
            allocator_traits::<allocator<tuple_5bd2>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2271::__get_allocator(this as *mut __split_buffer_size_layout_2271),
                __split_buffer_size_layout_2271::__front_cap(this as *mut __split_buffer_size_layout_2271),
                __split_buffer_size_layout_2271::capacity(this as *const __split_buffer_size_layout_2271),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<list_24c3>> {
    #[inline]
    pub unsafe fn __Cr_clear_7667e(this: *mut Self) {
        Self::__destruct_at_end_tuple_44cc_ptr(
            this,
            __split_buffer_size_layout_cc22::begin(this as *mut __split_buffer_size_layout_cc22),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_44cc_ptr(this: *mut Self, __new_last: *mut __Cr_tuple_39ed7<list_24c3>) {
        Self::__destruct_at_end_tuple_44cc_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_44cc_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<list_24c3>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cc22::end(this as *mut __split_buffer_size_layout_cc22);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_ff4b::destroy_d1df(
                *__split_buffer_size_layout_cc22::__get_allocator(this as *mut __split_buffer_size_layout_cc22),
                end,
            );
        }
        __split_buffer_size_layout_cc22::__set_sentinel(this as *mut __split_buffer_size_layout_cc22, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f6124(this: *mut Self) {
        Self::__Cr_clear_7667e(this);
        if !__split_buffer_size_layout_cc22::__front_cap(this as *mut __split_buffer_size_layout_cc22).is_null() {
            allocator_traits_ff4b::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cc22::__get_allocator(this as *mut __split_buffer_size_layout_cc22),
                __split_buffer_size_layout_cc22::__front_cap(this as *mut __split_buffer_size_layout_cc22),
                __split_buffer_size_layout_cc22::capacity(this as *const __split_buffer_size_layout_cc22),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_string_CopyableAny> {
    #[inline]
    pub unsafe fn __Cr_clear_b3d89(this: *mut Self) {
        Self::__destruct_at_end_tuple_string_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_e911::begin(this as *mut __split_buffer_size_layout_e911),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut tuple_string_CopyableAny,
    ) {
        Self::__destruct_at_end_tuple_string_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_string_CopyableAny,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_e911::end(this as *mut __split_buffer_size_layout_e911);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_string_CopyableAny>>::destroy_tuple_string_CopyableAny_ptr(
                *__split_buffer_size_layout_e911::__get_allocator(this as *mut __split_buffer_size_layout_e911),
                end,
            );
        }
        __split_buffer_size_layout_e911::__set_sentinel(this as *mut __split_buffer_size_layout_e911, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_84dc6(this: *mut Self) {
        Self::__Cr_clear_b3d89(this);
        if !__split_buffer_size_layout_e911::__front_cap(this as *mut __split_buffer_size_layout_e911).is_null() {
            allocator_traits::<allocator<tuple_string_CopyableAny>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_e911::__get_allocator(this as *mut __split_buffer_size_layout_e911),
                __split_buffer_size_layout_e911::__front_cap(this as *mut __split_buffer_size_layout_e911),
                __split_buffer_size_layout_e911::capacity(this as *const __split_buffer_size_layout_e911),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_string_string> {
    #[inline]
    pub unsafe fn __Cr_clear_eaf16(this: *mut Self) {
        Self::__destruct_at_end_tuple_string_string_ptr(
            this,
            __split_buffer_size_layout_52c6::begin(this as *mut __split_buffer_size_layout_52c6),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_string_ptr(this: *mut Self, __new_last: *mut tuple_string_string) {
        Self::__destruct_at_end_tuple_string_string_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_string_string,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_52c6::end(this as *mut __split_buffer_size_layout_52c6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_string_string>>::destroy_tuple_string_string_0(
                *__split_buffer_size_layout_52c6::__get_allocator(this as *mut __split_buffer_size_layout_52c6),
                end,
            );
        }
        __split_buffer_size_layout_52c6::__set_sentinel(this as *mut __split_buffer_size_layout_52c6, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0b014(this: *mut Self) {
        Self::__Cr_clear_eaf16(this);
        if !__split_buffer_size_layout_52c6::__front_cap(this as *mut __split_buffer_size_layout_52c6).is_null() {
            allocator_traits::<allocator<tuple_string_string>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_52c6::__get_allocator(this as *mut __split_buffer_size_layout_52c6),
                __split_buffer_size_layout_52c6::__front_cap(this as *mut __split_buffer_size_layout_52c6),
                __split_buffer_size_layout_52c6::capacity(this as *const __split_buffer_size_layout_52c6),
            );
        }
    }
}

impl __split_buffer_tuple_string_6d62 {
    #[inline]
    pub unsafe fn __Cr_clear_95bcc(this: *mut Self) {
        Self::__destruct_at_end_tuple_string_ptr(
            this,
            __split_buffer_size_layout_4a94::begin(this as *mut __split_buffer_size_layout_4a94),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<basic_string<i8>>,
    ) {
        Self::__destruct_at_end_tuple_string_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_string_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<basic_string<i8>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_4a94::end(this as *mut __split_buffer_size_layout_4a94);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_tuple_string>::destroy_tuple_string_0(
                *__split_buffer_size_layout_4a94::__get_allocator(this as *mut __split_buffer_size_layout_4a94),
                end,
            );
        }
        __split_buffer_size_layout_4a94::__set_sentinel(this as *mut __split_buffer_size_layout_4a94, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9bdd6(this: *mut Self) {
        Self::__Cr_clear_95bcc(this);
        if !__split_buffer_size_layout_4a94::__front_cap(this as *mut __split_buffer_size_layout_4a94).is_null() {
            allocator_traits::<allocator_tuple_string>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_4a94::__get_allocator(this as *mut __split_buffer_size_layout_4a94),
                __split_buffer_size_layout_4a94::__front_cap(this as *mut __split_buffer_size_layout_4a94),
                __split_buffer_size_layout_4a94::capacity(this as *const __split_buffer_size_layout_4a94),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_8356> {
    #[inline]
    pub unsafe fn __Cr_clear_0c9a6(this: *mut Self) {
        Self::__destruct_at_end_tuple_8356_ptr(
            this,
            __split_buffer_size_layout_43cb::begin(this as *mut __split_buffer_size_layout_43cb),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_8356_ptr(this: *mut Self, __new_last: *mut tuple_8356) {
        Self::__destruct_at_end_tuple_8356_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_8356_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_8356,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_43cb::end(this as *mut __split_buffer_size_layout_43cb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_8356>>::destroy_2fc3(
                *__split_buffer_size_layout_43cb::__get_allocator(this as *mut __split_buffer_size_layout_43cb),
                end,
            );
        }
        __split_buffer_size_layout_43cb::__set_sentinel(this as *mut __split_buffer_size_layout_43cb, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c83e5(this: *mut Self) {
        Self::__Cr_clear_0c9a6(this);
        if !__split_buffer_size_layout_43cb::__front_cap(this as *mut __split_buffer_size_layout_43cb).is_null() {
            allocator_traits::<allocator<tuple_8356>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_43cb::__get_allocator(this as *mut __split_buffer_size_layout_43cb),
                __split_buffer_size_layout_43cb::__front_cap(this as *mut __split_buffer_size_layout_43cb),
                __split_buffer_size_layout_43cb::capacity(this as *const __split_buffer_size_layout_43cb),
            );
        }
    }
}

impl __split_buffer_21ff {
    #[inline]
    pub unsafe fn __Cr_clear_72a1d(this: *mut Self) {
        Self::__destruct_at_end_tuple_tuple_CopyableAny_ptr(
            this,
            __split_buffer_size_layout_0d47::begin(this as *mut __split_buffer_size_layout_0d47),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_tuple_CopyableAny_ptr(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
    ) {
        Self::__destruct_at_end_tuple_tuple_CopyableAny_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_tuple_CopyableAny_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<__Cr_tuple_39ed7<CopyableAny>>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0d47::end(this as *mut __split_buffer_size_layout_0d47);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::destroy_tuple_tuple_CopyableAny_0(
                *__split_buffer_size_layout_0d47::__get_allocator(this as *mut __split_buffer_size_layout_0d47),
                end,
            );
        }
        __split_buffer_size_layout_0d47::__set_sentinel(this as *mut __split_buffer_size_layout_0d47, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_55c67(this: *mut Self) {
        Self::__Cr_clear_72a1d(this);
        if !__split_buffer_size_layout_0d47::__front_cap(this as *mut __split_buffer_size_layout_0d47).is_null() {
            allocator_traits::<allocator_tuple_tuple_CopyableAny>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0d47::__get_allocator(this as *mut __split_buffer_size_layout_0d47),
                __split_buffer_size_layout_0d47::__front_cap(this as *mut __split_buffer_size_layout_0d47),
                __split_buffer_size_layout_0d47::capacity(this as *const __split_buffer_size_layout_0d47),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<__Cr_tuple_39ed7<tuple_fff1>> {
    #[inline]
    pub unsafe fn __Cr_clear_0ad8c(this: *mut Self) {
        Self::__destruct_at_end_tuple_59d1_ptr(
            this,
            __split_buffer_size_layout_5663::begin(this as *mut __split_buffer_size_layout_5663),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_59d1_ptr(this: *mut Self, __new_last: *mut __Cr_tuple_39ed7<tuple_fff1>) {
        Self::__destruct_at_end_tuple_59d1_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_59d1_ptr_false_type(
        this: *mut Self,
        __new_last: *mut __Cr_tuple_39ed7<tuple_fff1>,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5663::end(this as *mut __split_buffer_size_layout_5663);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_f702::destroy_c83a(
                *__split_buffer_size_layout_5663::__get_allocator(this as *mut __split_buffer_size_layout_5663),
                end,
            );
        }
        __split_buffer_size_layout_5663::__set_sentinel(this as *mut __split_buffer_size_layout_5663, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_405f1(this: *mut Self) {
        Self::__Cr_clear_0ad8c(this);
        if !__split_buffer_size_layout_5663::__front_cap(this as *mut __split_buffer_size_layout_5663).is_null() {
            allocator_traits_f702::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5663::__get_allocator(this as *mut __split_buffer_size_layout_5663),
                __split_buffer_size_layout_5663::__front_cap(this as *mut __split_buffer_size_layout_5663),
                __split_buffer_size_layout_5663::capacity(this as *const __split_buffer_size_layout_5663),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_d73d> {
    #[inline]
    pub unsafe fn __Cr_clear_9b9c7(this: *mut Self) {
        Self::__destruct_at_end_tuple_d73d_ptr(
            this,
            __split_buffer_size_layout_fa19::begin(this as *mut __split_buffer_size_layout_fa19),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_d73d_ptr(this: *mut Self, __new_last: *mut tuple_d73d) {
        Self::__destruct_at_end_tuple_d73d_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_d73d_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_d73d,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_fa19::end(this as *mut __split_buffer_size_layout_fa19);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_d73d>>::destroy_tuple_d73d_ptr(
                *__split_buffer_size_layout_fa19::__get_allocator(this as *mut __split_buffer_size_layout_fa19),
                end,
            );
        }
        __split_buffer_size_layout_fa19::__set_sentinel(this as *mut __split_buffer_size_layout_fa19, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0966f(this: *mut Self) {
        Self::__Cr_clear_9b9c7(this);
        if !__split_buffer_size_layout_fa19::__front_cap(this as *mut __split_buffer_size_layout_fa19).is_null() {
            allocator_traits::<allocator<tuple_d73d>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_fa19::__get_allocator(this as *mut __split_buffer_size_layout_fa19),
                __split_buffer_size_layout_fa19::__front_cap(this as *mut __split_buffer_size_layout_fa19),
                __split_buffer_size_layout_fa19::capacity(this as *const __split_buffer_size_layout_fa19),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<tuple_vector_i32_i32> {
    #[inline]
    pub unsafe fn __Cr_clear_8cde1(this: *mut Self) {
        Self::__destruct_at_end_tuple_vector_i32_i32_ptr(
            this,
            __split_buffer_size_layout_c5dc::begin(this as *mut __split_buffer_size_layout_c5dc),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_vector_i32_i32_ptr(this: *mut Self, __new_last: *mut tuple_vector_i32_i32) {
        Self::__destruct_at_end_tuple_vector_i32_i32_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_tuple_vector_i32_i32_ptr_false_type(
        this: *mut Self,
        __new_last: *mut tuple_vector_i32_i32,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c5dc::end(this as *mut __split_buffer_size_layout_c5dc);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<tuple_vector_i32_i32>>::destroy_tuple_vector_i32_i32_0(
                *__split_buffer_size_layout_c5dc::__get_allocator(this as *mut __split_buffer_size_layout_c5dc),
                end,
            );
        }
        __split_buffer_size_layout_c5dc::__set_sentinel(this as *mut __split_buffer_size_layout_c5dc, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d9ff8(this: *mut Self) {
        Self::__Cr_clear_8cde1(this);
        if !__split_buffer_size_layout_c5dc::__front_cap(this as *mut __split_buffer_size_layout_c5dc).is_null() {
            allocator_traits::<allocator<tuple_vector_i32_i32>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c5dc::__get_allocator(this as *mut __split_buffer_size_layout_c5dc),
                __split_buffer_size_layout_c5dc::__front_cap(this as *mut __split_buffer_size_layout_c5dc),
                __split_buffer_size_layout_c5dc::capacity(this as *const __split_buffer_size_layout_c5dc),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CustomSpaceBase> {
    #[inline]
    pub unsafe fn __Cr_clear_b2b87(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CustomSpaceBase_ptr(
            this,
            __Cr___split_buffer_size_layout_7ae8_d7ae8::begin(this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CustomSpaceBase_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_CustomSpaceBase,
    ) {
        Self::__destruct_at_end_unique_ptr_CustomSpaceBase_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CustomSpaceBase_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CustomSpaceBase,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_7ae8_d7ae8::end(this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::destroy_unique_ptr_CustomSpaceBase_0(
                *__Cr___split_buffer_size_layout_7ae8_d7ae8::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_7ae8_d7ae8::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_56848(this: *mut Self) {
        Self::__Cr_clear_b2b87(this);
        if !__Cr___split_buffer_size_layout_7ae8_d7ae8::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
        )
        .is_null()
        {
            allocator_traits::<allocator<unique_ptr_CustomSpaceBase>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_7ae8_d7ae8::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
                ),
                __Cr___split_buffer_size_layout_7ae8_d7ae8::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_7ae8_d7ae8,
                ),
                __Cr___split_buffer_size_layout_7ae8_d7ae8::capacity(
                    this as *const __Cr___split_buffer_size_layout_7ae8_d7ae8,
                ),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_DeserializeThread> {
    #[inline]
    pub unsafe fn __Cr_clear_1fbe8(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_DeserializeThread_ptr(
            this,
            __split_buffer_size_layout_3161::begin(this as *mut __split_buffer_size_layout_3161),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_DeserializeThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_DeserializeThread,
    ) {
        Self::__destruct_at_end_unique_ptr_DeserializeThread_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_DeserializeThread_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_DeserializeThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_3161::end(this as *mut __split_buffer_size_layout_3161);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_DeserializeThread>>::destroy_unique_ptr_DeserializeThread_0(
                *__split_buffer_size_layout_3161::__get_allocator(this as *mut __split_buffer_size_layout_3161),
                end,
            );
        }
        __split_buffer_size_layout_3161::__set_sentinel(this as *mut __split_buffer_size_layout_3161, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_46b56(this: *mut Self) {
        Self::__Cr_clear_1fbe8(this);
        if !__split_buffer_size_layout_3161::__front_cap(this as *mut __split_buffer_size_layout_3161).is_null() {
            allocator_traits::<allocator<unique_ptr_DeserializeThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_3161::__get_allocator(this as *mut __split_buffer_size_layout_3161),
                __split_buffer_size_layout_3161::__front_cap(this as *mut __split_buffer_size_layout_3161),
                __split_buffer_size_layout_3161::capacity(this as *const __split_buffer_size_layout_3161),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_MergeThread> {
    #[inline]
    pub unsafe fn __Cr_clear_f5c38(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_MergeThread_ptr(
            this,
            __split_buffer_size_layout_ef52::begin(this as *mut __split_buffer_size_layout_ef52),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_MergeThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_MergeThread,
    ) {
        Self::__destruct_at_end_unique_ptr_MergeThread_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_MergeThread_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_MergeThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_ef52::end(this as *mut __split_buffer_size_layout_ef52);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_MergeThread>>::destroy_unique_ptr_MergeThread_0(
                *__split_buffer_size_layout_ef52::__get_allocator(this as *mut __split_buffer_size_layout_ef52),
                end,
            );
        }
        __split_buffer_size_layout_ef52::__set_sentinel(this as *mut __split_buffer_size_layout_ef52, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9e48c(this: *mut Self) {
        Self::__Cr_clear_f5c38(this);
        if !__split_buffer_size_layout_ef52::__front_cap(this as *mut __split_buffer_size_layout_ef52).is_null() {
            allocator_traits::<allocator<unique_ptr_MergeThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_ef52::__get_allocator(this as *mut __split_buffer_size_layout_ef52),
                __split_buffer_size_layout_ef52::__front_cap(this as *mut __split_buffer_size_layout_ef52),
                __split_buffer_size_layout_ef52::capacity(this as *const __split_buffer_size_layout_ef52),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_CachedData> {
    #[inline]
    pub unsafe fn __Cr_clear_03cd6(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_CachedData_ptr(
            this,
            __split_buffer_size_layout_2103::begin(this as *mut __split_buffer_size_layout_2103),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CachedData_ptr(this: *mut Self, __new_last: *mut unique_ptr_CachedData) {
        Self::__destruct_at_end_unique_ptr_CachedData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_CachedData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_CachedData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2103::end(this as *mut __split_buffer_size_layout_2103);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_CachedData>>::destroy_unique_ptr_CachedData_0(
                *__split_buffer_size_layout_2103::__get_allocator(this as *mut __split_buffer_size_layout_2103),
                end,
            );
        }
        __split_buffer_size_layout_2103::__set_sentinel(this as *mut __split_buffer_size_layout_2103, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0e0e8(this: *mut Self) {
        Self::__Cr_clear_03cd6(this);
        if !__split_buffer_size_layout_2103::__front_cap(this as *mut __split_buffer_size_layout_2103).is_null() {
            allocator_traits::<allocator<unique_ptr_CachedData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2103::__get_allocator(this as *mut __split_buffer_size_layout_2103),
                __split_buffer_size_layout_2103::__front_cap(this as *mut __split_buffer_size_layout_2103),
                __split_buffer_size_layout_2103::capacity(this as *const __split_buffer_size_layout_2103),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ConsumeCodeCacheTask> {
    #[inline]
    pub unsafe fn __Cr_clear_76af4(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr(
            this,
            __split_buffer_size_layout_b780::begin(this as *mut __split_buffer_size_layout_b780),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConsumeCodeCacheTask,
    ) {
        Self::__destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ConsumeCodeCacheTask_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConsumeCodeCacheTask,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_b780::end(this as *mut __split_buffer_size_layout_b780);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ConsumeCodeCacheTask>>::destroy_0a4e(
                *__split_buffer_size_layout_b780::__get_allocator(this as *mut __split_buffer_size_layout_b780),
                end,
            );
        }
        __split_buffer_size_layout_b780::__set_sentinel(this as *mut __split_buffer_size_layout_b780, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_64443(this: *mut Self) {
        Self::__Cr_clear_76af4(this);
        if !__split_buffer_size_layout_b780::__front_cap(this as *mut __split_buffer_size_layout_b780).is_null() {
            allocator_traits::<allocator<unique_ptr_ConsumeCodeCacheTask>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_b780::__get_allocator(this as *mut __split_buffer_size_layout_b780),
                __split_buffer_size_layout_b780::__front_cap(this as *mut __split_buffer_size_layout_b780),
                __split_buffer_size_layout_b780::capacity(this as *const __split_buffer_size_layout_b780),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_ConcurrentAllocationThread> {
    #[inline]
    pub unsafe fn __Cr_clear_839eb(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr(
            this,
            __split_buffer_size_layout_6f53::begin(this as *mut __split_buffer_size_layout_6f53),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConcurrentAllocationThread,
    ) {
        Self::__destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr_false(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_ConcurrentAllocationThread_ptr_false(
        this: *mut Self,
        __new_last: *mut unique_ptr_ConcurrentAllocationThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6f53::end(this as *mut __split_buffer_size_layout_6f53);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_ConcurrentAllocationThread>>::destroy_cacc(
                *__split_buffer_size_layout_6f53::__get_allocator(this as *mut __split_buffer_size_layout_6f53),
                end,
            );
        }
        __split_buffer_size_layout_6f53::__set_sentinel(this as *mut __split_buffer_size_layout_6f53, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5e289(this: *mut Self) {
        Self::__Cr_clear_839eb(this);
        if !__split_buffer_size_layout_6f53::__front_cap(this as *mut __split_buffer_size_layout_6f53).is_null() {
            allocator_traits::<allocator<unique_ptr_ConcurrentAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6f53::__get_allocator(this as *mut __split_buffer_size_layout_6f53),
                __split_buffer_size_layout_6f53::__front_cap(this as *mut __split_buffer_size_layout_6f53),
                __split_buffer_size_layout_6f53::capacity(this as *const __split_buffer_size_layout_6f53),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_IdentityMapOnClientThread> {
    #[inline]
    pub unsafe fn __Cr_clear_f7f74(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr(
            this,
            __split_buffer_size_layout_28ac::begin(this as *mut __split_buffer_size_layout_28ac),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_IdentityMapOnClientThread,
    ) {
        Self::__destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr_false_(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_IdentityMapOnClientThread_ptr_false_(
        this: *mut Self,
        __new_last: *mut unique_ptr_IdentityMapOnClientThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_28ac::end(this as *mut __split_buffer_size_layout_28ac);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_IdentityMapOnClientThread>>::destroy_f2c2(
                *__split_buffer_size_layout_28ac::__get_allocator(this as *mut __split_buffer_size_layout_28ac),
                end,
            );
        }
        __split_buffer_size_layout_28ac::__set_sentinel(this as *mut __split_buffer_size_layout_28ac, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8f202(this: *mut Self) {
        Self::__Cr_clear_f7f74(this);
        if !__split_buffer_size_layout_28ac::__front_cap(this as *mut __split_buffer_size_layout_28ac).is_null() {
            allocator_traits::<allocator<unique_ptr_IdentityMapOnClientThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_28ac::__get_allocator(this as *mut __split_buffer_size_layout_28ac),
                __split_buffer_size_layout_28ac::__front_cap(this as *mut __split_buffer_size_layout_28ac),
                __split_buffer_size_layout_28ac::capacity(this as *const __split_buffer_size_layout_28ac),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_InfiniteLooperThread> {
    #[inline]
    pub unsafe fn __Cr_clear_cea07(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_InfiniteLooperThread_ptr(
            this,
            __split_buffer_size_layout_7065::begin(this as *mut __split_buffer_size_layout_7065),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InfiniteLooperThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InfiniteLooperThread,
    ) {
        Self::__destruct_at_end_unique_ptr_InfiniteLooperThread_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_InfiniteLooperThread_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_InfiniteLooperThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7065::end(this as *mut __split_buffer_size_layout_7065);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_InfiniteLooperThread>>::destroy_6f99(
                *__split_buffer_size_layout_7065::__get_allocator(this as *mut __split_buffer_size_layout_7065),
                end,
            );
        }
        __split_buffer_size_layout_7065::__set_sentinel(this as *mut __split_buffer_size_layout_7065, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_196a1(this: *mut Self) {
        Self::__Cr_clear_cea07(this);
        if !__split_buffer_size_layout_7065::__front_cap(this as *mut __split_buffer_size_layout_7065).is_null() {
            allocator_traits::<allocator<unique_ptr_InfiniteLooperThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7065::__get_allocator(this as *mut __split_buffer_size_layout_7065),
                __split_buffer_size_layout_7065::__front_cap(this as *mut __split_buffer_size_layout_7065),
                __split_buffer_size_layout_7065::capacity(this as *const __split_buffer_size_layout_7065),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_9903> {
    #[inline]
    pub unsafe fn __Cr_clear_2c22a(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_9903_ptr(
            this,
            __split_buffer_size_layout_d1de::begin(this as *mut __split_buffer_size_layout_d1de),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_9903_ptr(this: *mut Self, __new_last: *mut unique_ptr_9903) {
        Self::__destruct_at_end_unique_ptr_9903_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_9903_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_9903,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d1de::end(this as *mut __split_buffer_size_layout_d1de);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_9903>>::destroy_760a(
                *__split_buffer_size_layout_d1de::__get_allocator(this as *mut __split_buffer_size_layout_d1de),
                end,
            );
        }
        __split_buffer_size_layout_d1de::__set_sentinel(this as *mut __split_buffer_size_layout_d1de, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fb608(this: *mut Self) {
        Self::__Cr_clear_2c22a(this);
        if !__split_buffer_size_layout_d1de::__front_cap(this as *mut __split_buffer_size_layout_d1de).is_null() {
            allocator_traits::<allocator<unique_ptr_9903>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d1de::__get_allocator(this as *mut __split_buffer_size_layout_d1de),
                __split_buffer_size_layout_d1de::__front_cap(this as *mut __split_buffer_size_layout_d1de),
                __split_buffer_size_layout_d1de::capacity(this as *const __split_buffer_size_layout_d1de),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SharedFixedArrayAllocationThread> {
    #[inline]
    pub unsafe fn __Cr_clear_8fed8(this: *mut Self) {
        Self::__Cr___destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr_f3be6(
            this,
            __split_buffer_size_layout_a7af::begin(this as *mut __split_buffer_size_layout_a7af),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr_f3be6(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedFixedArrayAllocationThread,
    ) {
        Self::__Cr___destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr_e50cc(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_unique_ptr_SharedFixedArrayAllocationThread_ptr_e50cc(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedFixedArrayAllocationThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_a7af::end(this as *mut __split_buffer_size_layout_a7af);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedFixedArrayAllocationThread>>::destroy_5a9e(
                *__split_buffer_size_layout_a7af::__get_allocator(this as *mut __split_buffer_size_layout_a7af),
                end,
            );
        }
        __split_buffer_size_layout_a7af::__set_sentinel(this as *mut __split_buffer_size_layout_a7af, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d904b(this: *mut Self) {
        Self::__Cr_clear_8fed8(this);
        if !__split_buffer_size_layout_a7af::__front_cap(this as *mut __split_buffer_size_layout_a7af).is_null() {
            allocator_traits::<allocator<unique_ptr_SharedFixedArrayAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_a7af::__get_allocator(this as *mut __split_buffer_size_layout_a7af),
                __split_buffer_size_layout_a7af::__front_cap(this as *mut __split_buffer_size_layout_a7af),
                __split_buffer_size_layout_a7af::capacity(this as *const __split_buffer_size_layout_a7af),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_c5fa> {
    #[inline]
    pub unsafe fn __Cr_clear_3e4a5(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_c5fa_ptr(
            this,
            __split_buffer_size_layout_38be::begin(this as *mut __split_buffer_size_layout_38be),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_c5fa_ptr(this: *mut Self, __new_last: *mut unique_ptr_c5fa) {
        Self::__destruct_at_end_unique_ptr_c5fa_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_c5fa_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_c5fa,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_38be::end(this as *mut __split_buffer_size_layout_38be);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_c5fa>>::destroy_a25b(
                *__split_buffer_size_layout_38be::__get_allocator(this as *mut __split_buffer_size_layout_38be),
                end,
            );
        }
        __split_buffer_size_layout_38be::__set_sentinel(this as *mut __split_buffer_size_layout_38be, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab2cb(this: *mut Self) {
        Self::__Cr_clear_3e4a5(this);
        if !__split_buffer_size_layout_38be::__front_cap(this as *mut __split_buffer_size_layout_38be).is_null() {
            allocator_traits::<allocator<unique_ptr_c5fa>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_38be::__get_allocator(this as *mut __split_buffer_size_layout_38be),
                __split_buffer_size_layout_38be::__front_cap(this as *mut __split_buffer_size_layout_38be),
                __split_buffer_size_layout_38be::capacity(this as *const __split_buffer_size_layout_38be),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SharedMapSpaceAllocationThread> {
    #[inline]
    pub unsafe fn __Cr_clear_c7c0e(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr(
            this,
            __split_buffer_size_layout_2d4d::begin(this as *mut __split_buffer_size_layout_2d4d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedMapSpaceAllocationThread,
    ) {
        Self::__destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr_f(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SharedMapSpaceAllocationThread_ptr_f(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedMapSpaceAllocationThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2d4d::end(this as *mut __split_buffer_size_layout_2d4d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedMapSpaceAllocationThread>>::destroy_1e00(
                *__split_buffer_size_layout_2d4d::__get_allocator(this as *mut __split_buffer_size_layout_2d4d),
                end,
            );
        }
        __split_buffer_size_layout_2d4d::__set_sentinel(this as *mut __split_buffer_size_layout_2d4d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_413c2(this: *mut Self) {
        Self::__Cr_clear_c7c0e(this);
        if !__split_buffer_size_layout_2d4d::__front_cap(this as *mut __split_buffer_size_layout_2d4d).is_null() {
            allocator_traits::<allocator<unique_ptr_SharedMapSpaceAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2d4d::__get_allocator(this as *mut __split_buffer_size_layout_2d4d),
                __split_buffer_size_layout_2d4d::__front_cap(this as *mut __split_buffer_size_layout_2d4d),
                __split_buffer_size_layout_2d4d::capacity(this as *const __split_buffer_size_layout_2d4d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_SharedOldSpaceAllocationThread> {
    #[inline]
    pub unsafe fn __Cr_clear_42c0c(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr(
            this,
            __split_buffer_size_layout_9215::begin(this as *mut __split_buffer_size_layout_9215),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedOldSpaceAllocationThread,
    ) {
        Self::__destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr_f(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_SharedOldSpaceAllocationThread_ptr_f(
        this: *mut Self,
        __new_last: *mut unique_ptr_SharedOldSpaceAllocationThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9215::end(this as *mut __split_buffer_size_layout_9215);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_SharedOldSpaceAllocationThread>>::destroy_4d8c(
                *__split_buffer_size_layout_9215::__get_allocator(this as *mut __split_buffer_size_layout_9215),
                end,
            );
        }
        __split_buffer_size_layout_9215::__set_sentinel(this as *mut __split_buffer_size_layout_9215, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_13179(this: *mut Self) {
        Self::__Cr_clear_42c0c(this);
        if !__split_buffer_size_layout_9215::__front_cap(this as *mut __split_buffer_size_layout_9215).is_null() {
            allocator_traits::<allocator<unique_ptr_SharedOldSpaceAllocationThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9215::__get_allocator(this as *mut __split_buffer_size_layout_9215),
                __split_buffer_size_layout_9215::__front_cap(this as *mut __split_buffer_size_layout_9215),
                __split_buffer_size_layout_9215::capacity(this as *const __split_buffer_size_layout_9215),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_6b6d> {
    #[inline]
    pub unsafe fn __Cr_clear_4fa76(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_6b6d_ptr(
            this,
            __split_buffer_size_layout_5bb4::begin(this as *mut __split_buffer_size_layout_5bb4),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_6b6d_ptr(this: *mut Self, __new_last: *mut unique_ptr_6b6d) {
        Self::__destruct_at_end_unique_ptr_6b6d_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_6b6d_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_6b6d,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_5bb4::end(this as *mut __split_buffer_size_layout_5bb4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_6b6d>>::destroy_99c6(
                *__split_buffer_size_layout_5bb4::__get_allocator(this as *mut __split_buffer_size_layout_5bb4),
                end,
            );
        }
        __split_buffer_size_layout_5bb4::__set_sentinel(this as *mut __split_buffer_size_layout_5bb4, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7820c(this: *mut Self) {
        Self::__Cr_clear_4fa76(this);
        if !__split_buffer_size_layout_5bb4::__front_cap(this as *mut __split_buffer_size_layout_5bb4).is_null() {
            allocator_traits::<allocator<unique_ptr_6b6d>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_5bb4::__get_allocator(this as *mut __split_buffer_size_layout_5bb4),
                __split_buffer_size_layout_5bb4::__front_cap(this as *mut __split_buffer_size_layout_5bb4),
                __split_buffer_size_layout_5bb4::capacity(this as *const __split_buffer_size_layout_5bb4),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_c1d7> {
    #[inline]
    pub unsafe fn __Cr_clear_7e2d6(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_c1d7_ptr(
            this,
            __split_buffer_size_layout_2e64::begin(this as *mut __split_buffer_size_layout_2e64),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_c1d7_ptr(this: *mut Self, __new_last: *mut unique_ptr_c1d7) {
        Self::__destruct_at_end_unique_ptr_c1d7_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_c1d7_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_c1d7,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_2e64::end(this as *mut __split_buffer_size_layout_2e64);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_c1d7>>::destroy_3405(
                *__split_buffer_size_layout_2e64::__get_allocator(this as *mut __split_buffer_size_layout_2e64),
                end,
            );
        }
        __split_buffer_size_layout_2e64::__set_sentinel(this as *mut __split_buffer_size_layout_2e64, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_40b71(this: *mut Self) {
        Self::__Cr_clear_7e2d6(this);
        if !__split_buffer_size_layout_2e64::__front_cap(this as *mut __split_buffer_size_layout_2e64).is_null() {
            allocator_traits::<allocator<unique_ptr_c1d7>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_2e64::__get_allocator(this as *mut __split_buffer_size_layout_2e64),
                __split_buffer_size_layout_2e64::__front_cap(this as *mut __split_buffer_size_layout_2e64),
                __split_buffer_size_layout_2e64::capacity(this as *const __split_buffer_size_layout_2e64),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_b3bc> {
    #[inline]
    pub unsafe fn __Cr_clear_81176(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_b3bc_ptr(
            this,
            __split_buffer_size_layout_9b9d::begin(this as *mut __split_buffer_size_layout_9b9d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_b3bc_ptr(this: *mut Self, __new_last: *mut unique_ptr_b3bc) {
        Self::__destruct_at_end_unique_ptr_b3bc_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_b3bc_ptr_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_b3bc,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_9b9d::end(this as *mut __split_buffer_size_layout_9b9d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_b3bc>>::destroy_4872(
                *__split_buffer_size_layout_9b9d::__get_allocator(this as *mut __split_buffer_size_layout_9b9d),
                end,
            );
        }
        __split_buffer_size_layout_9b9d::__set_sentinel(this as *mut __split_buffer_size_layout_9b9d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bc61e(this: *mut Self) {
        Self::__Cr_clear_81176(this);
        if !__split_buffer_size_layout_9b9d::__front_cap(this as *mut __split_buffer_size_layout_9b9d).is_null() {
            allocator_traits::<allocator<unique_ptr_b3bc>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_9b9d::__get_allocator(this as *mut __split_buffer_size_layout_9b9d),
                __split_buffer_size_layout_9b9d::__front_cap(this as *mut __split_buffer_size_layout_9b9d),
                __split_buffer_size_layout_9b9d::capacity(this as *const __split_buffer_size_layout_9b9d),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<unique_ptr_IsolateAllocatingThread> {
    #[inline]
    pub unsafe fn __Cr_clear_91c53(this: *mut Self) {
        Self::__destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr(
            this,
            __split_buffer_size_layout_7afe::begin(this as *mut __split_buffer_size_layout_7afe),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_IsolateAllocatingThread,
    ) {
        Self::__destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr_false_ty(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_unique_ptr_IsolateAllocatingThread_ptr_false_ty(
        this: *mut Self,
        __new_last: *mut unique_ptr_IsolateAllocatingThread,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7afe::end(this as *mut __split_buffer_size_layout_7afe);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<unique_ptr_IsolateAllocatingThread>>::destroy_108a(
                *__split_buffer_size_layout_7afe::__get_allocator(this as *mut __split_buffer_size_layout_7afe),
                end,
            );
        }
        __split_buffer_size_layout_7afe::__set_sentinel(this as *mut __split_buffer_size_layout_7afe, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ce2b1(this: *mut Self) {
        Self::__Cr_clear_91c53(this);
        if !__split_buffer_size_layout_7afe::__front_cap(this as *mut __split_buffer_size_layout_7afe).is_null() {
            allocator_traits::<allocator<unique_ptr_IsolateAllocatingThread>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7afe::__get_allocator(this as *mut __split_buffer_size_layout_7afe),
                __split_buffer_size_layout_7afe::__front_cap(this as *mut __split_buffer_size_layout_7afe),
                __split_buffer_size_layout_7afe::capacity(this as *const __split_buffer_size_layout_7afe),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_CopyableAny_dc04> {
    #[inline]
    pub unsafe fn __Cr_clear_ac1bb(this: *mut Self) {
        Self::__destruct_at_end_variant_CopyableAny_dc04_ptr(
            this,
            __split_buffer_size_layout_d37c::begin(this as *mut __split_buffer_size_layout_d37c),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_CopyableAny_dc04_ptr(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_dc04,
    ) {
        Self::__destruct_at_end_variant_CopyableAny_dc04_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_CopyableAny_dc04_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_dc04,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_d37c::end(this as *mut __split_buffer_size_layout_d37c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::destroy_4710(
                *__split_buffer_size_layout_d37c::__get_allocator(this as *mut __split_buffer_size_layout_d37c),
                end,
            );
        }
        __split_buffer_size_layout_d37c::__set_sentinel(this as *mut __split_buffer_size_layout_d37c, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c7a6e(this: *mut Self) {
        Self::__Cr_clear_ac1bb(this);
        if !__split_buffer_size_layout_d37c::__front_cap(this as *mut __split_buffer_size_layout_d37c).is_null() {
            allocator_traits::<allocator<variant_CopyableAny_dc04>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_d37c::__get_allocator(this as *mut __split_buffer_size_layout_d37c),
                __split_buffer_size_layout_d37c::__front_cap(this as *mut __split_buffer_size_layout_d37c),
                __split_buffer_size_layout_d37c::capacity(this as *const __split_buffer_size_layout_d37c),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_CopyableAny_f486> {
    #[inline]
    pub unsafe fn __Cr_clear_e1d20(this: *mut Self) {
        Self::__destruct_at_end_variant_CopyableAny_f486_ptr(
            this,
            __split_buffer_size_layout_1403::begin(this as *mut __split_buffer_size_layout_1403),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_CopyableAny_f486_ptr(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_f486,
    ) {
        Self::__destruct_at_end_variant_CopyableAny_f486_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_CopyableAny_f486_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_CopyableAny_f486,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1403::end(this as *mut __split_buffer_size_layout_1403);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_CopyableAny_f486>>::destroy_464b(
                *__split_buffer_size_layout_1403::__get_allocator(this as *mut __split_buffer_size_layout_1403),
                end,
            );
        }
        __split_buffer_size_layout_1403::__set_sentinel(this as *mut __split_buffer_size_layout_1403, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_db191(this: *mut Self) {
        Self::__Cr_clear_e1d20(this);
        if !__split_buffer_size_layout_1403::__front_cap(this as *mut __split_buffer_size_layout_1403).is_null() {
            allocator_traits::<allocator<variant_CopyableAny_f486>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1403::__get_allocator(this as *mut __split_buffer_size_layout_1403),
                __split_buffer_size_layout_1403::__front_cap(this as *mut __split_buffer_size_layout_1403),
                __split_buffer_size_layout_1403::capacity(this as *const __split_buffer_size_layout_1403),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_d3fa> {
    #[inline]
    pub unsafe fn __Cr_clear_a85ad(this: *mut Self) {
        Self::__destruct_at_end_variant_d3fa_ptr(
            this,
            __split_buffer_size_layout_c930::begin(this as *mut __split_buffer_size_layout_c930),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_d3fa_ptr(this: *mut Self, __new_last: *mut variant_d3fa) {
        Self::__destruct_at_end_variant_d3fa_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_d3fa_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_d3fa,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_c930::end(this as *mut __split_buffer_size_layout_c930);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_d3fa>>::destroy_7d62(
                *__split_buffer_size_layout_c930::__get_allocator(this as *mut __split_buffer_size_layout_c930),
                end,
            );
        }
        __split_buffer_size_layout_c930::__set_sentinel(this as *mut __split_buffer_size_layout_c930, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_183bf(this: *mut Self) {
        Self::__Cr_clear_a85ad(this);
        if !__split_buffer_size_layout_c930::__front_cap(this as *mut __split_buffer_size_layout_c930).is_null() {
            allocator_traits::<allocator<variant_d3fa>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_c930::__get_allocator(this as *mut __split_buffer_size_layout_c930),
                __split_buffer_size_layout_c930::__front_cap(this as *mut __split_buffer_size_layout_c930),
                __split_buffer_size_layout_c930::capacity(this as *const __split_buffer_size_layout_c930),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_e1d0> {
    #[inline]
    pub unsafe fn __Cr_clear_1a835(this: *mut Self) {
        Self::__destruct_at_end_variant_e1d0_ptr(
            this,
            __split_buffer_size_layout_7195::begin(this as *mut __split_buffer_size_layout_7195),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_e1d0_ptr(this: *mut Self, __new_last: *mut variant_e1d0) {
        Self::__destruct_at_end_variant_e1d0_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_e1d0_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_e1d0,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7195::end(this as *mut __split_buffer_size_layout_7195);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_e1d0>>::destroy_c2e8(
                *__split_buffer_size_layout_7195::__get_allocator(this as *mut __split_buffer_size_layout_7195),
                end,
            );
        }
        __split_buffer_size_layout_7195::__set_sentinel(this as *mut __split_buffer_size_layout_7195, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e7c97(this: *mut Self) {
        Self::__Cr_clear_1a835(this);
        if !__split_buffer_size_layout_7195::__front_cap(this as *mut __split_buffer_size_layout_7195).is_null() {
            allocator_traits::<allocator<variant_e1d0>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7195::__get_allocator(this as *mut __split_buffer_size_layout_7195),
                __split_buffer_size_layout_7195::__front_cap(this as *mut __split_buffer_size_layout_7195),
                __split_buffer_size_layout_7195::capacity(this as *const __split_buffer_size_layout_7195),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_00fe> {
    #[inline]
    pub unsafe fn __Cr_clear_10608(this: *mut Self) {
        Self::__destruct_at_end_variant_00fe_ptr(
            this,
            __split_buffer_size_layout_1e9b::begin(this as *mut __split_buffer_size_layout_1e9b),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_00fe_ptr(this: *mut Self, __new_last: *mut variant_00fe) {
        Self::__destruct_at_end_variant_00fe_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_00fe_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_00fe,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_1e9b::end(this as *mut __split_buffer_size_layout_1e9b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_00fe>>::destroy_e9cd(
                *__split_buffer_size_layout_1e9b::__get_allocator(this as *mut __split_buffer_size_layout_1e9b),
                end,
            );
        }
        __split_buffer_size_layout_1e9b::__set_sentinel(this as *mut __split_buffer_size_layout_1e9b, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7b58d(this: *mut Self) {
        Self::__Cr_clear_10608(this);
        if !__split_buffer_size_layout_1e9b::__front_cap(this as *mut __split_buffer_size_layout_1e9b).is_null() {
            allocator_traits::<allocator<variant_00fe>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_1e9b::__get_allocator(this as *mut __split_buffer_size_layout_1e9b),
                __split_buffer_size_layout_1e9b::__front_cap(this as *mut __split_buffer_size_layout_1e9b),
                __split_buffer_size_layout_1e9b::capacity(this as *const __split_buffer_size_layout_1e9b),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<variant_37e9> {
    #[inline]
    pub unsafe fn __Cr_clear_ed7dc(this: *mut Self) {
        Self::__destruct_at_end_variant_37e9_ptr(
            this,
            __split_buffer_size_layout_6c02::begin(this as *mut __split_buffer_size_layout_6c02),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_37e9_ptr(this: *mut Self, __new_last: *mut variant_37e9) {
        Self::__destruct_at_end_variant_37e9_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_variant_37e9_ptr_false_type(
        this: *mut Self,
        __new_last: *mut variant_37e9,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6c02::end(this as *mut __split_buffer_size_layout_6c02);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<variant_37e9>>::destroy_variant_37e9_ptr(
                *__split_buffer_size_layout_6c02::__get_allocator(this as *mut __split_buffer_size_layout_6c02),
                end,
            );
        }
        __split_buffer_size_layout_6c02::__set_sentinel(this as *mut __split_buffer_size_layout_6c02, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_11d34(this: *mut Self) {
        Self::__Cr_clear_ed7dc(this);
        if !__split_buffer_size_layout_6c02::__front_cap(this as *mut __split_buffer_size_layout_6c02).is_null() {
            allocator_traits::<allocator<variant_37e9>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6c02::__get_allocator(this as *mut __split_buffer_size_layout_6c02),
                __split_buffer_size_layout_6c02::__front_cap(this as *mut __split_buffer_size_layout_6c02),
                __split_buffer_size_layout_6c02::capacity(this as *const __split_buffer_size_layout_6c02),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Matcher_string_ref> {
    #[inline]
    pub unsafe fn __Cr_clear_b5226(this: *mut Self) {
        Self::__destruct_at_end_Matcher_string_ref_ptr(
            this,
            __split_buffer_size_layout_6846::begin(this as *mut __split_buffer_size_layout_6846),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Matcher_string_ref_ptr(this: *mut Self, __new_last: *mut Matcher_string_ref) {
        Self::__destruct_at_end_Matcher_string_ref_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Matcher_string_ref_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Matcher_string_ref,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6846::end(this as *mut __split_buffer_size_layout_6846);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Matcher_string_ref>>::destroy_Matcher_string_ref_0(
                *__split_buffer_size_layout_6846::__get_allocator(this as *mut __split_buffer_size_layout_6846),
                end,
            );
        }
        __split_buffer_size_layout_6846::__set_sentinel(this as *mut __split_buffer_size_layout_6846, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f4ac7(this: *mut Self) {
        Self::__Cr_clear_b5226(this);
        if !__split_buffer_size_layout_6846::__front_cap(this as *mut __split_buffer_size_layout_6846).is_null() {
            allocator_traits::<allocator<Matcher_string_ref>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6846::__get_allocator(this as *mut __split_buffer_size_layout_6846),
                __split_buffer_size_layout_6846::__front_cap(this as *mut __split_buffer_size_layout_6846),
                __split_buffer_size_layout_6846::capacity(this as *const __split_buffer_size_layout_6846),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<SourceModuleSpec> {
    #[inline]
    pub unsafe fn __Cr_clear_ee5de(this: *mut Self) {
        Self::__destruct_at_end_SourceModuleSpec_ptr(
            this,
            __split_buffer_size_layout_745d::begin(this as *mut __split_buffer_size_layout_745d),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SourceModuleSpec_ptr(this: *mut Self, __new_last: *mut SourceModuleSpec) {
        Self::__destruct_at_end_SourceModuleSpec_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_95fb(
        this: *mut Self,
        __first: move_iterator<*mut SourceModuleSpec>,
        __last: move_iterator<*mut SourceModuleSpec>,
    ) {
        Self::__construct_at_end_with_size_1d4a(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<SourceModuleSpec>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_1d4a(
        this: *mut Self,
        mut __first: move_iterator<*mut SourceModuleSpec>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_745d::end(this as *mut __split_buffer_size_layout_745d),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(
                *__split_buffer_size_layout_745d::__get_allocator(this as *mut __split_buffer_size_layout_745d),
                tx.__pos_,
                move_iterator::<*mut SourceModuleSpec>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut SourceModuleSpec>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SourceModuleSpec_ptr_false_type(
        this: *mut Self,
        __new_last: *mut SourceModuleSpec,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_745d::end(this as *mut __split_buffer_size_layout_745d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<SourceModuleSpec>>::destroy_SourceModuleSpec_0(
                *__split_buffer_size_layout_745d::__get_allocator(this as *mut __split_buffer_size_layout_745d),
                end,
            );
        }
        __split_buffer_size_layout_745d::__set_sentinel(this as *mut __split_buffer_size_layout_745d, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6ea46(this: *mut Self) {
        Self::__Cr_clear_ee5de(this);
        if !__split_buffer_size_layout_745d::__front_cap(this as *mut __split_buffer_size_layout_745d).is_null() {
            allocator_traits::<allocator<SourceModuleSpec>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_745d::__get_allocator(this as *mut __split_buffer_size_layout_745d),
                __split_buffer_size_layout_745d::__front_cap(this as *mut __split_buffer_size_layout_745d),
                __split_buffer_size_layout_745d::capacity(this as *const __split_buffer_size_layout_745d),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_SourceModuleSpec(this: *mut Self, __args: *mut SourceModuleSpec) {
        let mut end = __split_buffer_size_layout_745d::end(this as *mut __split_buffer_size_layout_745d);
        if __split_buffer_size_layout_745d::__back_spare(this as *const __split_buffer_size_layout_745d) == 0 {
            if __split_buffer_size_layout_745d::__front_spare(this as *const __split_buffer_size_layout_745d) > 0 {
                let mut d =
                    __split_buffer_size_layout_745d::__front_spare(this as *const __split_buffer_size_layout_745d)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__600d(
                    __split_buffer_size_layout_745d::begin(this as *mut __split_buffer_size_layout_745d),
                    end,
                    __split_buffer_size_layout_745d::begin(this as *mut __split_buffer_size_layout_745d)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_745d::__set_valid_range(
                    this as *mut __split_buffer_size_layout_745d,
                    __split_buffer_size_layout_745d::begin(this as *mut __split_buffer_size_layout_745d)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_745d::capacity(
                        this as *const __split_buffer_size_layout_745d,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_745d::__get_allocator(this as *mut __split_buffer_size_layout_745d),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_95fb(
                    t,
                    move_iterator::<*mut SourceModuleSpec>::new(__split_buffer_size_layout_745d::begin(
                        this as *mut __split_buffer_size_layout_745d,
                    )),
                    move_iterator::<*mut SourceModuleSpec>::new(end),
                );
                __split_buffer_size_layout_745d::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_745d,
                    t as *mut __split_buffer_size_layout_745d,
                );
            }
        }
        allocator_traits::<allocator<SourceModuleSpec>>::construct_SourceModuleSpec_18b3(
            *__split_buffer_size_layout_745d::__get_allocator(this as *mut __split_buffer_size_layout_745d),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_745d::__set_sentinel(this as *mut __split_buffer_size_layout_745d, end);
    }
}

impl __Cr___split_buffer_03b59<SnapshotSourceScopeData> {
    #[inline]
    pub unsafe fn __Cr_clear_ccaea(this: *mut Self) {
        Self::__destruct_at_end_SnapshotSourceScopeData_ptr(
            this,
            __split_buffer_size_layout_bdf2::begin(this as *mut __split_buffer_size_layout_bdf2),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SnapshotSourceScopeData_ptr(
        this: *mut Self,
        __new_last: *mut SnapshotSourceScopeData,
    ) {
        Self::__destruct_at_end_SnapshotSourceScopeData_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SnapshotSourceScopeData_ptr_false_type(
        this: *mut Self,
        __new_last: *mut SnapshotSourceScopeData,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_bdf2::end(this as *mut __split_buffer_size_layout_bdf2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<SnapshotSourceScopeData>>::destroy_SnapshotSourceScopeData_0(
                *__split_buffer_size_layout_bdf2::__get_allocator(this as *mut __split_buffer_size_layout_bdf2),
                end,
            );
        }
        __split_buffer_size_layout_bdf2::__set_sentinel(this as *mut __split_buffer_size_layout_bdf2, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d29b5(this: *mut Self) {
        Self::__Cr_clear_ccaea(this);
        if !__split_buffer_size_layout_bdf2::__front_cap(this as *mut __split_buffer_size_layout_bdf2).is_null() {
            allocator_traits::<allocator<SnapshotSourceScopeData>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_bdf2::__get_allocator(this as *mut __split_buffer_size_layout_bdf2),
                __split_buffer_size_layout_bdf2::__front_cap(this as *mut __split_buffer_size_layout_bdf2),
                __split_buffer_size_layout_bdf2::capacity(this as *const __split_buffer_size_layout_bdf2),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<VariableDefinition> {
    #[inline]
    pub unsafe fn __Cr_clear_4514e(this: *mut Self) {
        Self::__destruct_at_end_VariableDefinition_ptr(
            this,
            __split_buffer_size_layout_6d1e::begin(this as *mut __split_buffer_size_layout_6d1e),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VariableDefinition_ptr(this: *mut Self, __new_last: *mut VariableDefinition) {
        Self::__destruct_at_end_VariableDefinition_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_VariableDefinition_ptr_false_type(
        this: *mut Self,
        __new_last: *mut VariableDefinition,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_6d1e::end(this as *mut __split_buffer_size_layout_6d1e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VariableDefinition>>::destroy_VariableDefinition_0(
                *__split_buffer_size_layout_6d1e::__get_allocator(this as *mut __split_buffer_size_layout_6d1e),
                end,
            );
        }
        __split_buffer_size_layout_6d1e::__set_sentinel(this as *mut __split_buffer_size_layout_6d1e, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25dd9(this: *mut Self) {
        Self::__Cr_clear_4514e(this);
        if !__split_buffer_size_layout_6d1e::__front_cap(this as *mut __split_buffer_size_layout_6d1e).is_null() {
            allocator_traits::<allocator<VariableDefinition>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_6d1e::__get_allocator(this as *mut __split_buffer_size_layout_6d1e),
                __split_buffer_size_layout_6d1e::__front_cap(this as *mut __split_buffer_size_layout_6d1e),
                __split_buffer_size_layout_6d1e::capacity(this as *const __split_buffer_size_layout_6d1e),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<GoldenCase> {
    #[inline]
    pub unsafe fn __Cr_clear_28713(this: *mut Self) {
        Self::__destruct_at_end_GoldenCase_ptr(
            this,
            __split_buffer_size_layout_7163::begin(this as *mut __split_buffer_size_layout_7163),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_GoldenCase_ptr(this: *mut Self, __new_last: *mut GoldenCase) {
        Self::__destruct_at_end_GoldenCase_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_GoldenCase_ptr_false_type(
        this: *mut Self,
        __new_last: *mut GoldenCase,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_7163::end(this as *mut __split_buffer_size_layout_7163);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<GoldenCase>>::destroy_GoldenCase_0(
                *__split_buffer_size_layout_7163::__get_allocator(this as *mut __split_buffer_size_layout_7163),
                end,
            );
        }
        __split_buffer_size_layout_7163::__set_sentinel(this as *mut __split_buffer_size_layout_7163, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c6eac(this: *mut Self) {
        Self::__Cr_clear_28713(this);
        if !__split_buffer_size_layout_7163::__front_cap(this as *mut __split_buffer_size_layout_7163).is_null() {
            allocator_traits::<allocator<GoldenCase>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_7163::__get_allocator(this as *mut __split_buffer_size_layout_7163),
                __split_buffer_size_layout_7163::__front_cap(this as *mut __split_buffer_size_layout_7163),
                __split_buffer_size_layout_7163::capacity(this as *const __split_buffer_size_layout_7163),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<DebugSideTableEntry> {
    #[inline]
    pub unsafe fn __Cr_clear_ae45f(this: *mut Self) {
        Self::__destruct_at_end_DebugSideTableEntry_ptr(
            this,
            __split_buffer_size_layout_cd98::begin(this as *mut __split_buffer_size_layout_cd98),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DebugSideTableEntry_ptr(this: *mut Self, __new_last: *mut DebugSideTableEntry) {
        Self::__destruct_at_end_DebugSideTableEntry_ptr_false_type(
            this,
            __new_last,
            rt::zeroed!(integral_constant<bool>),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_DebugSideTableEntry_ptr_false_type(
        this: *mut Self,
        __new_last: *mut DebugSideTableEntry,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_cd98::end(this as *mut __split_buffer_size_layout_cd98);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<DebugSideTableEntry>>::destroy_DebugSideTableEntry_0(
                *__split_buffer_size_layout_cd98::__get_allocator(this as *mut __split_buffer_size_layout_cd98),
                end,
            );
        }
        __split_buffer_size_layout_cd98::__set_sentinel(this as *mut __split_buffer_size_layout_cd98, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bfbb2(this: *mut Self) {
        Self::__Cr_clear_ae45f(this);
        if !__split_buffer_size_layout_cd98::__front_cap(this as *mut __split_buffer_size_layout_cd98).is_null() {
            allocator_traits::<allocator<DebugSideTableEntry>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_cd98::__get_allocator(this as *mut __split_buffer_size_layout_cd98),
                __split_buffer_size_layout_cd98::__front_cap(this as *mut __split_buffer_size_layout_cd98),
                __split_buffer_size_layout_cd98::capacity(this as *const __split_buffer_size_layout_cd98),
            );
        }
    }
}

impl __Cr___split_buffer_03b59<Module> {
    #[inline]
    pub unsafe fn __Cr_clear_a481f(this: *mut Self) {
        Self::__destruct_at_end_Module_ptr(
            this,
            __Cr___split_buffer_size_layout_7fc1_47fc1::begin(this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Module_ptr(this: *mut Self, __new_last: *mut Module) {
        Self::__destruct_at_end_Module_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Module_ptr_0(
        this: *mut Self,
        __first: move_iterator<*mut Module>,
        __last: move_iterator<*mut Module>,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Module_ptr(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<Module>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Module_ptr(
        this: *mut Self,
        mut __first: move_iterator<*mut Module>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Module_6210__ConstructTransaction::new(
            this,
            __Cr___split_buffer_size_layout_7fc1_47fc1::end(this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<Module>>::construct_Module_Module_0(
                *__Cr___split_buffer_size_layout_7fc1_47fc1::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                ),
                tx.__pos_,
                move_iterator::<*mut Module>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut Module>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_Module_ptr_false_type(
        this: *mut Self,
        __new_last: *mut Module,
        p2: integral_constant<bool>,
    ) {
        let mut end =
            __Cr___split_buffer_size_layout_7fc1_47fc1::end(this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<Module>>::destroy_Module_0(
                *__Cr___split_buffer_size_layout_7fc1_47fc1::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                ),
                end,
            );
        }
        __Cr___split_buffer_size_layout_7fc1_47fc1::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2d64e(this: *mut Self) {
        Self::__Cr_clear_a481f(this);
        if !__Cr___split_buffer_size_layout_7fc1_47fc1::__front_cap(
            this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
        )
        .is_null()
        {
            allocator_traits::<allocator<Module>>::__Cr_deallocate_T_T_usize_3a201(
                __Cr___split_buffer_size_layout_7fc1_47fc1::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                ),
                __Cr___split_buffer_size_layout_7fc1_47fc1::__front_cap(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                ),
                __Cr___split_buffer_size_layout_7fc1_47fc1::capacity(
                    this as *const __Cr___split_buffer_size_layout_7fc1_47fc1,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_Module(this: *mut Self, __args: *mut Module) {
        let mut end =
            __Cr___split_buffer_size_layout_7fc1_47fc1::end(this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1);
        if __Cr___split_buffer_size_layout_7fc1_47fc1::__back_spare(
            this as *const __Cr___split_buffer_size_layout_7fc1_47fc1,
        ) == 0
        {
            if __Cr___split_buffer_size_layout_7fc1_47fc1::__front_spare(
                this as *const __Cr___split_buffer_size_layout_7fc1_47fc1,
            ) > 0
            {
                let mut d = __Cr___split_buffer_size_layout_7fc1_47fc1::__front_spare(
                    this as *const __Cr___split_buffer_size_layout_7fc1_47fc1,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Module_ptr_Module_ptr(
                    __Cr___split_buffer_size_layout_7fc1_47fc1::begin(
                        this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    ),
                    end,
                    __Cr___split_buffer_size_layout_7fc1_47fc1::begin(
                        this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    )
                    .offset(d.wrapping_neg()),
                );
                __Cr___split_buffer_size_layout_7fc1_47fc1::__set_valid_range(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    __Cr___split_buffer_size_layout_7fc1_47fc1::begin(
                        this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__Cr___split_buffer_size_layout_7fc1_47fc1::capacity(
                        this as *const __Cr___split_buffer_size_layout_7fc1_47fc1,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__Cr___split_buffer_size_layout_7fc1_47fc1::__get_allocator(
                        this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_move_iterator_Module_ptr_0(
                    t,
                    move_iterator::<*mut Module>::new(__Cr___split_buffer_size_layout_7fc1_47fc1::begin(
                        this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    )),
                    move_iterator::<*mut Module>::new(end),
                );
                __Cr___split_buffer_size_layout_7fc1_47fc1::__swap_without_allocator(
                    this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                    t as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
                );
            }
        }
        allocator_traits::<allocator<Module>>::construct_Module_Module_0(
            *__Cr___split_buffer_size_layout_7fc1_47fc1::__get_allocator(
                this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7fc1_47fc1::__set_sentinel(
            this as *mut __Cr___split_buffer_size_layout_7fc1_47fc1,
            end,
        );
    }
}

impl __Cr___split_buffer_03b59<RecursionGroup> {
    #[inline]
    pub unsafe fn __Cr_clear_82f5b(this: *mut Self) {
        Self::__destruct_at_end_RecursionGroup_ptr(
            this,
            __split_buffer_size_layout_79ff::begin(this as *mut __split_buffer_size_layout_79ff),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_RecursionGroup_ptr(this: *mut Self, __new_last: *mut RecursionGroup) {
        Self::__destruct_at_end_RecursionGroup_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_a4d1(
        this: *mut Self,
        __first: move_iterator<*mut RecursionGroup>,
        __last: move_iterator<*mut RecursionGroup>,
    ) {
        Self::__construct_at_end_with_size_move_iterator_RecursionGroup_ptr(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<RecursionGroup>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_RecursionGroup_ptr(
        this: *mut Self,
        mut __first: move_iterator<*mut RecursionGroup>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_RecursionGroup_aaa8__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_79ff::end(this as *mut __split_buffer_size_layout_79ff),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
                *__split_buffer_size_layout_79ff::__get_allocator(this as *mut __split_buffer_size_layout_79ff),
                tx.__pos_,
                move_iterator::<*mut RecursionGroup>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut RecursionGroup>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_RecursionGroup_ptr_false_type(
        this: *mut Self,
        __new_last: *mut RecursionGroup,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_79ff::end(this as *mut __split_buffer_size_layout_79ff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<RecursionGroup>>::destroy_RecursionGroup_0(
                *__split_buffer_size_layout_79ff::__get_allocator(this as *mut __split_buffer_size_layout_79ff),
                end,
            );
        }
        __split_buffer_size_layout_79ff::__set_sentinel(this as *mut __split_buffer_size_layout_79ff, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e3de4(this: *mut Self) {
        Self::__Cr_clear_82f5b(this);
        if !__split_buffer_size_layout_79ff::__front_cap(this as *mut __split_buffer_size_layout_79ff).is_null() {
            allocator_traits::<allocator<RecursionGroup>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_79ff::__get_allocator(this as *mut __split_buffer_size_layout_79ff),
                __split_buffer_size_layout_79ff::__front_cap(this as *mut __split_buffer_size_layout_79ff),
                __split_buffer_size_layout_79ff::capacity(this as *const __split_buffer_size_layout_79ff),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_RecursionGroup(this: *mut Self, __args: *mut RecursionGroup) {
        let mut end = __split_buffer_size_layout_79ff::end(this as *mut __split_buffer_size_layout_79ff);
        if __split_buffer_size_layout_79ff::__back_spare(this as *const __split_buffer_size_layout_79ff) == 0 {
            if __split_buffer_size_layout_79ff::__front_spare(this as *const __split_buffer_size_layout_79ff) > 0 {
                let mut d =
                    __split_buffer_size_layout_79ff::__front_spare(this as *const __split_buffer_size_layout_79ff)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__c576(
                    __split_buffer_size_layout_79ff::begin(this as *mut __split_buffer_size_layout_79ff),
                    end,
                    __split_buffer_size_layout_79ff::begin(this as *mut __split_buffer_size_layout_79ff)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_79ff::__set_valid_range(
                    this as *mut __split_buffer_size_layout_79ff,
                    __split_buffer_size_layout_79ff::begin(this as *mut __split_buffer_size_layout_79ff)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_79ff::capacity(
                        this as *const __split_buffer_size_layout_79ff,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_79ff::__get_allocator(this as *mut __split_buffer_size_layout_79ff),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_a4d1(
                    t,
                    move_iterator::<*mut RecursionGroup>::new(__split_buffer_size_layout_79ff::begin(
                        this as *mut __split_buffer_size_layout_79ff,
                    )),
                    move_iterator::<*mut RecursionGroup>::new(end),
                );
                __split_buffer_size_layout_79ff::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_79ff,
                    t as *mut __split_buffer_size_layout_79ff,
                );
            }
        }
        allocator_traits::<allocator<RecursionGroup>>::construct_RecursionGroup_RecursionGroup_0(
            *__split_buffer_size_layout_79ff::__get_allocator(this as *mut __split_buffer_size_layout_79ff),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_79ff::__set_sentinel(this as *mut __split_buffer_size_layout_79ff, end);
    }
}

impl __Cr___split_buffer_03b59<SubType> {
    #[inline]
    pub unsafe fn __Cr_clear_9c2ee(this: *mut Self) {
        Self::__destruct_at_end_SubType_ptr(
            this,
            __split_buffer_size_layout_0fa5::begin(this as *mut __split_buffer_size_layout_0fa5),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SubType_ptr(this: *mut Self, __new_last: *mut SubType) {
        Self::__destruct_at_end_SubType_ptr_false_type(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_SubType_ptr_0(
        this: *mut Self,
        __first: move_iterator<*mut SubType>,
        __last: move_iterator<*mut SubType>,
    ) {
        Self::__construct_at_end_with_size_move_iterator_SubType_ptr(
            this,
            __first,
            __Cr_distance_T_T_73_400bf::<SubType>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_SubType_ptr(
        this: *mut Self,
        mut __first: move_iterator<*mut SubType>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_SubType_0904__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_0fa5::end(this as *mut __split_buffer_size_layout_0fa5),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(
                *__split_buffer_size_layout_0fa5::__get_allocator(this as *mut __split_buffer_size_layout_0fa5),
                tx.__pos_,
                move_iterator::<*mut SubType>::__Cr_op_deref_const_990fd(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator::<*mut SubType>::__Cr_op_inc_4a153(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __destruct_at_end_SubType_ptr_false_type(
        this: *mut Self,
        __new_last: *mut SubType,
        p2: integral_constant<bool>,
    ) {
        let mut end = __split_buffer_size_layout_0fa5::end(this as *mut __split_buffer_size_layout_0fa5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<SubType>>::destroy_SubType_0(
                *__split_buffer_size_layout_0fa5::__get_allocator(this as *mut __split_buffer_size_layout_0fa5),
                end,
            );
        }
        __split_buffer_size_layout_0fa5::__set_sentinel(this as *mut __split_buffer_size_layout_0fa5, end);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_dd6b8(this: *mut Self) {
        Self::__Cr_clear_9c2ee(this);
        if !__split_buffer_size_layout_0fa5::__front_cap(this as *mut __split_buffer_size_layout_0fa5).is_null() {
            allocator_traits::<allocator<SubType>>::__Cr_deallocate_T_T_usize_3a201(
                __split_buffer_size_layout_0fa5::__get_allocator(this as *mut __split_buffer_size_layout_0fa5),
                __split_buffer_size_layout_0fa5::__front_cap(this as *mut __split_buffer_size_layout_0fa5),
                __split_buffer_size_layout_0fa5::capacity(this as *const __split_buffer_size_layout_0fa5),
            );
        }
    }

    #[inline]
    pub unsafe fn emplace_back_SubType(this: *mut Self, __args: *mut SubType) {
        let mut end = __split_buffer_size_layout_0fa5::end(this as *mut __split_buffer_size_layout_0fa5);
        if __split_buffer_size_layout_0fa5::__back_spare(this as *const __split_buffer_size_layout_0fa5) == 0 {
            if __split_buffer_size_layout_0fa5::__front_spare(this as *const __split_buffer_size_layout_0fa5) > 0 {
                let mut d =
                    __split_buffer_size_layout_0fa5::__front_spare(this as *const __split_buffer_size_layout_0fa5)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__SubType_ptr_SubType_ptr(
                    __split_buffer_size_layout_0fa5::begin(this as *mut __split_buffer_size_layout_0fa5),
                    end,
                    __split_buffer_size_layout_0fa5::begin(this as *mut __split_buffer_size_layout_0fa5)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_0fa5::__set_valid_range(
                    this as *mut __split_buffer_size_layout_0fa5,
                    __split_buffer_size_layout_0fa5::begin(this as *mut __split_buffer_size_layout_0fa5)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_0fa5::capacity(
                        this as *const __split_buffer_size_layout_0fa5,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_0fa5::__get_allocator(this as *mut __split_buffer_size_layout_0fa5),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_move_iterator_SubType_ptr_0(
                    t,
                    move_iterator::<*mut SubType>::new(__split_buffer_size_layout_0fa5::begin(
                        this as *mut __split_buffer_size_layout_0fa5,
                    )),
                    move_iterator::<*mut SubType>::new(end),
                );
                __split_buffer_size_layout_0fa5::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_0fa5,
                    t as *mut __split_buffer_size_layout_0fa5,
                );
            }
        }
        allocator_traits::<allocator<SubType>>::construct_SubType_SubType_0(
            *__split_buffer_size_layout_0fa5::__get_allocator(this as *mut __split_buffer_size_layout_0fa5),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0fa5::__set_sentinel(this as *mut __split_buffer_size_layout_0fa5, end);
    }
}

impl rt::Destroy for __split_buffer_Value_cf02__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Value_cf02__ConstructTransaction) {
        __split_buffer_Value_cf02__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_i8_ptr_50b9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i8_ptr_50b9__ConstructTransaction) {
        __split_buffer_i8_ptr_50b9__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_CopyableAny_08cf__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_CopyableAny_08cf__ConstructTransaction) {
        __split_buffer_CopyableAny_08cf__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_e7e6__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e7e6__ConstructTransaction) {
        __split_buffer_e7e6__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_f6c1__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f6c1__ConstructTransaction) {
        __split_buffer_f6c1__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_dc67__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_dc67__ConstructTransaction) {
        __split_buffer_dc67__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_1f7b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1f7b__ConstructTransaction) {
        __split_buffer_1f7b__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_FuzzTest_ptr_7525__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_FuzzTest_ptr_7525__ConstructTransaction) {
        __split_buffer_FuzzTest_ptr_7525__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Input_ptr_0606__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Input_ptr_0606__ConstructTransaction) {
        __split_buffer_Input_ptr_0606__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Edge_bd7a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Edge_bd7a__ConstructTransaction) {
        __split_buffer_Edge_bd7a__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_State_b0d2__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_State_b0d2__ConstructTransaction) {
        __split_buffer_State_b0d2__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_State_ptr_ptr_ad53__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_State_ptr_ptr_ad53__ConstructTransaction) {
        __split_buffer_State_ptr_ptr_ad53__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Thread_ptr_c500__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Thread_ptr_c500__ConstructTransaction) {
        __split_buffer_Thread_ptr_c500__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_Prefilter_ptr_8b48__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Prefilter_ptr_8b48__ConstructTransaction) {
        __split_buffer_Prefilter_ptr_8b48__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Entry_ca08__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Entry_ca08__ConstructTransaction) {
        __split_buffer_Entry_ca08__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Regexp_ptr_dc73__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Regexp_ptr_dc73__ConstructTransaction) {
        __split_buffer_Regexp_ptr_dc73__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_a5e9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_a5e9__ConstructTransaction) {
        __split_buffer_a5e9__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_f77b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f77b__ConstructTransaction) {
        __split_buffer_f77b__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_5282__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_5282__ConstructTransaction) {
        __split_buffer_5282__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_9531__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9531__ConstructTransaction) {
        __split_buffer_9531__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_9ecf__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9ecf__ConstructTransaction) {
        __split_buffer_9ecf__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_i16_cca8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_i16_cca8__ConstructTransaction) {
        __split_buffer_i16_cca8__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_string_view_d355__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_string_view_d355__ConstructTransaction) {
        __split_buffer_string_view_d355__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_DriverActionSpec_4953__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_DriverActionSpec_4953__ConstructTransaction) {
        __split_buffer_DriverActionSpec_4953__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_EdgeSpec_a423__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_EdgeSpec_a423__ConstructTransaction) {
        __split_buffer_EdgeSpec_a423__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction) {
        __split_buffer_SourceModuleSpec_ebf9__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_StmtSpec_df92__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_StmtSpec_df92__ConstructTransaction) {
        __split_buffer_StmtSpec_df92__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_cd79__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cd79__ConstructTransaction) {
        __split_buffer_cd79__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_c69c__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c69c__ConstructTransaction) {
        __split_buffer_c69c__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_e804__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e804__ConstructTransaction) {
        __split_buffer_e804__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_30b5__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_30b5__ConstructTransaction) {
        __split_buffer_30b5__ConstructTransaction::__Cr_dtor_9a5ad(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_2d31__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_2d31__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_2d31__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_a65f__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_a65f__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_a65f__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_SnapshotData_ptr_c39b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SnapshotData_ptr_c39b__ConstructTransaction) {
        __split_buffer_SnapshotData_ptr_c39b__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_0eb8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_0eb8__ConstructTransaction) {
        __split_buffer_0eb8__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_365d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_365d__ConstructTransaction) {
        __split_buffer_365d__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_9bdb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9bdb__ConstructTransaction) {
        __split_buffer_9bdb__ConstructTransaction::__Cr_dtor_810c9(this)
    }
}

impl rt::Destroy for __split_buffer_FuzzBinopOp_7e6b__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_FuzzBinopOp_7e6b__ConstructTransaction) {
        __split_buffer_FuzzBinopOp_7e6b__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_FieldType_db25__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_FieldType_db25__ConstructTransaction) {
        __split_buffer_FieldType_db25__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_Module_6210__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Module_6210__ConstructTransaction) {
        __split_buffer_Module_6210__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_RecursionGroup_aaa8__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_RecursionGroup_aaa8__ConstructTransaction) {
        __split_buffer_RecursionGroup_aaa8__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_SubType_0904__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SubType_0904__ConstructTransaction) {
        __split_buffer_SubType_0904__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl rt::Destroy for __split_buffer_ValType_7f4e__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ValType_7f4e__ConstructTransaction) {
        __split_buffer_ValType_7f4e__ConstructTransaction::__Cr_dtor_dc869(this)
    }
}

impl __Cr___split_buffer_03b59<PositionTableEntry> {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_ab704(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_c69c__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_2236::end(this as *mut __split_buffer_size_layout_2236),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator<PositionTableEntry>>::construct_PositionTableEntry_0(
                *__split_buffer_size_layout_2236::__get_allocator(this as *mut __split_buffer_size_layout_2236),
                tx.__pos_,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __Cr___split_buffer_03b59<DictionaryEntry<vector_JsType>> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_1aa9(
        this: *mut Self,
        mut __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
        __n: usize,
    ) {
        let mut tx = __split_buffer_dc67__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7a2b::end(this as *mut __split_buffer_size_layout_7a2b),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_a3f5::construct_371e(
                *__split_buffer_size_layout_7a2b::__get_allocator(this as *mut __split_buffer_size_layout_7a2b),
                tx.__pos_,
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*const DictionaryEntry<vector_JsType>>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
    }
}

impl __split_buffer_string_view_d355 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_raw_view_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<
            *mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view,
        >,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_view_d355__ConstructTransaction::new(
            this,
            __Cr___split_buffer_size_layout_e771_0e771::end(this as *mut __Cr___split_buffer_size_layout_e771_0e771),
            __n,
        );
        let _tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits::<allocator_string_view>::construct_string_view_raw_view_ref_0(
                *__Cr___split_buffer_size_layout_e771_0e771::__get_allocator(
                    this as *mut __Cr___split_buffer_size_layout_e771_0e771,
                ),
                tx.__pos_,
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter::<*mut Splitter_ByChar_AllowEmpty_string_view_ConvertToContainer_vector_string_view_string_view_call_raw_view>::__Cr_op_inc_0be8d(&raw mut __first);
        }
    }
}

impl __split_buffer_i32_1aae {
    #[inline]
    pub unsafe fn ctor_RecyclingZoneAllocator_i32_ref(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: RecyclingZoneAllocator<i32>,
    ) {
        *(this as *mut __split_buffer_size_layout_88fd) = __split_buffer_size_layout_88fd::new(__a);
        if __cap > 0 {
            let allocation = __Cr___allocate_at_least_T_usize_45_a6fd3::<i32>(
                __split_buffer_size_layout_88fd::__get_allocator(this as *mut __split_buffer_size_layout_88fd),
                __cap,
            );
            __split_buffer_size_layout_88fd::__set_data(this as *mut __split_buffer_size_layout_88fd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_size_layout_88fd::__front_cap(this as *mut __split_buffer_size_layout_88fd).add(__start);
        __split_buffer_size_layout_88fd::__set_valid_range(this as *mut __split_buffer_size_layout_88fd, begin, begin);
        __split_buffer_size_layout_88fd::__set_capacity(this as *mut __split_buffer_size_layout_88fd, __cap);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2429b(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_88fd::__front_cap(this as *mut __split_buffer_size_layout_88fd).is_null() {
            allocator_traits::<RecyclingZoneAllocator<i32>>::__Cr_deallocate_T_T_usize_8f731(
                __split_buffer_size_layout_88fd::__get_allocator(this as *mut __split_buffer_size_layout_88fd),
                __split_buffer_size_layout_88fd::__front_cap(this as *mut __split_buffer_size_layout_88fd),
                __split_buffer_size_layout_88fd::capacity(this as *const __split_buffer_size_layout_88fd),
            );
        }
    }
}

impl __split_buffer_i32_9647 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: ZoneAllocator<i32>) {
        *(this as *mut __split_buffer_size_layout_a6f0) = __split_buffer_size_layout_a6f0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ZoneIntAllocator_cccf(
                __split_buffer_size_layout_a6f0::__get_allocator(this as *mut __split_buffer_size_layout_a6f0),
                __cap,
            );
            __split_buffer_size_layout_a6f0::__set_data(this as *mut __split_buffer_size_layout_a6f0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin =
            __split_buffer_size_layout_a6f0::__front_cap(this as *mut __split_buffer_size_layout_a6f0).add(__start);
        __split_buffer_size_layout_a6f0::__set_valid_range(this as *mut __split_buffer_size_layout_a6f0, begin, begin);
        __split_buffer_size_layout_a6f0::__set_capacity(this as *mut __split_buffer_size_layout_a6f0, __cap);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9c740(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a6f0::__front_cap(this as *mut __split_buffer_size_layout_a6f0).is_null() {}
    }
}

impl __Cr___split_buffer_03b59<u8> {
    #[inline]
    pub unsafe fn emplace_back_u8_ref(this: *mut Self, __args: *const u8) {
        let mut end = __split_buffer_size_layout_344a::end(this as *mut __split_buffer_size_layout_344a);
        if __split_buffer_size_layout_344a::__back_spare(this as *const __split_buffer_size_layout_344a) == 0 {
            if __split_buffer_size_layout_344a::__front_spare(this as *const __split_buffer_size_layout_344a) > 0 {
                let mut d =
                    __split_buffer_size_layout_344a::__front_spare(this as *const __split_buffer_size_layout_344a)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_fe517(
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a),
                    end,
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_344a::__set_valid_range(
                    this as *mut __split_buffer_size_layout_344a,
                    __split_buffer_size_layout_344a::begin(this as *mut __split_buffer_size_layout_344a)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_344a::capacity(
                        this as *const __split_buffer_size_layout_344a,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_7c5bb(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_ff967(
                    t,
                    move_iterator::<*mut u8>::new(__split_buffer_size_layout_344a::begin(
                        this as *mut __split_buffer_size_layout_344a,
                    )),
                    move_iterator::<*mut u8>::new(end),
                );
                __split_buffer_size_layout_344a::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_344a,
                    t as *mut __split_buffer_size_layout_344a,
                );
            }
        }
        allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_17111::<allocator<u8>, u8>(
            *__split_buffer_size_layout_344a::__get_allocator(this as *mut __split_buffer_size_layout_344a),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_344a::__set_sentinel(this as *mut __split_buffer_size_layout_344a, end);
    }
}

impl __Cr___split_buffer_03b59<ValType> {
    #[inline]
    pub unsafe fn emplace_back_ValType(this: *mut Self, __args: *mut ValType) {
        let mut end = __split_buffer_size_layout_6751::end(this as *mut __split_buffer_size_layout_6751);
        if __split_buffer_size_layout_6751::__back_spare(this as *const __split_buffer_size_layout_6751) == 0 {
            if __split_buffer_size_layout_6751::__front_spare(this as *const __split_buffer_size_layout_6751) > 0 {
                let mut d =
                    __split_buffer_size_layout_6751::__front_spare(this as *const __split_buffer_size_layout_6751)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = __Cr_move__T_T_T_118_aa873::<ValType>(
                    __split_buffer_size_layout_6751::begin(this as *mut __split_buffer_size_layout_6751),
                    end,
                    __split_buffer_size_layout_6751::begin(this as *mut __split_buffer_size_layout_6751)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_6751::__set_valid_range(
                    this as *mut __split_buffer_size_layout_6751,
                    __split_buffer_size_layout_6751::begin(this as *mut __split_buffer_size_layout_6751)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_6751::capacity(
                        this as *const __split_buffer_size_layout_6751,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::__Cr_ctor_usize_usize_T_32af3(
                    t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_6751::__get_allocator(this as *mut __split_buffer_size_layout_6751),
                );
                let _t = rt::guard(t);
                Self::__Cr___construct_at_end_T_T_789_23a3b(
                    t,
                    move_iterator::<*mut ValType>::new(__split_buffer_size_layout_6751::begin(
                        this as *mut __split_buffer_size_layout_6751,
                    )),
                    move_iterator::<*mut ValType>::new(end),
                );
                __split_buffer_size_layout_6751::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_6751,
                    t as *mut __split_buffer_size_layout_6751,
                );
            }
        }
        allocator_traits::<allocator<ValType>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<ValType>, ValType>(
            *__split_buffer_size_layout_6751::__get_allocator(this as *mut __split_buffer_size_layout_6751),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6751::__set_sentinel(this as *mut __split_buffer_size_layout_6751, end);
    }
}
