// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/gtest.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::cppgc::internal::caged_heap_local_data::AgeTable_Age;
use crate::include::cppgc::internal::gc_info::GCInfo;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{
    BasicMember_CompactableGCed_9dbc, BasicMember_const_GCed_a77d, MemberWithCustomBarrier,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate_Priority;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7, atomic_usize};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
    op_ge, op_ge_strong_ordering, op_le,
};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_9a7e5, shared_ptr};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, unique_ptr_PropertyIterator, unique_ptr_i32};
use crate::lib::__optional::comparison::{
    __Cr_op_eq_T_T_206_3472d, __Cr_op_eq_T_T_206_ee55d, __Cr_op_eq_T_nullopt_t_129_c3e91,
    __Cr_op_eq_T_nullopt_t_129_e9f71,
};
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_op_eq_T_T_441_422bd, pair};
use crate::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::lib::__vector::vector::{
    vector_BigO, vector_JsType, vector_SnapshotScopeId, vector_Tagged_Object, vector_pair_i32_i32, vector_string,
    vector_u16,
};
use crate::lib::array::{__Cr_array_b7f31, op_eq};
use crate::lib::ios::ios_base;
use crate::lib::map::map_i32_i32;
use crate::lib::set::{set_i32, set_usize, set_void_ptr};
use crate::lib::span::{__Cr_span_af3c9, span_const_i32_3};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::tuple::{
    tuple_ParameterType_i32, tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag, tuple_bool_bool, tuple_ce01,
    tuple_d5eb, tuple_i32_TestCaseData,
};
use crate::opaque::{GCEpochTag, StrongMemberTag};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::division_by_constant::MagicNumbersForDivision;
use crate::src::base::flags::Flags;
use crate::src::base::platform::platform::{Stack_StackSlot, op_eq_mutrtcvoid};
use crate::src::base::platform::time::{ThreadTicks, Time, TimeDelta, TimeTicks};
use crate::src::base::small_map::SmallMap_16a0_iterator;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::ThreadedListBase_Iterator_;
use crate::src::base::unique_array::{UniqueArray, op_eq_173};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::{
    AllocationSpace, BranchHint, ExtendedMapKind, LanguageMode, ParseRestriction, RequestedGCKind, ScopeType,
    VariableAllocationInfo,
};
use crate::src::compiler::backend::instruction::InstructionOperand_Kind;
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::common_operator::{
    DeoptimizeParameters, IfValueParameters, op_eq_DeoptimizeParameters, op_eq_IfValueParameters_ref,
    op_ne_DeoptimizeParameters,
};
use crate::src::compiler::frame_states::{FrameStateInfo, op_ne};
use crate::src::compiler::machine_operator::{StoreRepresentation, op_eq_StoreRepresentation};
use crate::src::compiler::node::{Node_Inputs_const_iterator, Node_Uses_const_iterator};
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::operator::Operator_Property;
use crate::src::compiler::simplified_operator::{ElementAccess, NumberOperationHint, op_eq_ElementAccess_ref};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::operations::{ChangeOp, ComparisonOp_Kind, LoadOp, LoadOp_Kind, Operation};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKey_i32_NoKeyData, SnapshotTable_Snapshot};
use crate::src::compiler::turboshaft::types::WordType;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job_State;
use crate::src::copies::lib::__optional::comparison::op_eq_i32_i32_0;
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::diagnostics::eh_frame::EhFrameConstants_DwarfEncodingSpecifiers;
use crate::src::flags::flags::FlagValue;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::hamt::HAMT_Iterator_;
use crate::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator, KnaMap_i32_KnaMap_i32_i32_4_4_iterator, KnaMap_i32_i32_4,
    maglev_KnaMap_InternalNode_a30cf,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::WeakArrayList;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::scope_info::ScopeInfo_Flags;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Number, Tagged_Object, Tagged_ReadOnly_Map,
    Tagged_ReadOnly_WeakArrayList, Tagged_Smi, internal_Tagged_c3d49,
};
use crate::src::runtime::runtime::Runtime_FunctionId;
use crate::src::sandbox::segmented_table::SegmentedTableBase_SegmentBase;
use crate::src::torque::source_positions::{LineAndColumn, SourcePosition};
use crate::src::wasm::baseline::liftoff_register::LiftoffRegList;
use crate::src::wasm::value_type::{
    CanonicalTypeIndex, GenericKind, HeapType, IndependentHeapType, IndependentValueType, ValueType,
};
use crate::src::wasm::wasm_module::{AddressType, CallTarget, WasmModule};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_Test;
use crate::test_::shared::copies::src::base::strong_alias::op_cmp;
use crate::test_::unittests::base::atomic_utils_unittest::TestFlag;
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTest_BasicTest_Test_TestBody_Elem, DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
};
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::base::threaded_list_unittest::{ThreadedListTestNode, ThreadedListTestNode_OtherTraits};
use crate::test_::unittests::compiler::common_operator_unittest::SharedOperator;
use crate::test_::unittests::compiler::simplified_operator_unittest::PureOperator;
use crate::test_::unittests::compiler::turboshaft::loop_unrolling_analyzer_unittest::{BoundedLoop, BoundedPartialLoop};
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{Slices, op_le_Word32Type, op_le_Word64Type};
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::include::cppgc::member::{
    op_eq_CompactableGCed_c2e9, op_eq_CompactableGCed_e623, op_eq_GCed_8c60, op_ne_CompactableGCed_3237,
};
use crate::test_::unittests::copies::include::cppgc::persistent::op_eq_SuperClass_2751;
use crate::test_::unittests::copies::include::v8_traced_handle::{op_eq_Object, op_ne_Object};
use crate::test_::unittests::copies::lib::__optional::comparison::{op_eq_u32_usize_0, op_eq_usize_usize_0};
use crate::test_::unittests::copies::lib::__utility::pair::op_eq_u32_u8_u32_u8;
use crate::test_::unittests::copies::lib::__vector::comparison::{op_eq_Tagged_Object_6db0, op_eq_pair_i32_i32_4880};
use crate::test_::unittests::copies::lib::map::op_eq_i32_i32_less_i32_721c;
use crate::test_::unittests::copies::lib::set::{
    op_eq_i32_less_i32_allocator_i32, op_eq_usize_less_usize_allocator_usize, op_eq_void_ptr_1aea,
};
use crate::test_::unittests::copies::src::base::platform::platform::op_cmp_void_ptr;
use crate::test_::unittests::copies::src::base::unique_array::op_eq_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonFailureMessage_13c6, FormatForComparisonFailureMessage_1514,
    FormatForComparisonFailureMessage_1e19, FormatForComparisonFailureMessage_291f,
    FormatForComparisonFailureMessage_2a47, FormatForComparisonFailureMessage_3e2f,
    FormatForComparisonFailureMessage_48f6, FormatForComparisonFailureMessage_4e03,
    FormatForComparisonFailureMessage_642b, FormatForComparisonFailureMessage_8f32,
    FormatForComparisonFailureMessage_9e73, FormatForComparisonFailureMessage_AddressRegion_AddressRegion,
    FormatForComparisonFailureMessage_AddressingMode_AddressingMode,
    FormatForComparisonFailureMessage_AllocationSpace_AllocationSpace,
    FormatForComparisonFailureMessage_ArchOpcode_ArchOpcode, FormatForComparisonFailureMessage_BlockIndex_BlockIndex,
    FormatForComparisonFailureMessage_BranchHint_BranchHint, FormatForComparisonFailureMessage_Bytecode_Bytecode,
    FormatForComparisonFailureMessage_ElementAccess_ElementAccess,
    FormatForComparisonFailureMessage_ElementsKind_ElementsKind,
    FormatForComparisonFailureMessage_ExtendedMapKind_ExtendedMapKind,
    FormatForComparisonFailureMessage_FlagValue_u32_f64,
    FormatForComparisonFailureMessage_FlagsCondition_FlagsCondition,
    FormatForComparisonFailureMessage_FlagsMode_FlagsMode, FormatForComparisonFailureMessage_Flags_Flags,
    FormatForComparisonFailureMessage_Foo_ptr_const_void_ptr,
    FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo,
    FormatForComparisonFailureMessage_FunctionId_FunctionId,
    FormatForComparisonFailureMessage_GCInfo_array_GCInfo_array,
    FormatForComparisonFailureMessage_IndependentHeapType_ValueType,
    FormatForComparisonFailureMessage_IndependentValueType_ValueType,
    FormatForComparisonFailureMessage_InstanceType_InstanceType, FormatForComparisonFailureMessage_Kind_Kind,
    FormatForComparisonFailureMessage_LanguageMode_LanguageMode,
    FormatForComparisonFailureMessage_LiftoffRegList_LiftoffRegList,
    FormatForComparisonFailureMessage_MachineType_MachineType, FormatForComparisonFailureMessage_OpIndex_OpIndex,
    FormatForComparisonFailureMessage_OperandScale_OperandScale,
    FormatForComparisonFailureMessage_ParseRestriction_05d9, FormatForComparisonFailureMessage_SourceLocation_bool,
    FormatForComparisonFailureMessage_SourcePosition_SourcePosition,
    FormatForComparisonFailureMessage_Tagged_Number_Tagged_Smi, FormatForComparisonFailureMessage_Time_Time,
    FormatForComparisonFailureMessage_Vector_const_i8_Vector_const_i8,
    FormatForComparisonFailureMessage_Vector_const_u8_5174, FormatForComparisonFailureMessage_WriteBarrierKind_bf48,
    FormatForComparisonFailureMessage_a025, FormatForComparisonFailureMessage_ae45,
    FormatForComparisonFailureMessage_array_i8_4_array_i8_4, FormatForComparisonFailureMessage_atomic_usize_u32,
    FormatForComparisonFailureMessage_b6cb, FormatForComparisonFailureMessage_b8b7,
    FormatForComparisonFailureMessage_bd9f, FormatForComparisonFailureMessage_bdee,
    FormatForComparisonFailureMessage_c16e, FormatForComparisonFailureMessage_ca34,
    FormatForComparisonFailureMessage_cf66, FormatForComparisonFailureMessage_const_i8_ptr_string,
    FormatForComparisonFailureMessage_d485, FormatForComparisonFailureMessage_dcaa,
    FormatForComparisonFailureMessage_e082, FormatForComparisonFailureMessage_e184,
    FormatForComparisonFailureMessage_fn_fn, FormatForComparisonFailureMessage_i64_i64,
    FormatForComparisonFailureMessage_i8_ptr_string, FormatForComparisonFailureMessage_map_i32_i32_map_i32_i32,
    FormatForComparisonFailureMessage_optional_i32_i32, FormatForComparisonFailureMessage_optional_string_nullopt_t,
    FormatForComparisonFailureMessage_pair_u32_u8_pair_u32_u8, FormatForComparisonFailureMessage_set_i32_set_i32,
    FormatForComparisonFailureMessage_set_usize_set_usize, FormatForComparisonFailureMessage_set_void_ptr_set_void_ptr,
    FormatForComparisonFailureMessage_u32_u32, FormatForComparisonFailureMessage_u64_u64,
    FormatForComparisonFailureMessage_unique_ptr_i32_mutrtcvoid, FormatForComparisonFailureMessage_usize_usize,
    FormatForComparisonFailureMessage_vector_string_vector_string,
    FormatForComparisonFailureMessage_vector_u16_vector_u16, FormatForComparisonFailureMessage_vector_u32_vector_u32,
    FormatForComparisonFailureMessage_vector_u8_vector_u8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GTest_TestAdaptor;
use crate::test_::unittests::execution::microtask_queue_unittest::MicrotaskQueueTestConfig;
use crate::test_::unittests::flags::flag_definitions_unittest::FlagAndName;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::heap_unittest::Foo;
use crate::test_::unittests::heap::cppgc::member_unittest::{CustomWriteBarrierPolicy, GCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::{SnapshotScopeId, SnapshotSourceScopeData};
use crate::test_::unittests::wasm::trap_handler_native_unittest::TrapHandlerStyle;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::test_::unittests::zone::zone_compact_set_unittest::HandleLike;
use crate::third_party::fuzztest::src::fuzztest::internal::googletest_adaptor::{
    GTest_TestAdaptor, RegisterFuzzTestAsGTest_Lambda,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperEQ_void_ptr_void_ptr, CmpHelperOpFailure_isize_i32, CmpHelperOpFailure_void_ptr_ref, EqHelper,
    RegisterTest_FactoryImpl, RegisterTest_FactoryImpl_vtable, ScopedTrace, Test, TestInfo, TestWithParam_vtable,
    WithParamInterface, WithParamInterface_vtable, internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_16eff,
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_46ce9, internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967,
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_f29ab, internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_85e77,
    internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_1df3b,
    internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851,
    internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_85ef3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonFailureMessage_Flags_Property_u8_ref, FormatForComparisonFailureMessage_ScopeType_ref,
    FormatForComparisonFailureMessage_StackSlot_ref, FormatForComparisonFailureMessage_Tagged_Object_ref,
    FormatForComparisonFailureMessage_Tagged_Smi_ref, FormatForComparisonFailureMessage_ValueType_ref,
    FormatForComparisonFailureMessage_Value_ref, FormatForComparisonFailureMessage_Vector_const_i32_ref,
    FormatForComparisonFailureMessage_Vector_i32_ref, FormatForComparisonFailureMessage_bool_ref,
    FormatForComparisonFailureMessage_f64_ref, FormatForComparisonFailureMessage_fn_ref_T_465,
    FormatForComparisonFailureMessage_fn_ref_fn_ref_465, FormatForComparisonFailureMessage_i16_ref,
    FormatForComparisonFailureMessage_i32_array_ref, FormatForComparisonFailureMessage_i32_ref,
    FormatForComparisonFailureMessage_i8_array_ref_T_465,
    FormatForComparisonFailureMessage_i8_array_ref_string_ref_465,
    FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465, FormatForComparisonFailureMessage_nullopt_t_ref,
    FormatForComparisonFailureMessage_optional_usize_ref, FormatForComparisonFailureMessage_string_ref,
    FormatForComparisonFailureMessage_string_view_ref, FormatForComparisonFailureMessage_u16_ref,
    FormatForComparisonFailureMessage_u32_ref, FormatForComparisonFailureMessage_u8_array_ref,
    FormatForComparisonFailureMessage_u8_ref, FormatForComparisonFailureMessage_usize_ref,
    internal_FormatForComparisonFailureMessage_T_T_465_1868b, internal_FormatForComparisonFailureMessage_T_T_465_1f887,
    internal_FormatForComparisonFailureMessage_T_T_465_22d15, internal_FormatForComparisonFailureMessage_T_T_465_2a659,
    internal_FormatForComparisonFailureMessage_T_T_465_3bfab, internal_FormatForComparisonFailureMessage_T_T_465_403c5,
    internal_FormatForComparisonFailureMessage_T_T_465_7fbcb, internal_FormatForComparisonFailureMessage_T_T_465_cbf3d,
    internal_FormatForComparisonFailureMessage_T_T_465_d78c5, internal_FormatForComparisonFailureMessage_T_T_465_d99df,
    internal_FormatForComparisonFailureMessage_T_T_465_e151d, internal_FormatForComparisonFailureMessage_T_T_465_fae6f,
    internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1,
    internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457,
    internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b,
    internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613,
    internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985,
    internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85,
    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f,
    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FloatingPoint, SuiteApiResolver, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTEST_FATAL, GTestLog};
use crate::third_party::googletest::src::googletest::src::gtest::{
    EqFailure, IsTrue, MakeAndRegisterTestInfo, StringStreamToString,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{AssertionFailure, AssertionSuccess};

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperEQ. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn CmpHelperEQFailure_bool_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_bool_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<bool>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_bool_SourceLocation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const SourceLocation,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_bool_ref::<SourceLocation>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_SourceLocation_bool(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i8,
    rhs: *const *mut i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1::<i8>(t_1.p(), *lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1::<i8>(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1379_eaa29(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613::<i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613::<i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_array_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; 1],
    rhs: *const *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i8_array_ref_T_465::<1, *const i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<[i8; 1]>(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_i8_ptr_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<*const i8>(t_1.p(), *lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<*const i8>(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_i8_ptr_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_const_i8_ptr_string(t_1.p(), *lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_string_ref::<*const i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_i8_ptr_string_view(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const basic_string_view<i8, char_traits_i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<basic_string_view<i8, char_traits_i8>>(
            t_1.p(),
            *lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_string_view_ref::<*const i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_i32_ptr_i32_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i32,
    rhs: *const [i32; 3],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_1868b::<i32, [i32; 3]>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_array_ref::<*const i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_u8_ptr_const_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985::<*const u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985::<*const u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *mut u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985::<*mut u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*const u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const rt::c_void,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*const rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*const rt::c_void>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_const_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const rt::c_void,
    rhs: *const Stack_StackSlot,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<Stack_StackSlot>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_StackSlot_ref::<*const rt::c_void>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_15e2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut CompactableGCed,
    rhs: *const BasicMember_CompactableGCed_9dbc,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<
            CompactableGCed,
            *const BasicMember_CompactableGCed_9dbc,
        >(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_642b(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Foo_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Foo,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Foo_ptr_const_void_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*mut Foo>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_d93b(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember_CompactableGCed_9dbc,
    rhs: *const *mut CompactableGCed,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_642b(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_403c5::<
                    CompactableGCed,
                    *const BasicMember_CompactableGCed_9dbc,
                >(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_cf07(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    rhs: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_c16e(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_2a47(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_SentinelPointer_0fbd(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const MemberWithCustomBarrier,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_2a659::<SentinelPointer, MemberWithCustomBarrier>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_7fbcb::<
                    GCed,
                    StrongMemberTag,
                    CustomWriteBarrierPolicy,
                    SentinelPointer,
                >(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_ptr_i32_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i32,
    rhs: *const [i32; 3],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<i32, *const [i32; 3]>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_array_ref::<*mut i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const f64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<f64>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_ref::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<i16>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i16_ref::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_optional_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const __Cr_optional_15d95<i32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<__Cr_optional_15d95<i32>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_optional_i32_i32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u8_ref::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<u16>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u16_ref::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i64_i64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i64,
    rhs: *const i64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i64_i64(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i64_i64(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_isize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_ref::<isize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i16_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<i16>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i16_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i16_ref::<i16>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i16_ref::<i16>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1379_103f9(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b::<i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ref_T_465_3d12b::<i8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_array_i8_4_array_i8_4(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_array_b7f31<i8, 4>,
    rhs: *const __Cr_array_b7f31<i8, 4>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_array_i8_4_array_i8_4(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_array_i8_4_array_i8_4(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_map_i32_i32_map_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const map_i32_i32,
    rhs: *const map_i32_i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_map_i32_i32_map_i32_i32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_map_i32_i32_map_i32_i32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_nullopt_t_optional_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const __Cr_optional_15d95<usize>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_nullopt_t_ref::<__Cr_optional_15d95<usize>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_optional_usize_ref::<nullopt_t>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_optional_string_nullopt_t(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional_string,
    rhs: *const nullopt_t,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_optional_string_nullopt_t(t_1.p(), lhs, *rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_nullopt_t_ref::<optional_string>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_optional_usize_nullopt_t(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<usize>,
    rhs: *const nullopt_t,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_optional_usize_ref::<nullopt_t>(t_1.p(), lhs, *rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_nullopt_t_ref::<__Cr_optional_15d95<usize>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_optional_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<usize>,
    rhs: *const usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_optional_usize_ref::<*const usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_ref::<__Cr_optional_15d95<usize>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_2a65(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<u8>,
    rhs: *const nullopt_t,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_d78c5::<RequestedGCKind, nullopt_t>(t_1.p(), lhs, *rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_nullopt_t_ref::<__Cr_optional_15d95<u8>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_pair_u32_u8_pair_u32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<u32, u8>,
    rhs: *const pair<u32, u8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_pair_u32_u8_pair_u32_u8(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_pair_u32_u8_pair_u32_u8(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_87fa(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<i32, i32>,
    rhs: *const pair<i32, i32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ae45(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ae45(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_set_i32_set_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_i32,
    rhs: *const set_i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_set_i32_set_i32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_set_i32_set_i32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_set_usize_set_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_usize,
    rhs: *const set_usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_set_usize_set_usize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_set_usize_set_usize(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_set_void_ptr_set_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_void_ptr,
    rhs: *const set_void_ptr,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_set_void_ptr_set_void_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_set_void_ptr_set_void_ptr(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_string_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const *mut i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_string_ref::<*mut i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i8_ptr_string(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_string_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_string_ref::<*const i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_const_i8_ptr_string(t_2.p(), *rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_string_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_string_ref::<basic_string<i8>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_string_ref::<basic_string<i8>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_string_view_i8_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string_view<i8, char_traits_i8>,
    rhs: *const [i8; 16],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_string_view_ref::<[i8; 16]>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i8_array_ref_T_465::<16, basic_string_view<i8, char_traits_i8>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ca15(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_pair_i32_i32,
    rhs: *const vector_pair_i32_i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_13c6(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_13c6(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_vector_string_vector_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_string,
    rhs: *const vector_string,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_vector_string_vector_string(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_vector_string_vector_string(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_vector_u8_vector_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_JsType,
    rhs: *const vector_JsType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_vector_u8_vector_u8(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_vector_u8_vector_u8(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_vector_u32_vector_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_BigO,
    rhs: *const vector_BigO,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_vector_u32_vector_u32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_vector_u32_vector_u32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_vector_u16_vector_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_u16,
    rhs: *const vector_u16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_vector_u16_vector_u16(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_vector_u16_vector_u16(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_31df(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_SnapshotScopeId,
    rhs: *const vector_SnapshotScopeId,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_1e19(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_1e19(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ae46(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_Tagged_Object,
    rhs: *const vector_Tagged_Object,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_9e73(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_9e73(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_ptr_const_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*const u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985::<*mut u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_ptr_mutrtcvoid(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *mut u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_ref::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u8_ref::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_ref::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_ref::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_ref::<usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_ref::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u8_array_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; 17],
    rhs: *const *mut u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_array_ref::<17, *mut u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<[u8; 17]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const f64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<f64>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_ref::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const isize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<isize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_atomic_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const atomic_usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<atomic_usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_atomic_usize_u32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_optional_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const __Cr_optional_15d95<usize>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<__Cr_optional_15d95<usize>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_optional_usize_ref::<*const u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u8_ref::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u64_u64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u64,
    rhs: *const u64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u64_u64(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u64_u64(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_usize_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_usize_ref::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u8_ref::<usize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u16_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<u16>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u16_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u16_ref::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_ref::<u16>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u16_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u16_ref::<u16>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u16_ref::<u16>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_AddressRegion_AddressRegion(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressRegion,
    rhs: *const AddressRegion,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_AddressRegion_AddressRegion(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_AddressRegion_AddressRegion(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_d2cc(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<u8>,
    rhs: *const Flags<u8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Flags_Property_u8_ref::<Flags<u8>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Flags_Property_u8_ref::<Flags<u8>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_f606(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<u32>,
    rhs: *const MagicNumbersForDivision<u32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_e184(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_e184(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_5e50(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<usize>,
    rhs: *const MagicNumbersForDivision<usize>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_cf66(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_cf66(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_StackSlot_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Stack_StackSlot,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_StackSlot_ref::<*const rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<Stack_StackSlot>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Time_Time(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Time,
    rhs: *const Time,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Time_Time(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Time_Time(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Vector_const_i8_Vector_const_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<i8>,
    rhs: *const base_Vector_d161b<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Vector_const_i8_Vector_const_i8(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Vector_const_i8_Vector_const_i8(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Vector_const_i32_b66c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<i32>,
    rhs: *const base_Vector_d161b<i32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Vector_const_i32_ref::<base_Vector_d161b<i32>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Vector_const_i32_ref::<base_Vector_d161b<i32>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Vector_const_u8_2e6c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<u8>,
    rhs: *const UniqueArray<u8, *const u8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Vector_const_u8_5174(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_2a659::<
                    UniqueArray<u8, *const u8>,
                    base_Vector_d161b<u8>,
                >(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Vector_i32_Vector_const_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_02473<i32>,
    rhs: *const base_Vector_d161b<i32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Vector_i32_ref::<base_Vector_d161b<i32>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Vector_const_i32_ref::<base_Vector_02473<i32>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Vector_i32_Vector_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_02473<i32>,
    rhs: *const base_Vector_02473<i32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Vector_i32_ref::<base_Vector_02473<i32>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Vector_i32_ref::<base_Vector_02473<i32>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_AllocationSpace_AllocationSpace(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AllocationSpace,
    rhs: *const AllocationSpace,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_AllocationSpace_AllocationSpace(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_AllocationSpace_AllocationSpace(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_875f(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AtomicMemoryOrder,
    rhs: *const AtomicMemoryOrder,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_bdee(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_bdee(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_BranchHint_BranchHint(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BranchHint,
    rhs: *const BranchHint,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_BranchHint_BranchHint(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_BranchHint_BranchHint(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_DwarfEncodingSpecifiers_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const EhFrameConstants_DwarfEncodingSpecifiers,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_e151d::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u8_ref::<EhFrameConstants_DwarfEncodingSpecifiers>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ElementsKind_ElementsKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementsKind,
    rhs: *const ElementsKind,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ElementsKind_ElementsKind(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ElementsKind_ElementsKind(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ExtendedMapKind_ExtendedMapKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExtendedMapKind,
    rhs: *const ExtendedMapKind,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ExtendedMapKind_ExtendedMapKind(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ExtendedMapKind_ExtendedMapKind(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_FlagValue_u32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagValue<u32>,
    rhs: *const f64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_FlagValue_u32_f64(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_ref::<FlagValue<u32>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_b5ed(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FunctionSyntaxKind,
    rhs: *const FunctionSyntaxKind,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ca34(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ca34(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_InstanceType_InstanceType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InstanceType,
    rhs: *const InstanceType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_InstanceType_InstanceType(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_InstanceType_InstanceType(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_LanguageMode_LanguageMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LanguageMode,
    rhs: *const LanguageMode,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_LanguageMode_LanguageMode(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_LanguageMode_LanguageMode(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_349c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineRepresentation,
    rhs: *const MachineRepresentation,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_291f(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_291f(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_MachineType_MachineType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineType,
    rhs: *const MachineType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_MachineType_MachineType(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_MachineType_MachineType(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ParseRestriction_7801(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ParseRestriction,
    rhs: *const ParseRestriction,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ParseRestriction_05d9(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ParseRestriction_05d9(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_FunctionId_FunctionId(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Runtime_FunctionId,
    rhs: *const Runtime_FunctionId,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_FunctionId_FunctionId(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_FunctionId_FunctionId(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Flags_Flags(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeInfo_Flags,
    rhs: *const ScopeInfo_Flags,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Flags_Flags(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Flags_Flags(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ScopeType_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ScopeType_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<ScopeType>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ScopeType_ScopeType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const ScopeType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ScopeType_ref::<ScopeType>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ScopeType_ref::<ScopeType>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_eb4a(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_HeapObject,
    rhs: *const Tagged_HeapObject,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_8f32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_8f32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Tagged_Map_Tagged_ReadOnly_Map(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const internal_Tagged_c3d49<Map>,
    rhs: *const Tagged_ReadOnly_Map,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_22d15::<Map, Tagged_ReadOnly_Map>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_cbf3d::<Map, internal_Tagged_c3d49<Map>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Tagged_Object_Tagged_Object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const Tagged_Object,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Tagged_Object_ref::<Tagged_Object>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Tagged_Object_ref::<Tagged_Object>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Tagged_Object_Tagged_Smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const Tagged_Smi,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Tagged_Object_ref::<Tagged_Smi>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Tagged_Smi_ref::<Tagged_Object>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_2272(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_ReadOnly_WeakArrayList,
    rhs: *const Tagged_Object,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_cbf3d::<WeakArrayList, Tagged_Object>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Tagged_Object_ref::<Tagged_ReadOnly_WeakArrayList>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Tagged_Smi_Tagged_Smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Smi,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Tagged_Smi_ref::<Tagged_Smi>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Tagged_Smi_ref::<Tagged_Smi>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Tagged_Smi_Tagged_Number(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Number,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Tagged_Smi_ref::<Tagged_Number>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Tagged_Number_Tagged_Smi(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_c9c7(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VariableAllocationInfo,
    rhs: *const VariableAllocationInfo,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_b6cb(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_b6cb(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_AddressingMode_AddressingMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressingMode,
    rhs: *const AddressingMode,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_AddressingMode_AddressingMode(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_AddressingMode_AddressingMode(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ArchOpcode_ArchOpcode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ArchOpcode,
    rhs: *const ArchOpcode,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ArchOpcode_ArchOpcode(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ArchOpcode_ArchOpcode(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_9998(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DeoptimizeParameters,
    rhs: *const DeoptimizeParameters,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_3e2f(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_3e2f(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ElementAccess_ElementAccess(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementAccess,
    rhs: *const ElementAccess,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ElementAccess_ElementAccess(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ElementAccess_ElementAccess(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_FlagsCondition_FlagsCondition(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsCondition,
    rhs: *const FlagsCondition,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_FlagsCondition_FlagsCondition(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_FlagsCondition_FlagsCondition(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_FlagsMode_FlagsMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsMode,
    rhs: *const FlagsMode,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_FlagsMode_FlagsMode(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_FlagsMode_FlagsMode(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_FrameStateInfo_FrameStateInfo(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FrameStateInfo,
    rhs: *const FrameStateInfo,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_1489(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IfValueParameters,
    rhs: *const IfValueParameters,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_b8b7(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_b8b7(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Value_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcode_Value,
    rhs: *const u16,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Value_ref::<u16>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u16_ref::<IrOpcode_Value>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Value_Value(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcode_Value,
    rhs: *const IrOpcode_Value,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Value_ref::<IrOpcode_Value>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Value_ref::<IrOpcode_Value>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_1b7e(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const NumberOperationHint,
    rhs: *const NumberOperationHint,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_d485(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_d485(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Property_Flags_Property_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Operator_Property,
    rhs: *const Flags<u8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_e151d::<Flags<u8>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Flags_Property_u8_ref::<Operator_Property>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_7f0f(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StoreRepresentation,
    rhs: *const StoreRepresentation,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_48f6(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_48f6(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_5947(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WasmTypeCheckConfig,
    rhs: *const WasmTypeCheckConfig,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_dcaa(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_dcaa(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_WriteBarrierKind_3172(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WriteBarrierKind,
    rhs: *const WriteBarrierKind,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_WriteBarrierKind_bf48(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_WriteBarrierKind_bf48(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_BlockIndex_BlockIndex(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BlockIndex,
    rhs: *const BlockIndex,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_BlockIndex_BlockIndex(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_BlockIndex_BlockIndex(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Kind_Kind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ComparisonOp_Kind,
    rhs: *const ComparisonOp_Kind,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Kind_Kind(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Kind_Kind(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_e54d(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MemoryRepresentation,
    rhs: *const MemoryRepresentation,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_bd9f(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_bd9f(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_OpIndex_OpIndex(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OpIndex,
    rhs: *const OpIndex,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_OpIndex_OpIndex(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_OpIndex_OpIndex(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_a383(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const RegisterRepresentation,
    rhs: *const RegisterRepresentation,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_1514(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_1514(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Bytecode_Bytecode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Bytecode,
    rhs: *const Bytecode,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Bytecode_Bytecode(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Bytecode_Bytecode(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_OperandScale_OperandScale(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OperandScale,
    rhs: *const OperandScale,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_OperandScale_OperandScale(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_OperandScale_OperandScale(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_SourcePosition_SourcePosition(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SourcePosition,
    rhs: *const SourcePosition,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_SourcePosition_SourcePosition(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_SourcePosition_SourcePosition(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_030d(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CanonicalTypeIndex,
    rhs: *const CanonicalTypeIndex,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_e082(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_e082(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_IndependentHeapType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentHeapType,
    rhs: *const ValueType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_IndependentHeapType_ValueType(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ValueType_ref::<IndependentHeapType>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_IndependentValueType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentValueType,
    rhs: *const ValueType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_IndependentValueType_ValueType(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ValueType_ref::<IndependentValueType>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_LiftoffRegList_LiftoffRegList(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LiftoffRegList,
    rhs: *const LiftoffRegList,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_LiftoffRegList_LiftoffRegList(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_LiftoffRegList_LiftoffRegList(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ValueType_IndependentHeapType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const IndependentHeapType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ValueType_ref::<IndependentHeapType>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_IndependentHeapType_ValueType(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ValueType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const ValueType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_ValueType_ref::<ValueType>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ValueType_ref::<ValueType>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_a9d05(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_fn_ref_fn_ref_465::<*const Option<unsafe fn(*mut Visitor, *const rt::c_void)>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_fn_ref_fn_ref_465::<
                    *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
                >(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_bcbbd(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<unsafe fn(*mut rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut rt::c_void)>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_fn_ref_T_465::<Option<unsafe fn(*mut rt::c_void)>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_fn_ref_T_465::<Option<unsafe fn(*mut rt::c_void)>>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_90330(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_fn_fn(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_fn_ref_fn_ref_465::<Option<unsafe fn(*mut Visitor, *const rt::c_void)>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*const rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*mut rt::c_void>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn internal_CmpHelperEQ_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1396_5b558(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    rhs: *const DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
) {
    if DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
        DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1396_914a0(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    rhs: *const DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
) {
    if DoublyThreadedListTest_BasicTest_Test_TestBody_Elem::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
        DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_bool_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_bool_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_bool_SourceLocation(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const SourceLocation,
) {
    if *lhs == (*rhs).to_bool() {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_bool_SourceLocation(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i8,
    rhs: *const *mut i8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1396_af2eb(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1379_eaa29(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_i8_array_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; 1],
    rhs: *const *const i8,
) {
    if lhs as *const i8 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_array_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_i8_ptr_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const *const i8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_i8_ptr_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_i8_ptr_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const basic_string<i8>,
) {
    if op_eq_i8_char_traits_i8_allocator_i8(rhs, *lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_i8_ptr_string(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_i8_ptr_string_view(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i8,
    rhs: *const basic_string_view<i8, char_traits_i8>,
) {
    if op_eq_i8_char_traits_i8_1(*rhs, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*lhs)) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_i8_ptr_string_view(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_i32_ptr_i32_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const i32,
    rhs: *const [i32; 3],
) {
    if *lhs == rhs as *const i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_i32_ptr_i32_array(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_u8_ptr_const_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *const u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_u8_ptr_const_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const u8,
    rhs: *const *mut u8,
) {
    if *lhs == *rhs as *const u8 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_LoadOp_ptr_Operation_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const LoadOp,
    rhs: *const *mut Operation,
) {
    if &raw const (**lhs).base.base == *rhs as *const Operation {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_16eff::<LoadOp, Operation>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_const_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const rt::c_void,
    rhs: *const *const rt::c_void,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_void_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const rt::c_void,
    rhs: *const Stack_StackSlot,
) {
    if *lhs == (*rhs).to_void_ptr() as *const rt::c_void {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_const_void_ptr_StackSlot(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_89b0(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut CompactableGCed,
    rhs: *const BasicMember_CompactableGCed_9dbc,
) {
    if op_eq_CompactableGCed_e623(*lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_15e2(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Foo_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Foo,
    rhs: *const *const rt::c_void,
) {
    if rt::load_volatile::<*mut Foo>(lhs) as *const rt::c_void == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Foo_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_4971(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember_CompactableGCed_9dbc,
    rhs: *const *mut CompactableGCed,
) {
    if op_eq_CompactableGCed_c2e9(lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_d93b(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_2513(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    rhs: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) {
    if op_eq_SuperClass_2751(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_cf07(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_SentinelPointer_28ed(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const MemberWithCustomBarrier,
) {
    if op_eq_GCed_8c60(*lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_SentinelPointer_0fbd(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_ptr_i32_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut i32,
    rhs: *const [i32; 3],
) {
    if *lhs as *const i32 == rhs as *const i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_ptr_i32_array(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i16,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_i16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_optional_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const __Cr_optional_15d95<i32>,
) {
    if op_eq_i32_i32_0(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_optional_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u8,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u16,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i64_i64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i64,
    rhs: *const i64,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i64_i64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_isize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const u32,
) {
    if *lhs == *rhs as isize {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_isize_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i16_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i16_i16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i16,
    rhs: *const i16,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i16_i16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1396_a5260(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i8,
    rhs: *const i8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1379_103f9(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_array_i8_4_array_i8_4(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_array_b7f31<i8, 4>,
    rhs: *const __Cr_array_b7f31<i8, 4>,
) {
    if op_eq::<i8, 4>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_array_i8_4_array_i8_4(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_atomic_State_State(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_atomic_d82f7<i32>,
    rhs: *const LazyCompileDispatcher_Job_State,
) {
    if <__Cr___atomic_base_65f19<i32>>::to_State(lhs as *const __Cr___atomic_base_65f19<i32>) == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<__Cr_atomic_d82f7<i32>, LazyCompileDispatcher_Job_State>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_map_i32_i32_map_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const map_i32_i32,
    rhs: *const map_i32_i32,
) {
    if op_eq_i32_i32_less_i32_721c(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_map_i32_i32_map_i32_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_nullopt_t_optional_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const __Cr_optional_15d95<usize>,
) {
    if __Cr_op_eq_T_nullopt_t_129_c3e91::<usize>(*rhs, *lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_nullopt_t_optional_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_optional_string_nullopt_t(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const optional_string,
    rhs: *const nullopt_t,
) {
    if __Cr_op_eq_T_nullopt_t_129_e9f71::<basic_string<i8>>(lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_optional_string_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_optional_usize_nullopt_t(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<usize>,
    rhs: *const nullopt_t,
) {
    if __Cr_op_eq_T_nullopt_t_129_c3e91::<usize>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_optional_usize_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_optional_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<usize>,
    rhs: *const usize,
) {
    if op_eq_usize_usize_0(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_optional_usize_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_optional_Priority_Priority(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<i32>,
    rhs: *const Isolate_Priority,
) {
    if __Cr_op_eq_T_T_206_3472d(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_46ce9::<Isolate_Priority>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_7c28(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<u8>,
    rhs: *const nullopt_t,
) {
    if __Cr_op_eq_T_nullopt_t_129_c3e91::<RequestedGCKind>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_2a65(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_1dcb(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<u8>,
    rhs: *const RequestedGCKind,
) {
    if __Cr_op_eq_T_T_206_ee55d(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_46ce9::<RequestedGCKind>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_pair_u32_u8_pair_u32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<u32, u8>,
    rhs: *const pair<u32, u8>,
) {
    if op_eq_u32_u8_u32_u8(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_pair_u32_u8_pair_u32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_5bd0(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const pair<i32, i32>,
    rhs: *const pair<i32, i32>,
) {
    if __Cr_op_eq_T_T_441_422bd(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_87fa(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_set_i32_set_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_i32,
    rhs: *const set_i32,
) {
    if op_eq_i32_less_i32_allocator_i32(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_set_i32_set_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_set_usize_set_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_usize,
    rhs: *const set_usize,
) {
    if op_eq_usize_less_usize_allocator_usize(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_set_usize_set_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_set_void_ptr_set_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const set_void_ptr,
    rhs: *const set_void_ptr,
) {
    if op_eq_void_ptr_1aea(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_set_void_ptr_set_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_span_const_i32_3_UniqueArray_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const span_const_i32_3,
    rhs: *const UniqueArray<i32>,
) {
    if op_eq_i32(rhs, __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_468_d3d23(*lhs)) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<span_const_i32_3, UniqueArray<i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_string_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const *mut i8,
) {
    if op_eq_i8_char_traits_i8_allocator_i8(lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_string_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_string_const_i8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const *const i8,
) {
    if op_eq_i8_char_traits_i8_allocator_i8(lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_string_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_string_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const basic_string<i8>,
) {
    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_string_string(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_string_view_i8_array(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string_view<i8, char_traits_i8>,
    rhs: *const [i8; 16],
) {
    if op_eq_i8_char_traits_i8_1(*lhs, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(rhs as *const i8))
    {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_string_view_i8_array(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_1174(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_pair_i32_i32,
    rhs: *const vector_pair_i32_i32,
) {
    if op_eq_pair_i32_i32_4880(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ca15(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_vector_string_vector_string(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_string,
    rhs: *const vector_string,
) {
    if op_eq_string_allocator_string(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_vector_string_vector_string(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_vector_u8_vector_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_JsType,
    rhs: *const vector_JsType,
) {
    if crate::lib::__vector::comparison::op_eq::<u8>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_vector_u8_vector_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_vector_u32_vector_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_BigO,
    rhs: *const vector_BigO,
) {
    if crate::lib::__vector::comparison::op_eq::<u32>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_vector_u32_vector_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_vector_u16_vector_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_u16,
    rhs: *const vector_u16,
) {
    if crate::lib::__vector::comparison::op_eq::<u16>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_vector_u16_vector_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_d803(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_SnapshotScopeId,
    rhs: *const vector_SnapshotScopeId,
) {
    if crate::lib::__vector::comparison::op_eq::<SnapshotScopeId>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_31df(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_d059(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const vector_Tagged_Object,
    rhs: *const vector_Tagged_Object,
) {
    if op_eq_Tagged_Object_6db0(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ae46(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_ptr_const_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *const u8,
) {
    if *lhs as *const u8 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_ptr_const_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_ptr_mutrtcvoid(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *mut rt::c_void,
) {
    if (*lhs).is_null() {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_ptr_mutrtcvoid(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut u8,
    rhs: *const *mut u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u32,
) {
    if *lhs as u32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const usize,
) {
    if *lhs as usize == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u8_array_u8_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; 17],
    rhs: *const *mut u8,
) {
    if lhs as *const u8 == *rhs as *const u8 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_array_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const isize,
) {
    if *lhs as isize == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_isize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_atomic_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const atomic_usize,
) {
    if *lhs as usize == <__Cr___atomic_base_65f19<usize>>::to_usize(rhs as *const __Cr___atomic_base_65f19<usize>) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_atomic_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_optional_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const __Cr_optional_15d95<usize>,
) {
    if op_eq_u32_usize_0(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_optional_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u8,
) {
    if *lhs == *rhs as u32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u64_u64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u64,
    rhs: *const u64,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u64_u64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_usize_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u8,
) {
    if *lhs == *rhs as usize {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_usize_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u16_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u16_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u16_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u32,
) {
    if *lhs as u32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u16_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u16_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u16,
    rhs: *const u16,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u16_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Maybe_bool_Maybe_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Maybe<bool>,
    rhs: *const Maybe<bool>,
) {
    if Maybe::<bool>::op_eq_Maybe_bool_ref(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<Maybe<bool>, Maybe<bool>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_TracedReferenceBase_Local_Object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReferenceBase,
    rhs: *const Local<Object>,
) {
    if op_eq_Object(*lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<TracedReferenceBase, Local<Object>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_NonTrivial_i32_NonTrivial_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const NonTrivial_i32,
    rhs: *const NonTrivial_i32,
) {
    if crate::test_::unittests::base::small_vector_unittest::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<NonTrivial_i32, NonTrivial_i32>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_AddressRegion_AddressRegion(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressRegion,
    rhs: *const AddressRegion,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_AddressRegion_AddressRegion(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_cceb(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<u8>,
    rhs: *const Flags<u8>,
) {
    if (*lhs).base_op_eq_T_const_291fb(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_d2cc(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_2e04(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<u32>,
    rhs: *const MagicNumbersForDivision<u32>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_f606(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_78e2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MagicNumbersForDivision<usize>,
    rhs: *const MagicNumbersForDivision<usize>,
) {
    if (*lhs).op_eq_MagicNumbersForDivision_usize_ref(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_5e50(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_iterator_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SmallMap_16a0_iterator,
    rhs: *const SmallMap_16a0_iterator,
) {
    if SmallMap_16a0_iterator::base_op_eq_iterator_ref_const_0f9bf(lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<SmallMap_16a0_iterator, SmallMap_16a0_iterator>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_StackSlot_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Stack_StackSlot,
    rhs: *const *const rt::c_void,
) {
    if (*lhs).to_void_ptr() as *const rt::c_void == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_StackSlot_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1396_32b95(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    rhs: *const ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
        ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Time_Time(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Time,
    rhs: *const Time,
) {
    if (*lhs).base.op_eq((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Time_Time(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_37d1(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const UniqueArray<i32, *const i32>,
    rhs: *const span_const_i32_3,
) {
    if op_eq_173::<i32>(lhs, __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_468_d3d23(*rhs)) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<UniqueArray<i32, *const i32>, span_const_i32_3>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_UniqueArray_i32_span_const_i32_3(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const UniqueArray<i32>,
    rhs: *const span_const_i32_3,
) {
    if op_eq_i32(lhs, __Cr_span_af3c9::<i32, *const i32>::__Cr_new_T_468_d3d23(*rhs)) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<UniqueArray<i32>, span_const_i32_3>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_UniqueArray_i32_UniqueArray_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const UniqueArray<i32>,
    rhs: *const UniqueArray<i32>,
) {
    if crate::src::base::unique_array::op_eq::<i32>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<UniqueArray<i32>, UniqueArray<i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_Vector_const_i8_Vector_const_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<i8>,
    rhs: *const base_Vector_d161b<i8>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Vector_const_i8_Vector_const_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Vector_const_i32_972f(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<i32>,
    rhs: *const base_Vector_d161b<i32>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Vector_const_i32_b66c(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Vector_const_u8_820c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_d161b<u8>,
    rhs: *const UniqueArray<u8, *const u8>,
) {
    if op_eq_173::<u8>(rhs, __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_465_dbea9(*lhs)) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Vector_const_u8_2e6c(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Vector_i32_Vector_const_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_02473<i32>,
    rhs: *const base_Vector_d161b<i32>,
) {
    if (*lhs).op_eq_206(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Vector_i32_Vector_const_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Vector_i32_Vector_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const base_Vector_02473<i32>,
    rhs: *const base_Vector_02473<i32>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Vector_i32_Vector_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_AllocationSpace_AllocationSpace(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AllocationSpace,
    rhs: *const AllocationSpace,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_AllocationSpace_AllocationSpace(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_52d8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AtomicMemoryOrder,
    rhs: *const AtomicMemoryOrder,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_875f(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_BranchHint_BranchHint(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BranchHint,
    rhs: *const BranchHint,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_BranchHint_BranchHint(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_DwarfEncodingSpecifiers_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const EhFrameConstants_DwarfEncodingSpecifiers,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_DwarfEncodingSpecifiers_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ElementsKind_ElementsKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementsKind,
    rhs: *const ElementsKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ElementsKind_ElementsKind(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ExtendedMapKind_ExtendedMapKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExtendedMapKind,
    rhs: *const ExtendedMapKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ExtendedMapKind_ExtendedMapKind(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_FlagValue_u32_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagValue<u32>,
    rhs: *const f64,
) {
    if (*lhs).to_u32() as f64 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_FlagValue_u32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_4435(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FunctionSyntaxKind,
    rhs: *const FunctionSyntaxKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_b5ed(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_HandleLike_HandleLike(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HandleLike,
    rhs: *const HandleLike,
) {
    if crate::test_::unittests::zone::zone_compact_set_unittest::op_eq(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<HandleLike, HandleLike>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_InstanceType_InstanceType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const InstanceType,
    rhs: *const InstanceType,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_InstanceType_InstanceType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_LanguageMode_LanguageMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LanguageMode,
    rhs: *const LanguageMode,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_LanguageMode_LanguageMode(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_2c4c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineRepresentation,
    rhs: *const MachineRepresentation,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_349c(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_MachineType_MachineType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MachineType,
    rhs: *const MachineType,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_MachineType_MachineType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ParseRestriction_3f59(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ParseRestriction,
    rhs: *const ParseRestriction,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ParseRestriction_7801(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_FunctionId_FunctionId(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Runtime_FunctionId,
    rhs: *const Runtime_FunctionId,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_FunctionId_FunctionId(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Flags_Flags(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeInfo_Flags,
    rhs: *const ScopeInfo_Flags,
) {
    if (*lhs).base.to_u32() == (*rhs).base.to_u32() {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Flags_Flags(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ScopeType_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ScopeType_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ScopeType_ScopeType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ScopeType,
    rhs: *const ScopeType,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ScopeType_ScopeType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_SegmentBase_SegmentBase(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SegmentedTableBase_SegmentBase,
    rhs: *const SegmentedTableBase_SegmentBase,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        SegmentedTableBase_SegmentBase,
        SegmentedTableBase_SegmentBase,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_6ce2(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_HeapObject,
    rhs: *const Tagged_HeapObject,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_eb4a(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Tagged_Map_Tagged_ReadOnly_Map(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const internal_Tagged_c3d49<Map>,
    rhs: *const Tagged_ReadOnly_Map,
) {
    if (*lhs).base.base.op_eq::<1>((*rhs).base.base.base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Map_Tagged_ReadOnly_Map(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Tagged_Object_Tagged_Object(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const Tagged_Object,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Object_Tagged_Object(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Tagged_Object_Tagged_Smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const Tagged_Smi,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Object_Tagged_Smi(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_7707(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_ReadOnly_WeakArrayList,
    rhs: *const Tagged_Object,
) {
    if (*lhs).base.base.base.op_eq::<1>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_2272(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Tagged_Smi_Tagged_Smi(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Smi,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Smi_Tagged_Smi(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Tagged_Smi_Tagged_Number(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Smi,
    rhs: *const Tagged_Number,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base.base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Smi_Tagged_Number(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_36d4(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_MaybeObject,
    rhs: *const Tagged_MaybeObject,
) {
    if (*lhs).base.op_eq::<0>((*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<Tagged_MaybeObject, Tagged_MaybeObject>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_6fda(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const VariableAllocationInfo,
    rhs: *const VariableAllocationInfo,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_c9c7(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_AddressingMode_AddressingMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const AddressingMode,
    rhs: *const AddressingMode,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_AddressingMode_AddressingMode(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ArchOpcode_ArchOpcode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ArchOpcode,
    rhs: *const ArchOpcode,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ArchOpcode_ArchOpcode(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_73f5(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const DeoptimizeParameters,
    rhs: *const DeoptimizeParameters,
) {
    if op_eq_DeoptimizeParameters(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_9998(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ElementAccess_ElementAccess(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ElementAccess,
    rhs: *const ElementAccess,
) {
    if op_eq_ElementAccess_ref(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ElementAccess_ElementAccess(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_FlagsCondition_FlagsCondition(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsCondition,
    rhs: *const FlagsCondition,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_FlagsCondition_FlagsCondition(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_FlagsMode_FlagsMode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FlagsMode,
    rhs: *const FlagsMode,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_FlagsMode_FlagsMode(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_FrameStateInfo_FrameStateInfo(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const FrameStateInfo,
    rhs: *const FrameStateInfo,
) {
    if crate::src::compiler::frame_states::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_FrameStateInfo_FrameStateInfo(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_e2ba(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IfValueParameters,
    rhs: *const IfValueParameters,
) {
    if op_eq_IfValueParameters_ref(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_1489(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Value_u16(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcode_Value,
    rhs: *const u16,
) {
    if *lhs as i32 == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Value_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Value_Value(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IrOpcode_Value,
    rhs: *const IrOpcode_Value,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Value_Value(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_9229a(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Node_Inputs_const_iterator,
    rhs: *const Node_Inputs_const_iterator,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<Node_Inputs_const_iterator, Node_Inputs_const_iterator>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_02123(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Node_Uses_const_iterator,
    rhs: *const Node_Uses_const_iterator,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<Node_Uses_const_iterator, Node_Uses_const_iterator>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_4e93(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const NumberOperationHint,
    rhs: *const NumberOperationHint,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_1b7e(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Property_Flags_Property_u8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Operator_Property,
    rhs: *const Flags<u8>,
) {
    if (*rhs).base_op_eq_T_const_847c7(*lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Property_Flags_Property_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_2392(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StoreRepresentation,
    rhs: *const StoreRepresentation,
) {
    if op_eq_StoreRepresentation(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_7f0f(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_9a52(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WasmTypeCheckConfig,
    rhs: *const WasmTypeCheckConfig,
) {
    if crate::src::compiler::wasm_compiler_definitions::op_eq(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_5947(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_WriteBarrierKind_26a0(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const WriteBarrierKind,
    rhs: *const WriteBarrierKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_WriteBarrierKind_3172(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_BlockIndex_BlockIndex(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BlockIndex,
    rhs: *const BlockIndex,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_BlockIndex_BlockIndex(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1396_546b1(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ComparisonOp_Kind,
    rhs: *const ComparisonOp_Kind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Kind_Kind(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1396_5c419(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LoadOp_Kind,
    rhs: *const LoadOp_Kind,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<LoadOp_Kind, LoadOp_Kind>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_9707(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const MemoryRepresentation,
    rhs: *const MemoryRepresentation,
) {
    if crate::src::compiler::turboshaft::representations::op_eq(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_e54d(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_OpIndex_OpIndex(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OpIndex,
    rhs: *const OpIndex,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_OpIndex_OpIndex(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Operation_ptr_const_ChangeOp_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Operation,
    rhs: *const *const ChangeOp,
) {
    if *lhs as *const Operation == &raw const (**rhs).base.base.base {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_f29ab::<Operation, ChangeOp>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_Operation_ptr_const_LoadOp_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Operation,
    rhs: *const *const LoadOp,
) {
    if *lhs as *const Operation == &raw const (**rhs).base.base {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_f29ab::<Operation, LoadOp>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_86b7(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const RegisterRepresentation,
    rhs: *const RegisterRepresentation,
) {
    if op_eq_MaybeRegisterRepresentation((*lhs).base, (*rhs).base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_a383(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Snapshot_Snapshot(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SnapshotTable_Snapshot<i32>,
    rhs: *const SnapshotTable_Snapshot<i32>,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<SnapshotTable_Snapshot<i32>, SnapshotTable_Snapshot<i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_cca3(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SnapshotTableKey_i32_NoKeyData,
    rhs: *const SnapshotTableKey_i32_NoKeyData,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        SnapshotTableKey_i32_NoKeyData,
        SnapshotTableKey_i32_NoKeyData,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Bytecode_Bytecode(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Bytecode,
    rhs: *const Bytecode,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Bytecode_Bytecode(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_OperandScale_OperandScale(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const OperandScale,
    rhs: *const OperandScale,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_OperandScale_OperandScale(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1396_6d2be(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HAMT_Iterator_<i32, i32>,
    rhs: *const HAMT_Iterator_<i32, i32>,
) {
    if HAMT_Iterator_::<i32, i32>::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<HAMT_Iterator_<i32, i32>, HAMT_Iterator_<i32, i32>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_iterator_const_iterator(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
    rhs: *const KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
) {
    if (*lhs).op_eq::<128, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>>(rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
        KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_LineAndColumn_LineAndColumn(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LineAndColumn,
    rhs: *const LineAndColumn,
) {
    if (*lhs).op_eq(rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<LineAndColumn, LineAndColumn>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_SourcePosition_SourcePosition(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SourcePosition,
    rhs: *const SourcePosition,
) {
    if SourcePosition::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_SourcePosition_SourcePosition(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_CallTarget_CallTarget(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CallTarget,
    rhs: *const CallTarget,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<CallTarget, CallTarget>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_a67c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const CanonicalTypeIndex,
    rhs: *const CanonicalTypeIndex,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_030d(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_GenericKind_GenericKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const GenericKind,
    rhs: *const GenericKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<GenericKind, GenericKind>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_HeapType_HeapType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const HeapType,
    rhs: *const HeapType,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<HeapType, HeapType>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_IndependentHeapType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentHeapType,
    rhs: *const ValueType,
) {
    if (*lhs).base.op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_IndependentHeapType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_IndependentValueType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const IndependentValueType,
    rhs: *const ValueType,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_IndependentValueType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_LiftoffRegList_LiftoffRegList(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const LiftoffRegList,
    rhs: *const LiftoffRegList,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_LiftoffRegList_LiftoffRegList(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ValueType_IndependentHeapType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const IndependentHeapType,
) {
    if (*rhs).base.op_eq(*lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ValueType_IndependentHeapType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ValueType_ValueType(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValueType,
    rhs: *const ValueType,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ValueType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_dc3b9(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    if rt::fn_address(*lhs) == rt::fn_address(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_a9d05(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_84122(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Option<unsafe fn(*mut rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut rt::c_void)>,
) {
    if rt::fn_address(*lhs) == rt::fn_address(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_bcbbd(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_4567f(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
) {
    if rt::fn_address(lhs) == rt::fn_address(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1379_90330(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *const rt::c_void,
) {
    if *lhs as *const rt::c_void == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_void_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_0a83e(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
        rhs: *const DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    ) {
        internal_CmpHelperEQ_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1396_5b558(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1415_f5f9f(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
        rhs: *const DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    ) {
        internal_CmpHelperEQ_Elem_Elem_i8_ptr_i8_ptr_Elem_ref_Elem_ref_1396_914a0(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_bool_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const i32,
    ) {
        CmpHelperEQ_bool_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_bool_SourceLocation(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const SourceLocation,
    ) {
        CmpHelperEQ_bool_SourceLocation(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut i8,
        rhs: *const *mut i8,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_f8d31(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i8,
    ) {
        internal_CmpHelperEQ_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1396_af2eb(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_i8_array_const_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; 1],
        rhs: *const *const i8,
    ) {
        CmpHelperEQ_i8_array_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_i8_ptr_const_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const *const i8,
    ) {
        CmpHelperEQ_const_i8_ptr_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_i8_ptr_string(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const basic_string<i8>,
    ) {
        CmpHelperEQ_const_i8_ptr_string(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_i8_ptr_string_view(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i8,
        rhs: *const basic_string_view<i8, char_traits_i8>,
    ) {
        CmpHelperEQ_const_i8_ptr_string_view(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_i32_ptr_i32_array(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const i32,
        rhs: *const [i32; 3],
    ) {
        CmpHelperEQ_const_i32_ptr_i32_array(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_u8_ptr_const_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const u8,
        rhs: *const *const u8,
    ) {
        CmpHelperEQ_const_u8_ptr_const_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_u8_ptr_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const u8,
        rhs: *const *mut u8,
    ) {
        CmpHelperEQ_const_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_LoadOp_ptr_Operation_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const LoadOp,
        rhs: *const *mut Operation,
    ) {
        CmpHelperEQ_const_LoadOp_ptr_Operation_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_void_ptr_const_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const rt::c_void,
        rhs: *const *const rt::c_void,
    ) {
        CmpHelperEQ_const_void_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_void_ptr_StackSlot(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const rt::c_void,
        rhs: *const Stack_StackSlot,
    ) {
        CmpHelperEQ_const_void_ptr_StackSlot(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_1444(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut CompactableGCed,
        rhs: *const BasicMember_CompactableGCed_9dbc,
    ) {
        CmpHelperEQ_89b0(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Foo_ptr_const_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Foo,
        rhs: *const *const rt::c_void,
    ) {
        CmpHelperEQ_Foo_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_85d0(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicMember_CompactableGCed_9dbc,
        rhs: *const *mut CompactableGCed,
    ) {
        CmpHelperEQ_4971(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_dd46(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
        rhs: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
    ) {
        CmpHelperEQ_2513(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_SentinelPointer_fe06(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const MemberWithCustomBarrier,
    ) {
        CmpHelperEQ_SentinelPointer_28ed(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_ptr_i32_array(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut i32,
        rhs: *const [i32; 3],
    ) {
        CmpHelperEQ_i32_ptr_i32_array(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const f64,
    ) {
        CmpHelperEQ_i32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_i16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i16,
    ) {
        CmpHelperEQ_i32_i16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_128fc(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i8,
    ) {
        CmpHelperEQ_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_optional_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const __Cr_optional_15d95<i32>,
    ) {
        CmpHelperEQ_i32_optional_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const u8,
    ) {
        CmpHelperEQ_i32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_u16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const u16,
    ) {
        CmpHelperEQ_i32_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i64_i64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i64,
        rhs: *const i64,
    ) {
        CmpHelperEQ_i64_i64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_isize_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const isize,
        rhs: *const u32,
    ) {
        CmpHelperEQ_isize_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i16_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i16,
        rhs: *const i32,
    ) {
        CmpHelperEQ_i16_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i16_i16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i16,
        rhs: *const i16,
    ) {
        CmpHelperEQ_i16_i16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i8_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i32,
    ) {
        CmpHelperEQ_i8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1415_1811b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i8,
        rhs: *const i8,
    ) {
        internal_CmpHelperEQ_i8_i8_i8_ptr_i8_ptr_i8_ref_i8_ref_1396_a5260(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_array_i8_4_array_i8_4(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_array_b7f31<i8, 4>,
        rhs: *const __Cr_array_b7f31<i8, 4>,
    ) {
        CmpHelperEQ_array_i8_4_array_i8_4(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_atomic_State_State(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_atomic_d82f7<i32>,
        rhs: *const LazyCompileDispatcher_Job_State,
    ) {
        CmpHelperEQ_atomic_State_State(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_map_i32_i32_map_i32_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const map_i32_i32,
        rhs: *const map_i32_i32,
    ) {
        CmpHelperEQ_map_i32_i32_map_i32_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_nullopt_t_optional_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const __Cr_optional_15d95<usize>,
    ) {
        CmpHelperEQ_nullopt_t_optional_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_optional_string_nullopt_t(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const optional_string,
        rhs: *const nullopt_t,
    ) {
        CmpHelperEQ_optional_string_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_optional_usize_nullopt_t(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_optional_15d95<usize>,
        rhs: *const nullopt_t,
    ) {
        CmpHelperEQ_optional_usize_nullopt_t(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_optional_usize_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_optional_15d95<usize>,
        rhs: *const usize,
    ) {
        CmpHelperEQ_optional_usize_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_optional_Priority_Priority(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_optional_15d95<i32>,
        rhs: *const Isolate_Priority,
    ) {
        CmpHelperEQ_optional_Priority_Priority(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_1f82(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_optional_15d95<u8>,
        rhs: *const nullopt_t,
    ) {
        CmpHelperEQ_7c28(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_4d5e(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_optional_15d95<u8>,
        rhs: *const RequestedGCKind,
    ) {
        CmpHelperEQ_1dcb(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_pair_u32_u8_pair_u32_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const pair<u32, u8>,
        rhs: *const pair<u32, u8>,
    ) {
        CmpHelperEQ_pair_u32_u8_pair_u32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_0cfc(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const pair<i32, i32>,
        rhs: *const pair<i32, i32>,
    ) {
        CmpHelperEQ_5bd0(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_set_i32_set_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const set_i32,
        rhs: *const set_i32,
    ) {
        CmpHelperEQ_set_i32_set_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_set_usize_set_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const set_usize,
        rhs: *const set_usize,
    ) {
        CmpHelperEQ_set_usize_set_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_set_void_ptr_set_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const set_void_ptr,
        rhs: *const set_void_ptr,
    ) {
        CmpHelperEQ_set_void_ptr_set_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_span_const_i32_3_UniqueArray_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const span_const_i32_3,
        rhs: *const UniqueArray<i32>,
    ) {
        CmpHelperEQ_span_const_i32_3_UniqueArray_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_string_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const *mut i8,
    ) {
        CmpHelperEQ_string_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_string_const_i8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const *const i8,
    ) {
        CmpHelperEQ_string_const_i8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_string_string(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const basic_string<i8>,
    ) {
        CmpHelperEQ_string_string(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_string_view_i8_array(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string_view<i8, char_traits_i8>,
        rhs: *const [i8; 16],
    ) {
        CmpHelperEQ_string_view_i8_array(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_4cf9(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_pair_i32_i32,
        rhs: *const vector_pair_i32_i32,
    ) {
        CmpHelperEQ_1174(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_vector_string_vector_string(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_string,
        rhs: *const vector_string,
    ) {
        CmpHelperEQ_vector_string_vector_string(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_vector_u8_vector_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_JsType,
        rhs: *const vector_JsType,
    ) {
        CmpHelperEQ_vector_u8_vector_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_vector_u32_vector_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_BigO,
        rhs: *const vector_BigO,
    ) {
        CmpHelperEQ_vector_u32_vector_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_vector_u16_vector_u16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_u16,
        rhs: *const vector_u16,
    ) {
        CmpHelperEQ_vector_u16_vector_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_03de(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_SnapshotScopeId,
        rhs: *const vector_SnapshotScopeId,
    ) {
        CmpHelperEQ_d803(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_cf4b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const vector_Tagged_Object,
        rhs: *const vector_Tagged_Object,
    ) {
        CmpHelperEQ_d059(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_ptr_const_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut u8,
        rhs: *const *const u8,
    ) {
        CmpHelperEQ_u8_ptr_const_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_ptr_mutrtcvoid(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut u8,
        rhs: *const *mut rt::c_void,
    ) {
        CmpHelperEQ_u8_ptr_mutrtcvoid(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_ptr_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut u8,
        rhs: *const *mut u8,
    ) {
        CmpHelperEQ_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const i32,
    ) {
        CmpHelperEQ_u8_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u8,
    ) {
        CmpHelperEQ_u8_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u32,
    ) {
        CmpHelperEQ_u8_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const usize,
    ) {
        CmpHelperEQ_u8_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u8_array_u8_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [u8; 17],
        rhs: *const *mut u8,
    ) {
        CmpHelperEQ_u8_array_u8_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const f64,
    ) {
        CmpHelperEQ_u32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_isize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const isize,
    ) {
        CmpHelperEQ_u32_isize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_atomic_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const atomic_usize,
    ) {
        CmpHelperEQ_u32_atomic_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_optional_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const __Cr_optional_15d95<usize>,
    ) {
        CmpHelperEQ_u32_optional_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u8,
    ) {
        CmpHelperEQ_u32_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u64_u64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u64,
        rhs: *const u64,
    ) {
        CmpHelperEQ_u64_u64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_usize_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const u8,
    ) {
        CmpHelperEQ_usize_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u16_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const i32,
    ) {
        CmpHelperEQ_u16_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u16_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const u32,
    ) {
        CmpHelperEQ_u16_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u16_u16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u16,
        rhs: *const u16,
    ) {
        CmpHelperEQ_u16_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Maybe_bool_Maybe_bool(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Maybe<bool>,
        rhs: *const Maybe<bool>,
    ) {
        CmpHelperEQ_Maybe_bool_Maybe_bool(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_TracedReferenceBase_Local_Object(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReferenceBase,
        rhs: *const Local<Object>,
    ) {
        CmpHelperEQ_TracedReferenceBase_Local_Object(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_NonTrivial_i32_NonTrivial_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const NonTrivial_i32,
        rhs: *const NonTrivial_i32,
    ) {
        CmpHelperEQ_NonTrivial_i32_NonTrivial_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_TestFlag_TestFlag(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TestFlag,
        rhs: *const TestFlag,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_85e77(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_AddressRegion_AddressRegion(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AddressRegion,
        rhs: *const AddressRegion,
    ) {
        CmpHelperEQ_AddressRegion_AddressRegion(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_a4d6(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Flags<u8>,
        rhs: *const Flags<u8>,
    ) {
        CmpHelperEQ_cceb(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_6cd0(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MagicNumbersForDivision<u32>,
        rhs: *const MagicNumbersForDivision<u32>,
    ) {
        CmpHelperEQ_2e04(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_c2de(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MagicNumbersForDivision<usize>,
        rhs: *const MagicNumbersForDivision<usize>,
    ) {
        CmpHelperEQ_78e2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_iterator_iterator(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SmallMap_16a0_iterator,
        rhs: *const SmallMap_16a0_iterator,
    ) {
        CmpHelperEQ_iterator_iterator(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_StackSlot_const_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Stack_StackSlot,
        rhs: *const *const rt::c_void,
    ) {
        CmpHelperEQ_StackSlot_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_04098(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
        rhs: *const ThreadedListBase_Iterator_<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    ) {
        internal_CmpHelperEQ_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1396_32b95(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_Time_Time(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Time,
        rhs: *const Time,
    ) {
        CmpHelperEQ_Time_Time(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_92ad(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const UniqueArray<i32, *const i32>,
        rhs: *const span_const_i32_3,
    ) {
        CmpHelperEQ_37d1(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_UniqueArray_i32_span_const_i32_3(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const UniqueArray<i32>,
        rhs: *const span_const_i32_3,
    ) {
        CmpHelperEQ_UniqueArray_i32_span_const_i32_3(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_UniqueArray_i32_UniqueArray_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const UniqueArray<i32>,
        rhs: *const UniqueArray<i32>,
    ) {
        CmpHelperEQ_UniqueArray_i32_UniqueArray_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Vector_const_i8_Vector_const_i8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const base_Vector_d161b<i8>,
        rhs: *const base_Vector_d161b<i8>,
    ) {
        CmpHelperEQ_Vector_const_i8_Vector_const_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Vector_const_i32_5de5(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const base_Vector_d161b<i32>,
        rhs: *const base_Vector_d161b<i32>,
    ) {
        CmpHelperEQ_Vector_const_i32_972f(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Vector_const_u8_9ef1(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const base_Vector_d161b<u8>,
        rhs: *const UniqueArray<u8, *const u8>,
    ) {
        CmpHelperEQ_Vector_const_u8_820c(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Vector_i32_Vector_const_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const base_Vector_02473<i32>,
        rhs: *const base_Vector_d161b<i32>,
    ) {
        CmpHelperEQ_Vector_i32_Vector_const_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Vector_i32_Vector_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const base_Vector_02473<i32>,
        rhs: *const base_Vector_02473<i32>,
    ) {
        CmpHelperEQ_Vector_i32_Vector_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_AllocationSpace_AllocationSpace(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AllocationSpace,
        rhs: *const AllocationSpace,
    ) {
        CmpHelperEQ_AllocationSpace_AllocationSpace(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_1eff(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AtomicMemoryOrder,
        rhs: *const AtomicMemoryOrder,
    ) {
        CmpHelperEQ_52d8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_BranchHint_BranchHint(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BranchHint,
        rhs: *const BranchHint,
    ) {
        CmpHelperEQ_BranchHint_BranchHint(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_DwarfEncodingSpecifiers_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const EhFrameConstants_DwarfEncodingSpecifiers,
        rhs: *const u8,
    ) {
        CmpHelperEQ_DwarfEncodingSpecifiers_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ElementsKind_ElementsKind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ElementsKind,
        rhs: *const ElementsKind,
    ) {
        CmpHelperEQ_ElementsKind_ElementsKind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ExtendedMapKind_ExtendedMapKind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ExtendedMapKind,
        rhs: *const ExtendedMapKind,
    ) {
        CmpHelperEQ_ExtendedMapKind_ExtendedMapKind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_FlagValue_u32_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagValue<u32>,
        rhs: *const f64,
    ) {
        CmpHelperEQ_FlagValue_u32_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_11ad(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FunctionSyntaxKind,
        rhs: *const FunctionSyntaxKind,
    ) {
        CmpHelperEQ_4435(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_HandleLike_HandleLike(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HandleLike,
        rhs: *const HandleLike,
    ) {
        CmpHelperEQ_HandleLike_HandleLike(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_InstanceType_InstanceType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const InstanceType,
        rhs: *const InstanceType,
    ) {
        CmpHelperEQ_InstanceType_InstanceType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_LanguageMode_LanguageMode(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LanguageMode,
        rhs: *const LanguageMode,
    ) {
        CmpHelperEQ_LanguageMode_LanguageMode(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_fcee(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MachineRepresentation,
        rhs: *const MachineRepresentation,
    ) {
        CmpHelperEQ_2c4c(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_MachineType_MachineType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MachineType,
        rhs: *const MachineType,
    ) {
        CmpHelperEQ_MachineType_MachineType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ParseRestriction_9a17(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ParseRestriction,
        rhs: *const ParseRestriction,
    ) {
        CmpHelperEQ_ParseRestriction_3f59(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_FunctionId_FunctionId(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Runtime_FunctionId,
        rhs: *const Runtime_FunctionId,
    ) {
        CmpHelperEQ_FunctionId_FunctionId(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Flags_Flags(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeInfo_Flags,
        rhs: *const ScopeInfo_Flags,
    ) {
        CmpHelperEQ_Flags_Flags(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ScopeType_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeType,
        rhs: *const i32,
    ) {
        CmpHelperEQ_ScopeType_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ScopeType_ScopeType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ScopeType,
        rhs: *const ScopeType,
    ) {
        CmpHelperEQ_ScopeType_ScopeType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_SegmentBase_SegmentBase(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SegmentedTableBase_SegmentBase,
        rhs: *const SegmentedTableBase_SegmentBase,
    ) {
        CmpHelperEQ_SegmentBase_SegmentBase(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_227b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_HeapObject,
        rhs: *const Tagged_HeapObject,
    ) {
        CmpHelperEQ_6ce2(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Tagged_Map_Tagged_ReadOnly_Map(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const internal_Tagged_c3d49<Map>,
        rhs: *const Tagged_ReadOnly_Map,
    ) {
        CmpHelperEQ_Tagged_Map_Tagged_ReadOnly_Map(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Tagged_Object_Tagged_Object(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_Object,
        rhs: *const Tagged_Object,
    ) {
        CmpHelperEQ_Tagged_Object_Tagged_Object(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Tagged_Object_Tagged_Smi(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_Object,
        rhs: *const Tagged_Smi,
    ) {
        CmpHelperEQ_Tagged_Object_Tagged_Smi(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_70ad(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_ReadOnly_WeakArrayList,
        rhs: *const Tagged_Object,
    ) {
        CmpHelperEQ_7707(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Tagged_Smi_Tagged_Smi(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_Smi,
        rhs: *const Tagged_Smi,
    ) {
        CmpHelperEQ_Tagged_Smi_Tagged_Smi(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Tagged_Smi_Tagged_Number(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_Smi,
        rhs: *const Tagged_Number,
    ) {
        CmpHelperEQ_Tagged_Smi_Tagged_Number(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_59ad(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_MaybeObject,
        rhs: *const Tagged_MaybeObject,
    ) {
        CmpHelperEQ_36d4(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_e798(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const VariableAllocationInfo,
        rhs: *const VariableAllocationInfo,
    ) {
        CmpHelperEQ_6fda(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_AddressingMode_AddressingMode(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const AddressingMode,
        rhs: *const AddressingMode,
    ) {
        CmpHelperEQ_AddressingMode_AddressingMode(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ArchOpcode_ArchOpcode(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ArchOpcode,
        rhs: *const ArchOpcode,
    ) {
        CmpHelperEQ_ArchOpcode_ArchOpcode(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ed47(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const DeoptimizeParameters,
        rhs: *const DeoptimizeParameters,
    ) {
        CmpHelperEQ_73f5(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ElementAccess_ElementAccess(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ElementAccess,
        rhs: *const ElementAccess,
    ) {
        CmpHelperEQ_ElementAccess_ElementAccess(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_FlagsCondition_FlagsCondition(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagsCondition,
        rhs: *const FlagsCondition,
    ) {
        CmpHelperEQ_FlagsCondition_FlagsCondition(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_FlagsMode_FlagsMode(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FlagsMode,
        rhs: *const FlagsMode,
    ) {
        CmpHelperEQ_FlagsMode_FlagsMode(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_FrameStateInfo_FrameStateInfo(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const FrameStateInfo,
        rhs: *const FrameStateInfo,
    ) {
        CmpHelperEQ_FrameStateInfo_FrameStateInfo(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_cb43(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IfValueParameters,
        rhs: *const IfValueParameters,
    ) {
        CmpHelperEQ_e2ba(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Value_u16(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IrOpcode_Value,
        rhs: *const u16,
    ) {
        CmpHelperEQ_Value_u16(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Value_Value(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IrOpcode_Value,
        rhs: *const IrOpcode_Value,
    ) {
        CmpHelperEQ_Value_Value(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_d932c(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Node_Inputs_const_iterator,
        rhs: *const Node_Inputs_const_iterator,
    ) {
        internal_CmpHelperEQ_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_9229a(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_abbf3(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Node_Uses_const_iterator,
        rhs: *const Node_Uses_const_iterator,
    ) {
        internal_CmpHelperEQ_const_iterator_const_iterator_i8_ptr_i8_ptr_const_iterator_ref_const_iterator_02123(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_1264(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const NumberOperationHint,
        rhs: *const NumberOperationHint,
    ) {
        CmpHelperEQ_4e93(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Property_Flags_Property_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Operator_Property,
        rhs: *const Flags<u8>,
    ) {
        CmpHelperEQ_Property_Flags_Property_u8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ddd9(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const StoreRepresentation,
        rhs: *const StoreRepresentation,
    ) {
        CmpHelperEQ_2392(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_37ff(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WasmTypeCheckConfig,
        rhs: *const WasmTypeCheckConfig,
    ) {
        CmpHelperEQ_9a52(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_WriteBarrierKind_44fc(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const WriteBarrierKind,
        rhs: *const WriteBarrierKind,
    ) {
        CmpHelperEQ_WriteBarrierKind_26a0(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_BlockIndex_BlockIndex(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BlockIndex,
        rhs: *const BlockIndex,
    ) {
        CmpHelperEQ_BlockIndex_BlockIndex(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1415_3694e(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ComparisonOp_Kind,
        rhs: *const ComparisonOp_Kind,
    ) {
        internal_CmpHelperEQ_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1396_546b1(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1415_e126b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LoadOp_Kind,
        rhs: *const LoadOp_Kind,
    ) {
        internal_CmpHelperEQ_Kind_Kind_i8_ptr_i8_ptr_Kind_ref_Kind_ref_1396_5c419(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_1a44(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const MemoryRepresentation,
        rhs: *const MemoryRepresentation,
    ) {
        CmpHelperEQ_9707(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_OpIndex_OpIndex(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OpIndex,
        rhs: *const OpIndex,
    ) {
        CmpHelperEQ_OpIndex_OpIndex(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Operation_ptr_const_ChangeOp_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Operation,
        rhs: *const *const ChangeOp,
    ) {
        CmpHelperEQ_Operation_ptr_const_ChangeOp_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Operation_ptr_const_LoadOp_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut Operation,
        rhs: *const *const LoadOp,
    ) {
        CmpHelperEQ_Operation_ptr_const_LoadOp_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_00a6(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const RegisterRepresentation,
        rhs: *const RegisterRepresentation,
    ) {
        CmpHelperEQ_86b7(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Snapshot_Snapshot(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SnapshotTable_Snapshot<i32>,
        rhs: *const SnapshotTable_Snapshot<i32>,
    ) {
        CmpHelperEQ_Snapshot_Snapshot(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_5151(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SnapshotTableKey_i32_NoKeyData,
        rhs: *const SnapshotTableKey_i32_NoKeyData,
    ) {
        CmpHelperEQ_cca3(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Bytecode_Bytecode(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Bytecode,
        rhs: *const Bytecode,
    ) {
        CmpHelperEQ_Bytecode_Bytecode(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_OperandScale_OperandScale(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const OperandScale,
        rhs: *const OperandScale,
    ) {
        CmpHelperEQ_OperandScale_OperandScale(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_eb0cf(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HAMT_Iterator_<i32, i32>,
        rhs: *const HAMT_Iterator_<i32, i32>,
    ) {
        internal_CmpHelperEQ_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1396_6d2be(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_iterator_const_iterator(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
        rhs: *const KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
    ) {
        CmpHelperEQ_iterator_const_iterator(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_LineAndColumn_LineAndColumn(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LineAndColumn,
        rhs: *const LineAndColumn,
    ) {
        CmpHelperEQ_LineAndColumn_LineAndColumn(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_SourcePosition_SourcePosition(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SourcePosition,
        rhs: *const SourcePosition,
    ) {
        CmpHelperEQ_SourcePosition_SourcePosition(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_CallTarget_CallTarget(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CallTarget,
        rhs: *const CallTarget,
    ) {
        CmpHelperEQ_CallTarget_CallTarget(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_d429(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const CanonicalTypeIndex,
        rhs: *const CanonicalTypeIndex,
    ) {
        CmpHelperEQ_a67c(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_GenericKind_GenericKind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const GenericKind,
        rhs: *const GenericKind,
    ) {
        CmpHelperEQ_GenericKind_GenericKind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_HeapType_HeapType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const HeapType,
        rhs: *const HeapType,
    ) {
        CmpHelperEQ_HeapType_HeapType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_IndependentHeapType_ValueType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IndependentHeapType,
        rhs: *const ValueType,
    ) {
        CmpHelperEQ_IndependentHeapType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_IndependentValueType_ValueType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const IndependentValueType,
        rhs: *const ValueType,
    ) {
        CmpHelperEQ_IndependentValueType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_LiftoffRegList_LiftoffRegList(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const LiftoffRegList,
        rhs: *const LiftoffRegList,
    ) {
        CmpHelperEQ_LiftoffRegList_LiftoffRegList(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ValueType_IndependentHeapType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValueType,
        rhs: *const IndependentHeapType,
    ) {
        CmpHelperEQ_ValueType_IndependentHeapType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ValueType_ValueType(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValueType,
        rhs: *const ValueType,
    ) {
        CmpHelperEQ_ValueType_ValueType(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1415_f413b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_dc3b9(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1415_637aa(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        rhs: *const Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_4567f(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_void_ptr_const_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const *const rt::c_void,
    ) {
        CmpHelperEQ_void_ptr_const_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *const u8,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_const_u8_ptr_const_u8_ptr(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null::<u8>(),
            &raw const rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_u8(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut u8,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_u8_ptr_u8_ptr(ret, lhs_expression, rhs_expression, &std::ptr::null_mut::<u8>(), &raw const rhs);
    }

    #[inline]
    pub unsafe fn Compare_fn(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        // We already know that 'lhs' is a null pointer.
        internal_CmpHelperEQ_fn_fn_i8_ptr_i8_ptr_fn_ref_fn_ref_1396_84122(
            ret,
            lhs_expression,
            rhs_expression,
            &None,
            &raw const rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_void(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut rt::c_void,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_void_ptr_void_ptr(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const rhs,
        );
    }
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
pub unsafe fn CmpHelperOpFailure_bool_bool(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const bool,
    val2: *const bool,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_bool_ref::<bool>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_bool_ref::<bool>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_i8_ptr_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut i8,
    val2: *const *mut i8,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1::<i8>(
                                t_2.p(),
                                *val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1::<i8>(t_3.p(), *val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_i8_array_string(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [i8; 15],
    val2: *const basic_string<i8>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_i8_array_ref_string_ref_465::<15>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_string_ref::<[i8; 15]>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_const_i8_ptr_const_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const i8,
    val2: *const *const i8,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<*const i8>(
                                t_2.p(),
                                *val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_f6457::<*const i8>(
                        t_3.p(),
                        *val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_33c7(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const SnapshotSourceScopeData,
    val2: *const *const SnapshotSourceScopeData,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_1868b::<
                                SnapshotSourceScopeData,
                                *const SnapshotSourceScopeData,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_1868b::<
                        SnapshotSourceScopeData,
                        *const SnapshotSourceScopeData,
                    >(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_const_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const *const rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*const rt::c_void>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*const rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_const_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const Stack_StackSlot,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<Stack_StackSlot>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_StackSlot_ref::<*const rt::c_void>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_d84e(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut CompactableGCed,
    val2: *const BasicMember_CompactableGCed_9dbc,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_403c5::<
                                CompactableGCed,
                                *const BasicMember_CompactableGCed_9dbc,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_642b(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_GCed_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
    val2: *const *const rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_403c5::<
                                crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
                                *const *const rt::c_void,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<
                        *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
                    >(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_GCInfo_array_GCInfo_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [GCInfo; 0],
    val2: *const [GCInfo; 0],
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_GCInfo_array_GCInfo_array(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_GCInfo_array_GCInfo_array(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_f64_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_f64_ref::<f64>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_f64_ref::<f64>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_i32_ref::<i32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_i32_ref::<i32>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_i32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const isize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_i32_ref::<isize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<i32>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<isize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<isize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut i8,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut i8>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_i8_ptr_ref_T_465_bb7e1::<rt::c_void>(
                        t_3.p(),
                        *val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_67aa(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<
                                BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_4e03(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_02be(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const shared_ptr<WasmModule, *const WasmModule>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<
                                shared_ptr<WasmModule, *const WasmModule>,
                            >(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_a025(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_unique_ptr_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_i32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<unique_ptr_i32>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_unique_ptr_i32_mutrtcvoid(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_u8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut u8,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut u8>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Stack_StackSlot,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<Stack_StackSlot>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_StackSlot_ref::<*mut rt::c_void>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_fn(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Option<unsafe fn(*mut rt::c_void)>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<Option<unsafe fn(*mut rt::c_void)>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_fn_ref_T_465::<*mut rt::c_void>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut rt::c_void>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_string_i8_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const basic_string<i8>,
    val2: *const [i8; 3],
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_string_ref::<[i8; 3]>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_i8_array_ref_string_ref_465::<3>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut u8,
    val2: *const *mut u8,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut u8>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_b0d85::<*mut u8>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u8_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u8_ref::<i32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_i32_ref::<u8>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const isize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u32_ref::<isize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<u32>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u32_ref::<u32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_u32_ref::<u32>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u32_ref::<usize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_usize_ref::<u32>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_4348f(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u32_ref::<u32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_u32_u32(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_usize_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const f64,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_usize_ref::<f64>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_f64_ref::<usize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_usize_ref::<u32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_u32_ref::<usize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_usize_ref::<usize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_usize_ref::<usize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_114fc(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_usize_ref::<usize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_usize_usize(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u16_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u16_ref::<u32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_u32_ref::<u16>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u16_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const usize,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u16_ref::<usize>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_usize_ref::<u16>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_u16_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_u16_ref::<u16>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_u16_ref::<u16>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_Flags1_Flags1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Flags<u32>,
    val2: *const Flags<u32>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_1f887(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_1f887(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_GCEpoch_GCEpoch(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const StrongAlias<GCEpochTag, u32>,
    val2: *const StrongAlias<GCEpochTag, u32>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_fae6f::<GCEpochTag>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_fae6f::<GCEpochTag>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_Time_Time(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Time,
    val2: *const Time,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_Time_Time(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Time_Time(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_InstanceType_InstanceType(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstanceType,
    val2: *const InstanceType,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_InstanceType_InstanceType(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_InstanceType_InstanceType(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_de49(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Tagged_HeapObject,
    val2: *const Tagged_HeapObject,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_8f32(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_8f32(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_Tagged_Map_Tagged_ReadOnly_Map(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const internal_Tagged_c3d49<Map>,
    val2: *const Tagged_ReadOnly_Map,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_22d15::<Map, Tagged_ReadOnly_Map>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_cbf3d::<Map, internal_Tagged_c3d49<Map>>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_AddressingMode_AddressingMode(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AddressingMode,
    val2: *const AddressingMode,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_AddressingMode_AddressingMode(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_AddressingMode_AddressingMode(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_1154(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const DeoptimizeParameters,
    val2: *const DeoptimizeParameters,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_3e2f(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_3e2f(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_FrameStateInfo_FrameStateInfo(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FrameStateInfo,
    val2: *const FrameStateInfo,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_FrameStateInfo_FrameStateInfo(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_Kind_Kind(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstructionOperand_Kind,
    val2: *const InstructionOperand_Kind,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_d99df::<InstructionOperand_Kind>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_d99df::<InstructionOperand_Kind>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_b195(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WasmTypeCheckConfig,
    val2: *const WasmTypeCheckConfig,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_dcaa(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_dcaa(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_BlockIndex_BlockIndex(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const BlockIndex,
    val2: *const BlockIndex,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_BlockIndex_BlockIndex(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_BlockIndex_BlockIndex(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Stack_StackSlot,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<Stack_StackSlot>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_StackSlot_ref::<*mut rt::c_void>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_void_ptr_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut rt::c_void>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn CmpHelperNE_bool_bool(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const bool,
    val2: *const bool,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_bool_bool(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_i8_ptr_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut i8,
    val2: *const *mut i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i8_ptr_i8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_i8_array_string(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [i8; 15],
    val2: *const basic_string<i8>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !op_eq_i8_char_traits_i8_allocator_i8(val2, val1 as *const i8) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i8_array_string(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_const_i8_ptr_const_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const i8,
    val2: *const *const i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_const_i8_ptr_const_i8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_0f38(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const SnapshotSourceScopeData,
    val2: *const *const SnapshotSourceScopeData,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_33c7(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_9ec6(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut CompactableGCed,
    val2: *const BasicMember_CompactableGCed_9dbc,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if op_ne_CompactableGCed_3237(*val1, val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_d84e(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_GCed_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
    val2: *const *const rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 as *const rt::c_void != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_GCed_ptr_const_void_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_Age_Age(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AgeTable_Age,
    val2: *const AgeTable_Age,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<AgeTable_Age, AgeTable_Age>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_i32(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_isize(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_a86c(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __wrap_iter<*const BasicMember_const_GCed_a77d>,
    val2: *const __wrap_iter<*const BasicMember_const_GCed_a77d>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !__Cr_op_eq_T_T_1f82b::<BasicMember_const_GCed_a77d>(*val1, *val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            __wrap_iter<*const BasicMember_const_GCed_a77d>,
            __wrap_iter<*const BasicMember_const_GCed_a77d>,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_c566(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __wrap_iter<*mut *mut BasePage>,
    val2: *const __wrap_iter<*mut *mut BasePage>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !__Cr_op_eq_T_T_bc68b::<*mut BasePage>(*val1, *val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            __wrap_iter<*mut *mut BasePage>,
            __wrap_iter<*mut *mut BasePage>,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_a1e1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __wrap_iter<*mut MemoryRange>,
    val2: *const __wrap_iter<*mut MemoryRange>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !__Cr_op_eq_T_T_bc68b::<MemoryRange>(*val1, *val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            __wrap_iter<*mut MemoryRange>,
            __wrap_iter<*mut MemoryRange>,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_atomic_State_State(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __Cr_atomic_d82f7<i32>,
    val2: *const LazyCompileDispatcher_Job_State,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if <__Cr___atomic_base_65f19<i32>>::to_State(val1 as *const __Cr___atomic_base_65f19<i32>) != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            __Cr_atomic_d82f7<i32>,
            LazyCompileDispatcher_Job_State,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_i8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut i8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_i8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_20eb(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::to_LargeSampledObject_ptr(val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_67aa(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_9b64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const shared_ptr<WasmModule, *const WasmModule>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !__Cr_op_eq_T_mutrtcvoid_1005_9a7e5::<WasmModule>(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_02be(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_unique_ptr_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::lib::__memory::unique_ptr::op_eq::<i32, __Cr_default_delete_b7b17<i32>>(
        *val2,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_unique_ptr_i32(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_u8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut u8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_u8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Stack_StackSlot,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !op_eq_mutrtcvoid(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_StackSlot(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_fn(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Option<unsafe fn(*mut rt::c_void)>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_none() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_fn(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_void_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_string_i8_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const basic_string<i8>,
    val2: *const [i8; 3],
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !op_eq_i8_char_traits_i8_allocator_i8(val1, val2 as *const i8) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_string_i8_array(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_b86a(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr_PropertyIterator,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::lib::__memory::unique_ptr::op_eq::<PropertyIterator, __Cr_default_delete_b7b17<PropertyIterator>>(
        *val1,
        std::ptr::null_mut::<rt::c_void>(),
    ) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_85ef3::<
            PropertyIterator,
            __Cr_default_delete_b7b17<PropertyIterator>,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_u8_ptr_u8_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut u8,
    val2: *const *mut u8,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u8_ptr_u8_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_54916(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 as usize != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u32_usize(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn internal_CmpHelperNE_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_1477_ee5d4(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_4348f(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as usize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_usize_u32(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_3c4d1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != rt::load_volatile(val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_114fc(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_u16_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u16_u16(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_3244(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TracedReference<Object>,
    val2: *const Local<Object>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if op_ne_Object((*val1).base.base, val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TracedReference<Object>, Local<Object>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_Flags1_Flags1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Flags<u32>,
    val2: *const Flags<u32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).op_ne_Flags1_ref(*val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_Flags1_Flags1(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).op_eq(*val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeDelta, TimeDelta>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_UniqueArray_i32_UniqueArray_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const UniqueArray<i32>,
    val2: *const UniqueArray<i32>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::src::base::unique_array::op_eq::<i32>(val1, val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<UniqueArray<i32>, UniqueArray<i32>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_SegmentBase_SegmentBase(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const SegmentedTableBase_SegmentBase,
    val2: *const SegmentedTableBase_SegmentBase,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).op_ne(*val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            SegmentedTableBase_SegmentBase,
            SegmentedTableBase_SegmentBase,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_a7b1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Tagged_HeapObject,
    val2: *const Tagged_HeapObject,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.op_ne::<1>((*val2).base) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_de49(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_Tagged_Map_Tagged_ReadOnly_Map(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const internal_Tagged_c3d49<Map>,
    val2: *const Tagged_ReadOnly_Map,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.base.op_ne::<1>((*val2).base.base.base) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_Tagged_Map_Tagged_ReadOnly_Map(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_AddressingMode_AddressingMode(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const AddressingMode,
    val2: *const AddressingMode,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_AddressingMode_AddressingMode(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_1823(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const DeoptimizeParameters,
    val2: *const DeoptimizeParameters,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if op_ne_DeoptimizeParameters(*val1, *val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_1154(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_FrameStateInfo_FrameStateInfo(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FrameStateInfo,
    val2: *const FrameStateInfo,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if op_ne(val1, val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_FrameStateInfo_FrameStateInfo(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_Kind_Kind(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstructionOperand_Kind,
    val2: *const InstructionOperand_Kind,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_Kind_Kind(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_fcc2(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WasmTypeCheckConfig,
    val2: *const WasmTypeCheckConfig,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::src::compiler::wasm_compiler_definitions::op_eq(*val1, *val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_b195(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_BlockIndex_BlockIndex(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const BlockIndex,
    val2: *const BlockIndex,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).op_ne(*val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_BlockIndex_BlockIndex(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_iterator_const_iterator(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
    val2: *const KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).op_ne::<128, maglev_KnaMap_InternalNode_a30cf<i32, KnaMap_i32_i32_4>>(val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            KnaMap_i32_KnaMap_i32_i32_4_4_iterator,
            KnaMap_i32_KnaMap_i32_i32_4_4_const_iterator,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_void_ptr_CompactableGCed_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as *mut rt::c_void {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_void_ptr_ref::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_void_ptr_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_void_ptr_void_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
pub unsafe fn CmpHelperLE_f64_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_f64_f64(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_i32(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_i32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as isize <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_isize(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_u8_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as i32 <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u8_i32(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLE_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u32_usize(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLE_u16_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 as usize <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u16_usize(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_u16_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u16_u16(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143((*val1).op_cmp(*val2), _CmpUnspecifiedParam { _empty: 0 })
    {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeDelta, TimeDelta>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLE_InstanceType_InstanceType(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const InstanceType,
    val2: *const InstanceType,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if *val1 <= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_InstanceType_InstanceType(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

pub unsafe fn CmpHelperLE_Slices_Word32Type_Word32Type(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Slices<WordType<32>>,
    val2: *const WordType<32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if op_le_Word32Type(val1, val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_1df3b::<32>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLE_Slices_Word64Type_Word64Type(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Slices<WordType<64>>,
    val2: *const WordType<64>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if op_le_Word64Type(val1, val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_1df3b::<64>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLE_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Stack_StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if op_le(_CmpUnspecifiedParam { _empty: 0 }, op_cmp_void_ptr(*val2, *val1)) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_void_ptr_StackSlot(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LT
pub unsafe fn CmpHelperLT_const_void_ptr_const_void_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const *const rt::c_void,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_const_void_ptr_const_void_ptr(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_const_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const Stack_StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < (*val2).to_void_ptr() as *const rt::c_void {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_const_void_ptr_StackSlot(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_GCInfo_array_GCInfo_array(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const [GCInfo; 0],
    val2: *const [GCInfo; 0],
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (val1 as *const GCInfo) < val2 as *const GCInfo {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_GCInfo_array_GCInfo_array(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_f64_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_f64_f64(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_i32(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_i32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_isize(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_isize(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_u32_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as isize) < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u32_isize(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLT_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1 as usize) < *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u32_usize(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 as usize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_usize_u32(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

pub unsafe fn CmpHelperLT_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if *val1 < *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLT_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185((*val1).op_cmp(*val2), _CmpUnspecifiedParam { _empty: 0 })
    {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeDelta, TimeDelta>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperLT_SegmentBase_SegmentBase(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const SegmentedTableBase_SegmentBase,
    val2: *const SegmentedTableBase_SegmentBase,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LT
    if (*val1).op_lt(*val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            SegmentedTableBase_SegmentBase,
            SegmentedTableBase_SegmentBase,
        >(ret, expr1, expr2, val1, val2, c"<".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GE
pub unsafe fn CmpHelperGE_f64_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_f64_f64(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_i32(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as isize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_i32(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_u8_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u8,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as i32 >= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u8_i32(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGE_u32_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 as usize >= *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u32_usize(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 as usize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_usize_u32(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

pub unsafe fn CmpHelperGE_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if *val1 >= *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGE_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if op_ge_strong_ordering((*val1).op_cmp(*val2), _CmpUnspecifiedParam { _empty: 0 }) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeDelta, TimeDelta>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGE_TimeTicks_TimeTicks(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeTicks,
    val2: *const TimeTicks,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if op_ge_strong_ordering((*val1).base.op_cmp((*val2).base), _CmpUnspecifiedParam { _empty: 0 }) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeTicks, TimeTicks>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGE_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const Stack_StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GE
    if op_ge(_CmpUnspecifiedParam { _empty: 0 }, op_cmp_void_ptr(*val2, *val1)) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_void_ptr_StackSlot(ret, expr1, expr2, val1, val2, c">=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_GT
pub unsafe fn CmpHelperGT_const_void_ptr_StackSlot(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const rt::c_void,
    val2: *const Stack_StackSlot,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > (*val2).to_void_ptr() as *const rt::c_void {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_const_void_ptr_StackSlot(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_f64_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const f64,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_f64_f64(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_i32_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const i32,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_i32_i32(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as isize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_i32(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_isize_isize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const isize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_isize(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_u32_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u32,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_u32_u32_i8_ptr_i8_ptr_u32_ref_u32_ref_i8_ptr_1448_8972a(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGT_usize_f64(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const f64,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as f64 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_usize_f64(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_usize_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 as usize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_usize_u32(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_usize_usize(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const usize,
    val2: *const usize,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_i8_ptr_1448_31b8d(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGT_u16_u32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u32,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 as u32 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u16_u32(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_u16_u16(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const u16,
    val2: *const u16,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if *val1 > *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_u16_u16(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_GCEpoch_GCEpoch(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const StrongAlias<GCEpochTag, u32>,
    val2: *const StrongAlias<GCEpochTag, u32>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(op_cmp(*val1, *val2), _CmpUnspecifiedParam { _empty: 0 }) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_GCEpoch_GCEpoch(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_ThreadTicks_ThreadTicks(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const ThreadTicks,
    val2: *const ThreadTicks,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
        (*val1).base.op_cmp((*val2).base),
        _CmpUnspecifiedParam { _empty: 0 },
    ) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<ThreadTicks, ThreadTicks>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperGT_Time_Time(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Time,
    val2: *const Time,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
        (*val1).base.op_cmp((*val2).base),
        _CmpUnspecifiedParam { _empty: 0 },
    ) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_Time_Time(ret, expr1, expr2, val1, val2, c">".as_ptr());
    }
}

pub unsafe fn CmpHelperGT_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TimeDelta,
    val2: *const TimeDelta,
) {
    // Implements the helper function for {ASSERT|EXPECT}_GT
    if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4((*val1).op_cmp(*val2), _CmpUnspecifiedParam { _empty: 0 })
    {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TimeDelta, TimeDelta>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c">".as_ptr(),
        );
    }
}

/// Helper template function for comparing floating-points.
///
/// Template parameter:
///
///   RawType: the raw floating-point type (either float or double)
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn CmpHelperFloatingPointEQ_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: f32,
    rhs_value: f32,
) {
    let lhs = <FloatingPoint<f32>>::new(lhs_value);
    let rhs = <FloatingPoint<f32>>::new(rhs_value);
    if lhs.AlmostEquals(&raw const rhs) {
        AssertionSuccess(ret);
        return;
    }
    rt::local!(lhs_ss, stringstream);
    stringstream::ctor(lhs_ss);
    let _lhs_ss = rt::guard(lhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(lhs_ss, -3), (6i32 + 2) as isize);
    ostream::op_shl_f32((lhs_ss as *mut u8).add(16) as *mut ostream, lhs_value);
    rt::local!(rhs_ss, stringstream);
    stringstream::ctor(rhs_ss);
    let _rhs_ss = rt::guard(rhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(rhs_ss, -3), (6i32 + 2) as isize);
    ostream::op_shl_f32((rhs_ss as *mut u8).add(16) as *mut ostream, rhs_value);
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        StringStreamToString(t_1.p(), lhs_ss);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                StringStreamToString(t_2.p(), rhs_ss);
                t_2.live()
            },
            false,
        );
    }
}

// The pure interface class that all value-parameterized tests inherit from.
// A value-parameterized class must inherit from both ::testing::Test and
// ::testing::WithParamInterface. In most cases that just means inheriting
// from ::testing::TestWithParam, but more complicated test hierarchies
// may need to inherit from Test and WithParamInterface at different levels.
//
// This interface has support for accessing the test parameter value via
// the GetParam() method.
//
// Use it with one of the parameter generator defining functions, like Range(),
// Values(), ValuesIn(), Bool(), Combine(), and ConvertGenerator<T>().
//
// class FooTest : public ::testing::TestWithParam<int> {
//  protected:
//   FooTest() {
//     // Can use GetParam() here.
//   }
//   ~FooTest() override {
//     // Can use GetParam() here.
//   }
//   void SetUp() override {
//     // Can use GetParam() here.
//   }
//   void TearDown override {
//     // Can use GetParam() here.
//   }
// };
// TEST_P(FooTest, DoesBar) {
//   // Can use GetParam() method here.
//   Foo foo;
//   ASSERT_TRUE(foo.DoesBar(GetParam()));
// }
// INSTANTIATE_TEST_SUITE_P(OneToTenRange, FooTest, ::testing::Range(1, 10));

pub static WithParamInterface_i32_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: WithParamInterface::<i32>::testing_dtor_5c19b,
            delete: |p0| unsafe {
                WithParamInterface::<i32>::testing_dtor_5c19b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<i32> {
    #[inline]
    pub unsafe fn testing_new_3ddaa() -> Self {
        Self {
            vptr: &raw const WithParamInterface_i32_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_new_cc475() -> Self {
        Self {
            vptr: &raw const WithParamInterface_FunctionId_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_new_6c52f() -> Self {
        Self {
            vptr: &raw const WithParamInterface_TrapHandlerStyle_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_5c19b(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_dtor_8e138(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_dtor_fe9c4(this: *mut Self) {}

    /// The current parameter value. Is also available in the test fixture's
    /// constructor.
    #[inline]
    pub unsafe fn testing_GetParam_f0e00() -> *const i32 {
        if !IsTrue(!(*WithParamInterface_i32_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_i32_parameter_.p()
    }

    #[inline]
    pub unsafe fn testing_GetParam_c392f() -> *const Runtime_FunctionId {
        if !IsTrue(!(*WithParamInterface_FunctionId_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_FunctionId_parameter_.p()
    }

    #[inline]
    pub unsafe fn testing_GetParam_6e697() -> *const TrapHandlerStyle {
        if !IsTrue(!(*WithParamInterface_TrapHandlerStyle_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_TrapHandlerStyle_parameter_.p()
    }

    /// Sets parameter value. The caller is responsible for making sure the value
    /// remains alive and unchanged throughout the current test.
    #[inline]
    pub unsafe fn SetParam(parameter: *const i32) { *WithParamInterface_i32_parameter_.p() = parameter; }

    #[inline]
    pub unsafe fn SetParam_FunctionId_ptr(parameter: *const Runtime_FunctionId) {
        *WithParamInterface_FunctionId_parameter_.p() = parameter;
    }

    #[inline]
    pub unsafe fn SetParam_TrapHandlerStyle_ptr(parameter: *const TrapHandlerStyle) {
        *WithParamInterface_TrapHandlerStyle_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_path_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<path>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<path> {
            destroy: WithParamInterface::<path>::testing_dtor_558e7,
            delete: |p0| unsafe {
                WithParamInterface::<path>::testing_dtor_558e7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<path> {
    #[inline]
    pub unsafe fn testing_new_bc44a() -> Self {
        Self {
            vptr: &raw const WithParamInterface_path_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_558e7(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_b2c23() -> *const path {
        if !IsTrue(!(*WithParamInterface_path_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_path_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_path_ptr(parameter: *const path) { *WithParamInterface_path_parameter_.p() = parameter; }
}

pub static WithParamInterface_tuple_bool_bool_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<tuple_bool_bool>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<tuple_bool_bool> {
        destroy: WithParamInterface::<tuple_bool_bool>::testing_dtor_0cdae,
        delete: |p0| unsafe {
            WithParamInterface::<tuple_bool_bool>::testing_dtor_0cdae(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<tuple_bool_bool> {
    #[inline]
    pub unsafe fn testing_new_8e985() -> Self {
        Self {
            vptr: &raw const WithParamInterface_tuple_bool_bool_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_0cdae(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_80a33() -> *const tuple_bool_bool {
        if !IsTrue(!(*WithParamInterface_tuple_bool_bool_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_tuple_bool_bool_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_bool_bool_ptr(parameter: *const tuple_bool_bool) {
        *WithParamInterface_tuple_bool_bool_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_tuple_i32_TestCaseData_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<tuple_i32_TestCaseData>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<tuple_i32_TestCaseData> {
        destroy: WithParamInterface::<tuple_i32_TestCaseData>::testing_dtor_d4495,
        delete: |p0| unsafe {
            WithParamInterface::<tuple_i32_TestCaseData>::testing_dtor_d4495(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<tuple_i32_TestCaseData> {
    #[inline]
    pub unsafe fn testing_new_55fe0() -> Self {
        Self {
            vptr: &raw const WithParamInterface_tuple_i32_TestCaseData_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_d4495(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_84335() -> *const tuple_i32_TestCaseData {
        if !IsTrue(!(*WithParamInterface_tuple_i32_TestCaseData_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_tuple_i32_TestCaseData_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_i32_TestCaseData_ptr(parameter: *const tuple_i32_TestCaseData) {
        *WithParamInterface_tuple_i32_TestCaseData_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_0b51_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<tuple_d5eb>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_d5eb> {
            destroy: WithParamInterface::<tuple_d5eb>::testing_dtor_ce820,
            delete: |p0| unsafe {
                WithParamInterface::<tuple_d5eb>::testing_dtor_ce820(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<tuple_d5eb> {
    #[inline]
    pub unsafe fn testing_new_75e57() -> Self {
        Self {
            vptr: &raw const WithParamInterface_0b51_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_ce820(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_9adea() -> *const tuple_d5eb {
        if !IsTrue(!(*WithParamInterface_0b51_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_0b51_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_d5eb_ptr(parameter: *const tuple_d5eb) {
        *WithParamInterface_0b51_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_3ae1_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<tuple_ce01>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ce01> {
            destroy: WithParamInterface::<tuple_ce01>::testing_dtor_1a074,
            delete: |p0| unsafe {
                WithParamInterface::<tuple_ce01>::testing_dtor_1a074(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<tuple_ce01> {
    #[inline]
    pub unsafe fn testing_new_582bb() -> Self {
        Self {
            vptr: &raw const WithParamInterface_3ae1_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_1a074(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_ab83f() -> *const tuple_ce01 {
        if !IsTrue(!(*WithParamInterface_3ae1_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_3ae1_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_ce01_ptr(parameter: *const tuple_ce01) {
        *WithParamInterface_3ae1_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_tuple_ParameterType_i32_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<tuple_ParameterType_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<tuple_ParameterType_i32> {
        destroy: WithParamInterface::<tuple_ParameterType_i32>::testing_dtor_81c3a,
        delete: |p0| unsafe {
            WithParamInterface::<tuple_ParameterType_i32>::testing_dtor_81c3a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<tuple_ParameterType_i32> {
    #[inline]
    pub unsafe fn testing_new_bed13() -> Self {
        Self {
            vptr: &raw const WithParamInterface_tuple_ParameterType_i32_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_81c3a(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_2f15b() -> *const tuple_ParameterType_i32 {
        if !IsTrue(!(*WithParamInterface_tuple_ParameterType_i32_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_tuple_ParameterType_i32_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_ParameterType_i32_ptr(parameter: *const tuple_ParameterType_i32) {
        *WithParamInterface_tuple_ParameterType_i32_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_tuple_ValueType_bool_SharedFlag_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_bool_SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<tuple_ValueType_bool_SharedFlag> {
        destroy: WithParamInterface::<tuple_ValueType_bool_SharedFlag>::testing_dtor_49829,
        delete: |p0| unsafe {
            WithParamInterface::<tuple_ValueType_bool_SharedFlag>::testing_dtor_49829(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<tuple_ValueType_bool_SharedFlag> {
    #[inline]
    pub unsafe fn testing_new_6a904() -> Self {
        Self {
            vptr: &raw const WithParamInterface_tuple_ValueType_bool_SharedFlag_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_49829(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_686a5() -> *const tuple_ValueType_bool_SharedFlag {
        if !IsTrue(!(*WithParamInterface_tuple_ValueType_bool_SharedFlag_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_tuple_ValueType_bool_SharedFlag_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_ValueType_bool_SharedFlag_ptr(parameter: *const tuple_ValueType_bool_SharedFlag) {
        *WithParamInterface_tuple_ValueType_bool_SharedFlag_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_tuple_ValueType_SharedFlag_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_SharedFlag>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<tuple_ValueType_SharedFlag> {
        destroy: WithParamInterface::<tuple_ValueType_SharedFlag>::testing_dtor_abbdc,
        delete: |p0| unsafe {
            WithParamInterface::<tuple_ValueType_SharedFlag>::testing_dtor_abbdc(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<tuple_ValueType_SharedFlag> {
    #[inline]
    pub unsafe fn testing_new_1e096() -> Self {
        Self {
            vptr: &raw const WithParamInterface_tuple_ValueType_SharedFlag_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_abbdc(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_dd133() -> *const tuple_ValueType_SharedFlag {
        if !IsTrue(!(*WithParamInterface_tuple_ValueType_SharedFlag_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_tuple_ValueType_SharedFlag_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_tuple_ValueType_SharedFlag_ptr(parameter: *const tuple_ValueType_SharedFlag) {
        *WithParamInterface_tuple_ValueType_SharedFlag_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_FlagAndName_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<FlagAndName>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<FlagAndName> {
            destroy: WithParamInterface::<FlagAndName>::testing_dtor_31b15,
            delete: |p0| unsafe {
                WithParamInterface::<FlagAndName>::testing_dtor_31b15(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<FlagAndName> {
    #[inline]
    pub unsafe fn testing_new_4f85e() -> Self {
        Self {
            vptr: &raw const WithParamInterface_FlagAndName_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_31b15(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_97cbe() -> *const FlagAndName {
        if !IsTrue(!(*WithParamInterface_FlagAndName_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_FlagAndName_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_FlagAndName_ptr(parameter: *const FlagAndName) {
        *WithParamInterface_FlagAndName_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_MachineType_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachineType> {
            destroy: WithParamInterface::<MachineType>::testing_dtor_498c5,
            delete: |p0| unsafe {
                WithParamInterface::<MachineType>::testing_dtor_498c5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<MachineType> {
    #[inline]
    pub unsafe fn testing_new_ce5b4() -> Self {
        Self {
            vptr: &raw const WithParamInterface_MachineType_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_498c5(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_59c3a() -> *const MachineType {
        if !IsTrue(!(*WithParamInterface_MachineType_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_MachineType_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_MachineType_ptr(parameter: *const MachineType) {
        *WithParamInterface_MachineType_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_MicrotaskQueueTestConfig_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<MicrotaskQueueTestConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<MicrotaskQueueTestConfig> {
        destroy: WithParamInterface::<MicrotaskQueueTestConfig>::testing_dtor_55d5a,
        delete: |p0| unsafe {
            WithParamInterface::<MicrotaskQueueTestConfig>::testing_dtor_55d5a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<MicrotaskQueueTestConfig> {
    #[inline]
    pub unsafe fn testing_new_92380() -> Self {
        Self {
            vptr: &raw const WithParamInterface_MicrotaskQueueTestConfig_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_55d5a(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_8a41f() -> *const MicrotaskQueueTestConfig {
        if !IsTrue(!(*WithParamInterface_MicrotaskQueueTestConfig_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_MicrotaskQueueTestConfig_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_MicrotaskQueueTestConfig_ptr(parameter: *const MicrotaskQueueTestConfig) {
        *WithParamInterface_MicrotaskQueueTestConfig_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_FunctionId_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: WithParamInterface::<i32>::testing_dtor_8e138,
            delete: |p0| unsafe {
                WithParamInterface::<i32>::testing_dtor_8e138(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WithParamInterface_ElementAccess_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ElementAccess> {
            destroy: WithParamInterface::<ElementAccess>::testing_dtor_57210,
            delete: |p0| unsafe {
                WithParamInterface::<ElementAccess>::testing_dtor_57210(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<ElementAccess> {
    #[inline]
    pub unsafe fn testing_new_71ff4() -> Self {
        Self {
            vptr: &raw const WithParamInterface_ElementAccess_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_57210(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_f18ec() -> *const ElementAccess {
        if !IsTrue(!(*WithParamInterface_ElementAccess_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_ElementAccess_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_ElementAccess_ptr(parameter: *const ElementAccess) {
        *WithParamInterface_ElementAccess_parameter_.p() = parameter;
    }
}

pub static testing_WithParamInterface_SharedOperator_VTABLE_e162a: rt::Const<(
    rt::VTable<WithParamInterface_vtable<SharedOperator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<SharedOperator> {
        destroy: WithParamInterface::<SharedOperator>::testing_dtor_423c8,
        delete: |p0| unsafe {
            WithParamInterface::<SharedOperator>::testing_dtor_423c8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<SharedOperator> {
    #[inline]
    pub unsafe fn testing_new_b049b() -> Self {
        Self {
            vptr: &raw const testing_WithParamInterface_SharedOperator_VTABLE_e162a.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_423c8(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_9189c() -> *const SharedOperator {
        if !IsTrue(!(*testing_WithParamInterface_SharedOperator_parameter__ba242.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *testing_WithParamInterface_SharedOperator_parameter__ba242.p()
    }

    #[inline]
    pub unsafe fn testing_SetParam_SharedOperator_ptr_28c01(parameter: *const SharedOperator) {
        *testing_WithParamInterface_SharedOperator_parameter__ba242.p() = parameter;
    }
}

pub static testing_WithParamInterface_SharedOperator_VTABLE_d1d6e: rt::Const<(
    rt::VTable<WithParamInterface_vtable<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                WithParamInterface_vtable::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator> {
                    destroy: WithParamInterface::<
                        crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
                    >::testing_dtor_4febb,
                    delete: |p0| unsafe {
                        WithParamInterface::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>::testing_dtor_4febb(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    _of: std::marker::PhantomData,
                },
        },
    ),
);

impl WithParamInterface<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator> {
    #[inline]
    pub unsafe fn testing_new_5cde6() -> Self {
        Self {
            vptr: &raw const testing_WithParamInterface_SharedOperator_VTABLE_d1d6e.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_4febb(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_03f1b()
    -> *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator {
        if !IsTrue(!(*testing_WithParamInterface_SharedOperator_parameter__90d60.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *testing_WithParamInterface_SharedOperator_parameter__90d60.p()
    }

    #[inline]
    pub unsafe fn testing_SetParam_SharedOperator_ptr_0628c(
        parameter: *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
    ) {
        *testing_WithParamInterface_SharedOperator_parameter__90d60.p() = parameter;
    }
}

pub static WithParamInterface_PureOperator_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<PureOperator>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<PureOperator> {
            destroy: WithParamInterface::<PureOperator>::testing_dtor_fb2c8,
            delete: |p0| unsafe {
                WithParamInterface::<PureOperator>::testing_dtor_fb2c8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<PureOperator> {
    #[inline]
    pub unsafe fn testing_new_41b53() -> Self {
        Self {
            vptr: &raw const WithParamInterface_PureOperator_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_fb2c8(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_388ec() -> *const PureOperator {
        if !IsTrue(!(*WithParamInterface_PureOperator_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_PureOperator_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_PureOperator_ptr(parameter: *const PureOperator) {
        *WithParamInterface_PureOperator_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_BinaryOperation_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<BinaryOperation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<BinaryOperation> {
        destroy: WithParamInterface::<BinaryOperation>::testing_dtor_2df8d,
        delete: |p0| unsafe {
            WithParamInterface::<BinaryOperation>::testing_dtor_2df8d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<BinaryOperation> {
    #[inline]
    pub unsafe fn testing_new_2529f() -> Self {
        Self {
            vptr: &raw const WithParamInterface_BinaryOperation_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_2df8d(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_51a16() -> *const BinaryOperation {
        if !IsTrue(!(*WithParamInterface_BinaryOperation_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_BinaryOperation_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_BinaryOperation_ptr(parameter: *const BinaryOperation) {
        *WithParamInterface_BinaryOperation_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_LoadWithToInt64Extension_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<LoadWithToInt64Extension> {
        destroy: WithParamInterface::<LoadWithToInt64Extension>::testing_dtor_9a816,
        delete: |p0| unsafe {
            WithParamInterface::<LoadWithToInt64Extension>::testing_dtor_9a816(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<LoadWithToInt64Extension> {
    #[inline]
    pub unsafe fn testing_new_e0f99() -> Self {
        Self {
            vptr: &raw const WithParamInterface_LoadWithToInt64Extension_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_9a816(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_790c6() -> *const LoadWithToInt64Extension {
        if !IsTrue(!(*WithParamInterface_LoadWithToInt64Extension_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_LoadWithToInt64Extension_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_LoadWithToInt64Extension_ptr(parameter: *const LoadWithToInt64Extension) {
        *WithParamInterface_LoadWithToInt64Extension_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_MachInst2_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<MachInst2>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachInst2> {
            destroy: WithParamInterface::<MachInst2>::testing_dtor_95ad1,
            delete: |p0| unsafe {
                WithParamInterface::<MachInst2>::testing_dtor_95ad1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<MachInst2> {
    #[inline]
    pub unsafe fn testing_new_94f4d() -> Self {
        Self {
            vptr: &raw const WithParamInterface_MachInst2_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_95ad1(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_6f299() -> *const MachInst2 {
        if !IsTrue(!(*WithParamInterface_MachInst2_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_MachInst2_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_MachInst2_ptr(parameter: *const MachInst2) {
        *WithParamInterface_MachInst2_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_MemoryAccess_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<MemoryAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MemoryAccess> {
            destroy: WithParamInterface::<MemoryAccess>::testing_dtor_1ea98,
            delete: |p0| unsafe {
                WithParamInterface::<MemoryAccess>::testing_dtor_1ea98(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<MemoryAccess> {
    #[inline]
    pub unsafe fn testing_new_39a72() -> Self {
        Self {
            vptr: &raw const WithParamInterface_MemoryAccess_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_1ea98(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_eb0a1() -> *const MemoryAccess {
        if !IsTrue(!(*WithParamInterface_MemoryAccess_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_MemoryAccess_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_MemoryAccess_ptr(parameter: *const MemoryAccess) {
        *WithParamInterface_MemoryAccess_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_AddOrSub128_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<AddOrSub128>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<AddOrSub128> {
            destroy: WithParamInterface::<AddOrSub128>::testing_dtor_6304a,
            delete: |p0| unsafe {
                WithParamInterface::<AddOrSub128>::testing_dtor_6304a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<AddOrSub128> {
    #[inline]
    pub unsafe fn testing_new_866f4() -> Self {
        Self {
            vptr: &raw const WithParamInterface_AddOrSub128_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_6304a(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_60aca() -> *const AddOrSub128 {
        if !IsTrue(!(*WithParamInterface_AddOrSub128_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_AddOrSub128_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_AddOrSub128_ptr(parameter: *const AddOrSub128) {
        *WithParamInterface_AddOrSub128_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_ArchShuffle_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<ArchShuffle>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ArchShuffle> {
            destroy: WithParamInterface::<ArchShuffle>::testing_dtor_435cd,
            delete: |p0| unsafe {
                WithParamInterface::<ArchShuffle>::testing_dtor_435cd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<ArchShuffle> {
    #[inline]
    pub unsafe fn testing_new_0f4cd() -> Self {
        Self {
            vptr: &raw const WithParamInterface_ArchShuffle_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_435cd(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_30018() -> *const ArchShuffle {
        if !IsTrue(!(*WithParamInterface_ArchShuffle_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_ArchShuffle_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_ArchShuffle_ptr(parameter: *const ArchShuffle) {
        *WithParamInterface_ArchShuffle_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_BoundedLoop_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<BoundedLoop>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BoundedLoop> {
            destroy: WithParamInterface::<BoundedLoop>::testing_dtor_46039,
            delete: |p0| unsafe {
                WithParamInterface::<BoundedLoop>::testing_dtor_46039(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<BoundedLoop> {
    #[inline]
    pub unsafe fn testing_new_b8ee8() -> Self {
        Self {
            vptr: &raw const WithParamInterface_BoundedLoop_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_46039(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_75e51() -> *const BoundedLoop {
        if !IsTrue(!(*WithParamInterface_BoundedLoop_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_BoundedLoop_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_BoundedLoop_ptr(parameter: *const BoundedLoop) {
        *WithParamInterface_BoundedLoop_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_BoundedPartialLoop_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<BoundedPartialLoop>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<BoundedPartialLoop> {
        destroy: WithParamInterface::<BoundedPartialLoop>::testing_dtor_24bca,
        delete: |p0| unsafe {
            WithParamInterface::<BoundedPartialLoop>::testing_dtor_24bca(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<BoundedPartialLoop> {
    #[inline]
    pub unsafe fn testing_new_5217f() -> Self {
        Self {
            vptr: &raw const WithParamInterface_BoundedPartialLoop_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_24bca(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_3ab6c() -> *const BoundedPartialLoop {
        if !IsTrue(!(*WithParamInterface_BoundedPartialLoop_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_BoundedPartialLoop_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_BoundedPartialLoop_ptr(parameter: *const BoundedPartialLoop) {
        *WithParamInterface_BoundedPartialLoop_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_OverflowBinopOp_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<OverflowBinopOp>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<OverflowBinopOp> {
        destroy: WithParamInterface::<OverflowBinopOp>::testing_dtor_008b4,
        delete: |p0| unsafe {
            WithParamInterface::<OverflowBinopOp>::testing_dtor_008b4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<OverflowBinopOp> {
    #[inline]
    pub unsafe fn testing_new_fbe36() -> Self {
        Self {
            vptr: &raw const WithParamInterface_OverflowBinopOp_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_008b4(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_1644f() -> *const OverflowBinopOp {
        if !IsTrue(!(*WithParamInterface_OverflowBinopOp_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_OverflowBinopOp_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_OverflowBinopOp_ptr(parameter: *const OverflowBinopOp) {
        *WithParamInterface_OverflowBinopOp_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_ShuffleWithZeroInput_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<ShuffleWithZeroInput> {
        destroy: WithParamInterface::<ShuffleWithZeroInput>::testing_dtor_ae585,
        delete: |p0| unsafe {
            WithParamInterface::<ShuffleWithZeroInput>::testing_dtor_ae585(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<ShuffleWithZeroInput> {
    #[inline]
    pub unsafe fn testing_new_4ce6e() -> Self {
        Self {
            vptr: &raw const WithParamInterface_ShuffleWithZeroInput_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_ae585(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_2cb78() -> *const ShuffleWithZeroInput {
        if !IsTrue(!(*WithParamInterface_ShuffleWithZeroInput_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_ShuffleWithZeroInput_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_ShuffleWithZeroInput_ptr(parameter: *const ShuffleWithZeroInput) {
        *WithParamInterface_ShuffleWithZeroInput_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_SwizzleConstants_VTABLE: rt::Const<(
    rt::VTable<WithParamInterface_vtable<SwizzleConstants>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithParamInterface_vtable::<SwizzleConstants> {
        destroy: WithParamInterface::<SwizzleConstants>::testing_dtor_65b7d,
        delete: |p0| unsafe {
            WithParamInterface::<SwizzleConstants>::testing_dtor_65b7d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

impl WithParamInterface<SwizzleConstants> {
    #[inline]
    pub unsafe fn testing_new_3bb0c() -> Self {
        Self {
            vptr: &raw const WithParamInterface_SwizzleConstants_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_65b7d(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_26b85() -> *const SwizzleConstants {
        if !IsTrue(!(*WithParamInterface_SwizzleConstants_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_SwizzleConstants_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_SwizzleConstants_ptr(parameter: *const SwizzleConstants) {
        *WithParamInterface_SwizzleConstants_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_AddressType_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<AddressType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<AddressType> {
            destroy: WithParamInterface::<AddressType>::testing_dtor_015ca,
            delete: |p0| unsafe {
                WithParamInterface::<AddressType>::testing_dtor_015ca(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<AddressType> {
    #[inline]
    pub unsafe fn testing_new_7c895() -> Self {
        Self {
            vptr: &raw const WithParamInterface_AddressType_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_015ca(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_d6368() -> *const AddressType {
        if !IsTrue(!(*WithParamInterface_AddressType_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_AddressType_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_AddressType_ptr(parameter: *const AddressType) {
        *WithParamInterface_AddressType_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_CompileType_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<CompileType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: WithParamInterface::<CompileType>::testing_dtor_41dc4,
            delete: |p0| unsafe {
                WithParamInterface::<CompileType>::testing_dtor_41dc4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

impl WithParamInterface<CompileType> {
    #[inline]
    pub unsafe fn testing_new_3fd73() -> Self {
        Self {
            vptr: &raw const WithParamInterface_CompileType_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_41dc4(this: *mut Self) {}

    #[inline]
    pub unsafe fn testing_GetParam_18024() -> *const CompileType {
        if !IsTrue(!(*WithParamInterface_CompileType_parameter_.p()).is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest.h".as_ptr(),
                    1711,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_1.live()),
                            c"Condition parameter_ != nullptr failed. ".as_ptr(),
                        ),
                        c"GetParam() can only be called inside a value-parameterized test ".as_ptr(),
                    ),
                    c"-- did you intend to write TEST_P instead of TEST_F?".as_ptr(),
                );
            }
        }
        *WithParamInterface_CompileType_parameter_.p()
    }

    #[inline]
    pub unsafe fn SetParam_CompileType_ptr(parameter: *const CompileType) {
        *WithParamInterface_CompileType_parameter_.p() = parameter;
    }
}

pub static WithParamInterface_TrapHandlerStyle_VTABLE: rt::Const<(rt::VTable<WithParamInterface_vtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: WithParamInterface::<i32>::testing_dtor_fe9c4,
            delete: |p0| unsafe {
                WithParamInterface::<i32>::testing_dtor_fe9c4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static WithParamInterface_i32_parameter_: rt::Global<*const i32> = rt::Global::new(std::ptr::null::<i32>());

pub static WithParamInterface_path_parameter_: rt::Global<*const path> = rt::Global::new(std::ptr::null::<path>());

pub static WithParamInterface_tuple_bool_bool_parameter_: rt::Global<*const tuple_bool_bool> =
    rt::Global::new(std::ptr::null::<tuple_bool_bool>());

pub static WithParamInterface_tuple_i32_TestCaseData_parameter_: rt::Global<*const tuple_i32_TestCaseData> =
    rt::Global::new(std::ptr::null::<tuple_i32_TestCaseData>());

pub static WithParamInterface_0b51_parameter_: rt::Global<*const tuple_d5eb> =
    rt::Global::new(std::ptr::null::<tuple_d5eb>());

pub static WithParamInterface_3ae1_parameter_: rt::Global<*const tuple_ce01> =
    rt::Global::new(std::ptr::null::<tuple_ce01>());

pub static WithParamInterface_tuple_ParameterType_i32_parameter_: rt::Global<*const tuple_ParameterType_i32> =
    rt::Global::new(std::ptr::null::<tuple_ParameterType_i32>());

pub static WithParamInterface_tuple_ValueType_bool_SharedFlag_parameter_: rt::Global<
    *const tuple_ValueType_bool_SharedFlag,
> = rt::Global::new(std::ptr::null::<tuple_ValueType_bool_SharedFlag>());

pub static WithParamInterface_tuple_ValueType_SharedFlag_parameter_: rt::Global<*const tuple_ValueType_SharedFlag> =
    rt::Global::new(std::ptr::null::<tuple_ValueType_SharedFlag>());

pub static WithParamInterface_FlagAndName_parameter_: rt::Global<*const FlagAndName> =
    rt::Global::new(std::ptr::null::<FlagAndName>());

pub static WithParamInterface_MachineType_parameter_: rt::Global<*const MachineType> =
    rt::Global::new(std::ptr::null::<MachineType>());

pub static WithParamInterface_MicrotaskQueueTestConfig_parameter_: rt::Global<*const MicrotaskQueueTestConfig> =
    rt::Global::new(std::ptr::null::<MicrotaskQueueTestConfig>());

pub static WithParamInterface_FunctionId_parameter_: rt::Global<*const Runtime_FunctionId> =
    rt::Global::new(std::ptr::null::<Runtime_FunctionId>());

pub static WithParamInterface_ElementAccess_parameter_: rt::Global<*const ElementAccess> =
    rt::Global::new(std::ptr::null::<ElementAccess>());

pub static testing_WithParamInterface_SharedOperator_parameter__ba242: rt::Global<*const SharedOperator> =
    rt::Global::new(std::ptr::null::<SharedOperator>());

pub static testing_WithParamInterface_SharedOperator_parameter__90d60: rt::Global<
    *const crate::test_::unittests::compiler::js_operator_unittest::SharedOperator,
> = rt::Global::new(std::ptr::null::<crate::test_::unittests::compiler::js_operator_unittest::SharedOperator>());

pub static WithParamInterface_PureOperator_parameter_: rt::Global<*const PureOperator> =
    rt::Global::new(std::ptr::null::<PureOperator>());

pub static WithParamInterface_BinaryOperation_parameter_: rt::Global<*const BinaryOperation> =
    rt::Global::new(std::ptr::null::<BinaryOperation>());

pub static WithParamInterface_LoadWithToInt64Extension_parameter_: rt::Global<*const LoadWithToInt64Extension> =
    rt::Global::new(std::ptr::null::<LoadWithToInt64Extension>());

pub static WithParamInterface_MachInst2_parameter_: rt::Global<*const MachInst2> =
    rt::Global::new(std::ptr::null::<MachInst2>());

pub static WithParamInterface_MemoryAccess_parameter_: rt::Global<*const MemoryAccess> =
    rt::Global::new(std::ptr::null::<MemoryAccess>());

pub static WithParamInterface_AddOrSub128_parameter_: rt::Global<*const AddOrSub128> =
    rt::Global::new(std::ptr::null::<AddOrSub128>());

pub static WithParamInterface_ArchShuffle_parameter_: rt::Global<*const ArchShuffle> =
    rt::Global::new(std::ptr::null::<ArchShuffle>());

pub static WithParamInterface_BoundedLoop_parameter_: rt::Global<*const BoundedLoop> =
    rt::Global::new(std::ptr::null::<BoundedLoop>());

pub static WithParamInterface_BoundedPartialLoop_parameter_: rt::Global<*const BoundedPartialLoop> =
    rt::Global::new(std::ptr::null::<BoundedPartialLoop>());

pub static WithParamInterface_OverflowBinopOp_parameter_: rt::Global<*const OverflowBinopOp> =
    rt::Global::new(std::ptr::null::<OverflowBinopOp>());

pub static WithParamInterface_ShuffleWithZeroInput_parameter_: rt::Global<*const ShuffleWithZeroInput> =
    rt::Global::new(std::ptr::null::<ShuffleWithZeroInput>());

pub static WithParamInterface_SwizzleConstants_parameter_: rt::Global<*const SwizzleConstants> =
    rt::Global::new(std::ptr::null::<SwizzleConstants>());

pub static WithParamInterface_AddressType_parameter_: rt::Global<*const AddressType> =
    rt::Global::new(std::ptr::null::<AddressType>());

pub static WithParamInterface_CompileType_parameter_: rt::Global<*const CompileType> =
    rt::Global::new(std::ptr::null::<CompileType>());

pub static WithParamInterface_TrapHandlerStyle_parameter_: rt::Global<*const TrapHandlerStyle> =
    rt::Global::new(std::ptr::null::<TrapHandlerStyle>());

// Most value-parameterized classes can ignore the existence of
// WithParamInterface, and can just inherit from ::testing::TestWithParam.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_i32 {
    pub base_Test: Test,
    pub base_WithParamInterface_i32: WithParamInterface<i32>,
}

pub static TestWithParam_i32_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<i32, TestWithParam_i32>>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<i32, TestWithParam_i32> {
            destroy: TestWithParam_i32::dtor,
            delete: |p0| unsafe {
                TestWithParam_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe { TestWithParam_i32::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_i32) },
            delete: |p0| unsafe {
                TestWithParam_i32::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_i32);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_i32 = WithParamInterface::<i32>::testing_new_3ddaa();
        (*this).base_Test.vptr = &raw const TestWithParam_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_i32.vptr = &raw const TestWithParam_i32_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<i32>::testing_dtor_5c19b(&raw mut (*this).base_WithParamInterface_i32);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_tuple_ValueType_bool_SharedFlag {
    pub base_Test: Test,
    pub base_WithParamInterface_tuple_ValueType_bool_SharedFlag: WithParamInterface<tuple_ValueType_bool_SharedFlag>,
}

pub static TestWithParam_tuple_ValueType_bool_SharedFlag_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<tuple_ValueType_bool_SharedFlag, TestWithParam_tuple_ValueType_bool_SharedFlag>>,
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_bool_SharedFlag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<tuple_ValueType_bool_SharedFlag, TestWithParam_tuple_ValueType_bool_SharedFlag> {
            destroy: TestWithParam_tuple_ValueType_bool_SharedFlag::dtor,
            delete: |p0| unsafe {
                TestWithParam_tuple_ValueType_bool_SharedFlag::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ValueType_bool_SharedFlag> {
            destroy: |p0| unsafe {
                TestWithParam_tuple_ValueType_bool_SharedFlag::dtor(
                    (p0 as *mut u8).sub(16) as *mut TestWithParam_tuple_ValueType_bool_SharedFlag
                )
            },
            delete: |p0| unsafe {
                TestWithParam_tuple_ValueType_bool_SharedFlag::dtor(
                    (p0 as *mut u8).sub(16) as *mut TestWithParam_tuple_ValueType_bool_SharedFlag
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_tuple_ValueType_bool_SharedFlag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_tuple_ValueType_bool_SharedFlag =
            WithParamInterface::<tuple_ValueType_bool_SharedFlag>::testing_new_6a904();
        (*this).base_Test.vptr =
            &raw const TestWithParam_tuple_ValueType_bool_SharedFlag_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const TestWithParam_tuple_ValueType_bool_SharedFlag_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_ValueType_bool_SharedFlag>::testing_dtor_49829(
            &raw mut (*this).base_WithParamInterface_tuple_ValueType_bool_SharedFlag,
        );
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_tuple_ValueType_SharedFlag {
    pub base_Test: Test,
    pub base_WithParamInterface_tuple_ValueType_SharedFlag: WithParamInterface<tuple_ValueType_SharedFlag>,
}

pub static TestWithParam_tuple_ValueType_SharedFlag_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<tuple_ValueType_SharedFlag, TestWithParam_tuple_ValueType_SharedFlag>>,
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_SharedFlag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<tuple_ValueType_SharedFlag, TestWithParam_tuple_ValueType_SharedFlag> {
            destroy: TestWithParam_tuple_ValueType_SharedFlag::dtor,
            delete: |p0| unsafe {
                TestWithParam_tuple_ValueType_SharedFlag::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ValueType_SharedFlag> {
            destroy: |p0| unsafe {
                TestWithParam_tuple_ValueType_SharedFlag::dtor(
                    (p0 as *mut u8).sub(16) as *mut TestWithParam_tuple_ValueType_SharedFlag
                )
            },
            delete: |p0| unsafe {
                TestWithParam_tuple_ValueType_SharedFlag::dtor(
                    (p0 as *mut u8).sub(16) as *mut TestWithParam_tuple_ValueType_SharedFlag
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_tuple_ValueType_SharedFlag {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_tuple_ValueType_SharedFlag =
            WithParamInterface::<tuple_ValueType_SharedFlag>::testing_new_1e096();
        (*this).base_Test.vptr =
            &raw const TestWithParam_tuple_ValueType_SharedFlag_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const TestWithParam_tuple_ValueType_SharedFlag_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_ValueType_SharedFlag>::testing_dtor_abbdc(
            &raw mut (*this).base_WithParamInterface_tuple_ValueType_SharedFlag,
        );
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_FlagAndName {
    pub base_Test: Test,
    pub base_WithParamInterface_FlagAndName: WithParamInterface<FlagAndName>,
}

pub static TestWithParam_FlagAndName_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<FlagAndName, TestWithParam_FlagAndName>>,
    rt::VTable<WithParamInterface_vtable<FlagAndName>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<FlagAndName, TestWithParam_FlagAndName> {
            destroy: TestWithParam_FlagAndName::dtor,
            delete: |p0| unsafe {
                TestWithParam_FlagAndName::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<FlagAndName> {
            destroy: |p0| unsafe {
                TestWithParam_FlagAndName::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_FlagAndName)
            },
            delete: |p0| unsafe {
                TestWithParam_FlagAndName::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_FlagAndName);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_FlagAndName {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_FlagAndName = WithParamInterface::<FlagAndName>::testing_new_4f85e();
        (*this).base_Test.vptr = &raw const TestWithParam_FlagAndName_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_FlagAndName.vptr =
            &raw const TestWithParam_FlagAndName_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<FlagAndName>::testing_dtor_31b15(&raw mut (*this).base_WithParamInterface_FlagAndName);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_AddressType {
    pub base_Test: Test,
    pub base_WithParamInterface_AddressType: WithParamInterface<AddressType>,
}

pub static TestWithParam_AddressType_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<AddressType, TestWithParam_AddressType>>,
    rt::VTable<WithParamInterface_vtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<AddressType, TestWithParam_AddressType> {
            destroy: TestWithParam_AddressType::dtor,
            delete: |p0| unsafe {
                TestWithParam_AddressType::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<AddressType> {
            destroy: |p0| unsafe {
                TestWithParam_AddressType::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_AddressType)
            },
            delete: |p0| unsafe {
                TestWithParam_AddressType::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_AddressType);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_AddressType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_AddressType = WithParamInterface::<AddressType>::testing_new_7c895();
        (*this).base_Test.vptr = &raw const TestWithParam_AddressType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_AddressType.vptr =
            &raw const TestWithParam_AddressType_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<AddressType>::testing_dtor_015ca(&raw mut (*this).base_WithParamInterface_AddressType);
        Test::dtor(this as *mut Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_CompileType {
    pub base_Test: Test,
    pub base_WithParamInterface_CompileType: WithParamInterface<CompileType>,
}

pub static TestWithParam_CompileType_VTABLE: rt::Const<(
    rt::VTable<TestWithParam_vtable<CompileType, TestWithParam_CompileType>>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithParam_vtable::<CompileType, TestWithParam_CompileType> {
            destroy: TestWithParam_CompileType::dtor,
            delete: |p0| unsafe {
                TestWithParam_CompileType::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                TestWithParam_CompileType::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_CompileType)
            },
            delete: |p0| unsafe {
                TestWithParam_CompileType::dtor((p0 as *mut u8).sub(16) as *mut TestWithParam_CompileType);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TestWithParam_CompileType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base_WithParamInterface_CompileType = WithParamInterface::<CompileType>::testing_new_3fd73();
        (*this).base_Test.vptr = &raw const TestWithParam_CompileType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_CompileType.vptr =
            &raw const TestWithParam_CompileType_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<CompileType>::testing_dtor_41dc4(&raw mut (*this).base_WithParamInterface_CompileType);
        Test::dtor(this as *mut Test);
    }
}

impl ScopedTrace {
    // The c'tor pushes the given source file location and message onto
    // a trace stack maintained by Google Test.

    /// Template version. Uses Message() to convert the values into strings.
    /// Slow, but flexible.
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, file: *const i8, line: i32, message: *const i32) {
        {
            rt::temp!(t_2, Message);
            rt::temp!(t_1, basic_string<i8>);
            Message::GetString(
                t_1.p(),
                Message::op_shl_i32(
                    {
                        Message::ctor(t_2.p());
                        t_2.live()
                    },
                    *message,
                ),
            );
            Self::PushTrace(this, file, line, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor_Message(this: *mut Self, file: *const i8, line: i32, message: *const Message) {
        {
            rt::temp!(t_2, Message);
            rt::temp!(t_1, basic_string<i8>);
            Message::GetString(
                t_1.p(),
                Message::op_shl_Message(
                    {
                        Message::ctor(t_2.p());
                        t_2.live()
                    },
                    message,
                ),
            );
            Self::PushTrace(this, file, line, t_1.live());
        }
    }
}

/// Dynamically registers a test with the framework.
///
/// This is an advanced API only to be used when the `TEST` macros are
/// insufficient. The macros should be preferred when possible, as they avoid
/// most of the complexity of calling this function.
///
/// The `factory` argument is a factory callable (move-constructible) object or
/// function pointer that creates a new instance of the Test object. It
/// handles ownership to the caller. The signature of the callable is
/// `Fixture*()`, where `Fixture` is the test fixture class for the test. All
/// tests registered with the same `test_suite_name` must return the same
/// fixture type. This is checked at runtime.
///
/// The framework will infer the fixture class from the factory and will call
/// the `SetUpTestSuite` and `TearDownTestSuite` for it.
///
/// Must be called before `RUN_ALL_TESTS()` is invoked, otherwise behavior is
/// undefined.
///
/// Use case example:
///
/// class MyFixture : public ::testing::Test {
///  public:
///   // All of these optional, just like in regular macro usage.
///   static void SetUpTestSuite() { ... }
///   static void TearDownTestSuite() { ... }
///   void SetUp() override { ... }
///   void TearDown() override { ... }
/// };
///
/// class MyTest : public MyFixture {
///  public:
///   explicit MyTest(int data) : data_(data) {}
///   void TestBody() override { ... }
///
///  private:
///   int data_;
/// };
///
/// void RegisterMyTests(const std::vector<int>& values) {
///   for (int v : values) {
///     ::testing::RegisterTest(
///         "MyFixture", ("Test" + std::to_string(v)).c_str(), nullptr,
///         std::to_string(v).c_str(),
///         __FILE__, __LINE__,
///         // Important to use the fixture type as the return type here.
///         [=]() -> MyFixture* { return new MyTest(v); });
///   }
/// }
/// ...
/// int main(int argc, char** argv) {
///   ::testing::InitGoogleTest(&argc, argv);
///   std::vector<int> values_to_test = LoadValuesFromConfig();
///   RegisterMyTests(values_to_test);
///   ...
///   return RUN_ALL_TESTS();
/// }
///
pub unsafe fn testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_f4fc3(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut RegisterFuzzTestAsGTest_Lambda<Test>,
) -> *mut TestInfo {
    rt::temp!(t_1, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, RegisterFuzzTestAsGTest_Lambda<Test>);
    <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), file, rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_Test(),
        SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(file, line),
        SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(file, line),
        {
            let p_4 = rt::operator_new(size_of::<RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<Test>>>())
                as *mut RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<Test>>;
            RegisterFuzzTestAsGTest_Lambda::<Test>::ctor(t_5.p(), factory);
            RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<Test>>::testing_ctor_Lambda_96ed9(
                p_4,
                t_5.live(),
            );
            p_4
        } as *mut TestFactoryBase,
    )
}

pub unsafe fn testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_aca53(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>,
) -> *mut TestInfo {
    rt::temp!(t_1, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>);
    <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), file, rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_GTest_TestAdaptor(),
        SuiteApiResolver::<GTest_TestAdaptor>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_d8328(file, line),
        SuiteApiResolver::<GTest_TestAdaptor>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_fd071(file, line),
        {
            let p_4 = rt::operator_new(size_of::<
                RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>,
            >())
                as *mut RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>;
            RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::ctor(t_5.p(), factory);
            RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>::testing_ctor_Lambda_f2e41(
                p_4,
                t_5.live(),
            );
            p_4
        } as *mut TestFactoryBase,
    )
}

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_83bc4: rt::Const<(
    rt::VTable<RegisterTest_FactoryImpl_vtable<RegisterFuzzTestAsGTest_Lambda<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterTest_FactoryImpl_vtable::<RegisterFuzzTestAsGTest_Lambda<Test>> {
        destroy: RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<Test>>::testing_dtor_22e0f,
        delete: |p0| unsafe {
            RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<Test>>::testing_dtor_22e0f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<Test>>::testing_CreateTest_9db0e,
    },
},));

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_6df44: rt::Const<(
    rt::VTable<RegisterTest_FactoryImpl_vtable<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterTest_FactoryImpl_vtable::<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>> {
        destroy: RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>::testing_dtor_c075e,
        delete: |p0| unsafe {
            RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>::testing_dtor_c075e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest:
            RegisterTest_FactoryImpl::<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>>::testing_CreateTest_f6063,
    },
},));

impl RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>> {
    #[inline]
    pub unsafe fn testing_dtor_c075e(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_6df44.0.0.slots as *const rt::Table;
        RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_f2e41(
        this: *mut Self,
        f: *mut RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>,
    ) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_6df44.0.0.slots as *const rt::Table;
        RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::ctor(&raw mut (*this).factory_, f);
    }

    #[inline]
    pub unsafe fn testing_CreateTest_f6063(this: *mut Self) -> *mut Test {
        RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::local_call_35eea(&raw mut (*this).factory_) as *mut Test
    }
}

impl RegisterTest_FactoryImpl<RegisterFuzzTestAsGTest_Lambda<Test>> {
    #[inline]
    pub unsafe fn testing_dtor_22e0f(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_83bc4.0.0.slots as *const rt::Table;
        RegisterFuzzTestAsGTest_Lambda::<Test>::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_96ed9(this: *mut Self, f: *mut RegisterFuzzTestAsGTest_Lambda<Test>) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_83bc4.0.0.slots as *const rt::Table;
        RegisterFuzzTestAsGTest_Lambda::<Test>::ctor(&raw mut (*this).factory_, f);
    }

    #[inline]
    pub unsafe fn testing_CreateTest_9db0e(this: *mut Self) -> *mut Test {
        RegisterFuzzTestAsGTest_Lambda::<Test>::local_call_c6fff(&raw mut (*this).factory_)
    }
}
