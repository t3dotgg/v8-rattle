// Copyright 2007, Google Inc.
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
// From third_party/googletest/src/googletest/include/gtest/gtest-matchers.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__functional::operations::__Cr_equal_to_ba65a;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_25e6_125e6, __Cr_unique_ptr_37d2_737d2, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b9cf3,
    unique_ptr_13c8, unique_ptr_1407, unique_ptr_2fe9, unique_ptr_3617, unique_ptr_6717, unique_ptr_6735,
    unique_ptr_715f, unique_ptr_9360, unique_ptr_IdleTask, unique_ptr_ce25, unique_ptr_f038, unique_ptr_f767,
};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_string, vector_u16};
use crate::lib::map::map_u32_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_122e, tuple_FunctionRef_fn, tuple_Isolate_ptr_8b82,
    tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr_458a, tuple_Node_ptr_Node_ptr,
    tuple_Node_ptr_Node_ptr_u32, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::lib::unordered_set::unordered_set_string;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::external_reference::{ExternalReference, op_shl};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, op_shl_MachineRepresentation};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T};
use crate::src::compiler::common_operator::{IfValueParameters, op_shl_IfValueParameters_ref};
use crate::src::compiler::js_operator::{ContextAccess, op_shl_ContextAccess_ref};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    StackSlotRepresentation, StoreRepresentation, op_shl_StackSlotRepresentation, op_shl_StoreRepresentation,
};
use crate::src::compiler::node::{Node, Node_Inputs, Node_Uses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess, op_shl_ElementAccess_ref, op_shl_FieldAccess_ref,
    op_shl_NumberOperationHint, op_shl_ObjectAccess_ref,
};
use crate::src::handles::handles::{Handle, op_shl_HeapObject};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask_u32_16, BitMask_usize_8_3};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::tuple::{
    get_0_03f1, get_0_04d3, get_0_07d1, get_0_08ac, get_0_0df4, get_0_18cf, get_0_18d1, get_0_1c4a, get_0_1d97,
    get_0_2608, get_0_279c, get_0_2b22, get_0_2e2d, get_0_3c55, get_0_3d94, get_0_3fd6, get_0_4048, get_0_42be,
    get_0_4cdf, get_0_5353, get_0_54bb, get_0_573c, get_0_5d2f, get_0_5dab, get_0_67b1, get_0_682a, get_0_719d,
    get_0_7650, get_0_7d8f, get_0_821b, get_0_8254, get_0_9737, get_0_9751, get_0_97ae, get_0_9a33, get_0_9af3,
    get_0_9f77, get_0_a43a, get_0_a995, get_0_b2ff, get_0_b685, get_0_c291, get_0_c43f, get_0_cdad, get_0_d5c4,
    get_0_d92d, get_0_de72, get_0_df95, get_0_e1f1, get_0_e201, get_0_e659, get_0_f237, get_0_f3b3, get_0_f4f8,
    get_0_fe1f, get_1_0092, get_1_04c4, get_1_055c, get_1_05e8, get_1_1ac4, get_1_1d20, get_1_1d5b, get_1_2154,
    get_1_2563, get_1_2a59, get_1_2b5f, get_1_2eaa, get_1_3da8, get_1_4c49, get_1_4dc4, get_1_5581, get_1_56c7,
    get_1_70bc, get_1_7649, get_1_7781, get_1_7aab, get_1_7ce5, get_1_8872, get_1_8915, get_1_89ae, get_1_89e5,
    get_1_8a23, get_1_9504, get_1_97ce, get_1_9f34, get_1_a563, get_1_af20, get_1_b3b0, get_1_c3e9, get_1_c3f9,
    get_1_cb00, get_1_d4bc, get_1_dc9a, get_1_df71, get_1_e214, get_1_fcdb, make_tuple_0015, make_tuple_100d,
    make_tuple_108d, make_tuple_1097, make_tuple_131a, make_tuple_143e, make_tuple_1473, make_tuple_17a4,
    make_tuple_1a5a, make_tuple_1acd, make_tuple_1d1f, make_tuple_1f43, make_tuple_218c, make_tuple_25bc,
    make_tuple_272e, make_tuple_2a75, make_tuple_2abf, make_tuple_2b89, make_tuple_2f09, make_tuple_3140,
    make_tuple_3242, make_tuple_3464, make_tuple_352a, make_tuple_3b54, make_tuple_3cfd, make_tuple_4069,
    make_tuple_4803, make_tuple_52a8, make_tuple_5309, make_tuple_53bd, make_tuple_55b3, make_tuple_5628,
    make_tuple_57dd, make_tuple_5885, make_tuple_5ab6, make_tuple_5daa, make_tuple_6174, make_tuple_61f0,
    make_tuple_655a, make_tuple_665b, make_tuple_67a1, make_tuple_6ee8, make_tuple_7518, make_tuple_7a82,
    make_tuple_7b0b, make_tuple_7e7c, make_tuple_8215, make_tuple_84fd, make_tuple_8c62, make_tuple_8e56,
    make_tuple_8e7d, make_tuple_8fba, make_tuple_95e2, make_tuple_9ab1, make_tuple_9c25, make_tuple_9e28,
    make_tuple_9efb, make_tuple_9f02, make_tuple_a157, make_tuple_a292, make_tuple_a756, make_tuple_aafd,
    make_tuple_ab9b, make_tuple_ac56, make_tuple_ad43, make_tuple_b4b2, make_tuple_b8e5, make_tuple_b9d5,
    make_tuple_b9e8, make_tuple_be9c, make_tuple_bfaf, make_tuple_bfeb, make_tuple_c51e, make_tuple_c52c,
    make_tuple_c9bc, make_tuple_caa3, make_tuple_d601, make_tuple_d775, make_tuple_db12, make_tuple_dbba,
    make_tuple_dd31, make_tuple_e25b, make_tuple_e2a3, make_tuple_e30f, make_tuple_e366, make_tuple_e441,
    make_tuple_e6ce, make_tuple_e889, make_tuple_ea07, make_tuple_ee5e, make_tuple_f249, make_tuple_fa8a,
    make_tuple_fc07, make_tuple_fc61, make_tuple_fd10, make_tuple_fe44,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher_string, FieldMatcher_GCConfig_EmbedderStackState, HasSubstrMatcher_string,
    StartsWithMatcher_string, StrEqualityMatcher_string, UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrint_ExternalReference, UniversalPrint_FieldAccess, UniversalPrint_Handle_HeapObject,
    UniversalPrint_MachineRepresentation, UniversalPrint_MachineType, UniversalPrint_NumberOperationHint,
    UniversalPrint_StoreRepresentation, UniversalPrint_const_i8_ptr, UniversalPrint_pair_const_UseCounterFeature_i32,
    UniversalPrint_u16, UniversalPrint_u8,
};
use crate::testing::gmock_support::BitEqMatcherP_gmock_Impl;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImpl, AnythingMatcher, ContainsMatcherImpl, ElementsAreMatcherImpl,
    ElementsAreMatcherImpl_BasicBlock_ref, ElementsAreMatcherImpl_Inputs_ref,
    ElementsAreMatcherImpl_Vector_const_i32_ref, ElementsAreMatcherImpl_Vector_i32_ref,
    ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref, ElementsAreMatcherImpl_span_const_i32_ref,
    ElementsAreMatcherImpl_span_i32_ref, ElementsAreMatcherImpl_u32_array_ref, ElementsAreMatcherImpl_vector_u16_ref,
    ElementsAreMatcherImpl_vector_u8_ref, FloatingEqMatcher_Impl, IsNullMatcher, MatcherCastImpl_5863_Impl,
    MatcherCastImpl_5c36_Impl, MatcherCastImpl_Status_ref_Matcher_Status_Impl,
    MatcherCastImpl_TNode_Int32T_ref_3515_Impl, MatcherCastImpl_TNode_Object_ref_239f_Impl,
    MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl, MatcherCastImpl_a6ab_Impl, MatcherCastImpl_f366_Impl,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ComparisonBase, ComparisonBase_57a1, ContainsRegex, Eq, EqMatcher, EqMatcher_pair_const_UseCounterFeature_i32,
    MatchResultListener, Matcher, MatcherBase, MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1,
    MatcherBase_BasicBlock_ref_ValuePolicy_3cca, MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5,
    MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d, MatcherBase_Buffer,
    MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1,
    MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1,
    MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0, MatcherBase_FunctionRef_fn,
    MatcherBase_FunctionRef_fn_vtable, MatcherBase_GCConfig_ValuePolicy_6bc2, MatcherBase_Handle_HeapObject,
    MatcherBase_Handle_HeapObject_VTable, MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1,
    MatcherBase_Handle_HeapObject_vtable, MatcherBase_Inputs_ref_ValuePolicy_d4d2,
    MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1, MatcherBase_Local_Object,
    MatcherBase_Local_Object_VTable, MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1,
    MatcherBase_Local_Object_vtable, MatcherBase_Local_SharedArrayBuffer, MatcherBase_Local_SharedArrayBuffer_VTable,
    MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53, MatcherBase_Local_SharedArrayBuffer_vtable,
    MatcherBase_Local_Value_ref, MatcherBase_Local_Value_ref_VTable, MatcherBase_Local_Value_ref_ValuePolicy_c088,
    MatcherBase_Local_Value_ref_vtable, MatcherBase_MachineRepresentation_ValuePolicy_6b90,
    MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1, MatcherBase_Node_ptr_ValuePolicy_8422,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1, MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1,
    MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1, MatcherBase_Node_ptr_ValuePolicy_f546,
    MatcherBase_Node_ptr_ref_ValuePolicy_71c5, MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1,
    MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1, MatcherBase_Status_ValuePolicy_3652,
    MatcherBase_Status_ref_ValuePolicy_6bab,
    MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1, MatcherBase_TNode_Context_ref,
    MatcherBase_TNode_Context_ref_VTable, MatcherBase_TNode_Context_ref_ValuePolicy_710f,
    MatcherBase_TNode_Context_ref_vtable, MatcherBase_TNode_Int32T_ref, MatcherBase_TNode_Int32T_ref_VTable,
    MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada, MatcherBase_TNode_Int32T_ref_vtable, MatcherBase_TNode_IntPtrT_ref,
    MatcherBase_TNode_IntPtrT_ref_VTable, MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826,
    MatcherBase_TNode_IntPtrT_ref_vtable, MatcherBase_TNode_Object_ref, MatcherBase_TNode_Object_ref_VTable,
    MatcherBase_TNode_Object_ref_ValuePolicy_2ff1, MatcherBase_TNode_Object_ref_vtable, MatcherBase_TNode_Smi_ref,
    MatcherBase_TNode_Smi_ref_VTable, MatcherBase_TNode_Smi_ref_ValuePolicy_adb2, MatcherBase_TNode_Smi_ref_vtable,
    MatcherBase_TNode_Uint32T_ref, MatcherBase_TNode_Uint32T_ref_VTable,
    MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678, MatcherBase_TNode_Uint32T_ref_vtable,
    MatcherBase_TNode_UintPtrT_ref, MatcherBase_TNode_UintPtrT_ref_VTable,
    MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60, MatcherBase_TNode_UintPtrT_ref_vtable,
    MatcherBase_Uses_ref_ValuePolicy_80fd, MatcherBase_VTable, MatcherBase_Vector_const_i32_ref,
    MatcherBase_Vector_const_i32_ref_VTable, MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7,
    MatcherBase_Vector_const_i32_ref_vtable, MatcherBase_Vector_i32_ref, MatcherBase_Vector_i32_ref_VTable,
    MatcherBase_Vector_i32_ref_ValuePolicy_35c7, MatcherBase_Vector_i32_ref_vtable,
    MatcherBase_ZoneVector_BasicBlock_ptr_ref, MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable,
    MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d, MatcherBase_ZoneVector_BasicBlock_ptr_ref_vtable,
    MatcherBase_ZoneVector_Node_ptr_ref, MatcherBase_ZoneVector_Node_ptr_ref_VTable,
    MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50, MatcherBase_ZoneVector_Node_ptr_ref_vtable, MatcherBase_dd2b,
    MatcherBase_dd2b_Buffer, MatcherBase_dd2b_VTable, MatcherBase_dd2b_ValuePolicy_380a, MatcherBase_dd2b_vtable,
    MatcherBase_f32_ValuePolicy_4457, MatcherBase_f32_ValuePolicy_EqMatcher_f32_1, MatcherBase_f64_ValuePolicy_595d,
    MatcherBase_f64_ValuePolicy_EqMatcher_f64_1, MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1,
    MatcherBase_f64_ref_ValuePolicy_300e, MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1,
    MatcherBase_i32_ValuePolicy_EqMatcher_i32_1, MatcherBase_i32_ref_ValuePolicy_d6da,
    MatcherBase_i8_ptr_ref_ValuePolicy_ca0b, MatcherBase_isize_ValuePolicy_EqMatcher_isize_1,
    MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a, MatcherBase_span_const_i32_ref,
    MatcherBase_span_const_i32_ref_Buffer, MatcherBase_span_const_i32_ref_VTable,
    MatcherBase_span_const_i32_ref_ValuePolicy_9eca, MatcherBase_span_const_i32_ref_vtable, MatcherBase_span_i32_ref,
    MatcherBase_span_i32_ref_Buffer, MatcherBase_span_i32_ref_VTable, MatcherBase_span_i32_ref_ValuePolicy_0a41,
    MatcherBase_span_i32_ref_vtable, MatcherBase_string_ref_VTABLE,
    MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1, MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0,
    MatcherBase_string_ref_ValuePolicy_c6c1, MatcherBase_tuple_EmbedderStackState_ref,
    MatcherBase_tuple_EmbedderStackState_ref_vtable, MatcherBase_tuple_GCConfig_ref,
    MatcherBase_tuple_GCConfig_ref_VTable, MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1,
    MatcherBase_tuple_GCConfig_ref_vtable, MatcherBase_tuple_Isolate_ptr_ref, MatcherBase_tuple_Isolate_ptr_ref_VTable,
    MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1, MatcherBase_tuple_Isolate_ptr_ref_vtable,
    MatcherBase_tuple_Node_ptr_ref, MatcherBase_tuple_Node_ptr_ref_VTable,
    MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1, MatcherBase_tuple_Node_ptr_ref_vtable,
    MatcherBase_tuple_f64_ref, MatcherBase_tuple_f64_ref_VTable,
    MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1, MatcherBase_tuple_f64_ref_vtable,
    MatcherBase_tuple_usize_ref, MatcherBase_tuple_usize_ref_VTable,
    MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1, MatcherBase_tuple_usize_ref_vtable,
    MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1, MatcherBase_u32_ValuePolicy_EqMatcher_u32_1,
    MatcherBase_u32_array_ref, MatcherBase_u32_array_ref_VTable, MatcherBase_u32_array_ref_ValuePolicy_36c0,
    MatcherBase_u32_array_ref_vtable, MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1,
    MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1, MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c,
    MatcherBase_unordered_set_string_ref_ValuePolicy_b105, MatcherBase_usize_ValuePolicy_EqMatcher_usize_1,
    MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1, MatcherBase_vector_i32_ref_ValuePolicy_5312,
    MatcherBase_vector_string_ref_ValuePolicy_9315, MatcherBase_vector_u16_ref_ValuePolicy_65a0,
    MatcherBase_vector_u8_ref_ValuePolicy_b07c, MatcherBase_vtable, MatcherDescriberInterface,
    MatcherDescriberInterface_vtable, MatcherInterface, MatcherInterface_span_const_i32_ref,
    MatcherInterface_span_const_i32_ref_vtable, MatcherInterface_span_i32_ref, MatcherInterface_span_i32_ref_vtable,
    MatcherInterface_vtable, Matcher_5065_vtable, Matcher_BasicBlock_ptr_ref_vtable, Matcher_BasicBlock_ref_vtable,
    Matcher_BitMask_u32_16_ref_vtable, Matcher_BitMask_usize_8_3_ref_vtable, Matcher_ContextAccess_vtable,
    Matcher_ElementAccess_vtable, Matcher_EmbedderStackState_ref_vtable, Matcher_EmbedderStackState_vtable,
    Matcher_ExternalReference_vtable, Matcher_FieldAccess_vtable, Matcher_FunctionRef_fn,
    Matcher_FunctionRef_fn_vtable, Matcher_GCConfig_vtable, Matcher_Handle_HeapObject,
    Matcher_Handle_HeapObject_vtable, Matcher_IfValueParameters_vtable, Matcher_Inputs_ref_vtable,
    Matcher_Isolate_ptr_vtable, Matcher_Local_Object, Matcher_Local_Object_vtable, Matcher_Local_SharedArrayBuffer,
    Matcher_Local_SharedArrayBuffer_vtable, Matcher_Local_Value_ref, Matcher_Local_Value_ref_vtable,
    Matcher_MachineRepresentation_vtable, Matcher_MachineType_vtable, Matcher_Node_ptr_ref_vtable,
    Matcher_Node_ptr_vtable, Matcher_ObjectAccess_vtable, Matcher_SourceLocation_ref_vtable,
    Matcher_StackSlotRepresentation_vtable, Matcher_Status_ref_vtable, Matcher_Status_vtable,
    Matcher_StoreRepresentation_vtable, Matcher_TNode_Context_ref, Matcher_TNode_Context_ref_vtable,
    Matcher_TNode_Int32T_ref, Matcher_TNode_Int32T_ref_vtable, Matcher_TNode_IntPtrT_ref,
    Matcher_TNode_IntPtrT_ref_vtable, Matcher_TNode_Object_ref, Matcher_TNode_Object_ref_vtable, Matcher_TNode_Smi_ref,
    Matcher_TNode_Smi_ref_vtable, Matcher_TNode_Uint32T_ref, Matcher_TNode_Uint32T_ref_vtable,
    Matcher_TNode_UintPtrT_ref, Matcher_TNode_UintPtrT_ref_vtable, Matcher_Uses_ref_vtable,
    Matcher_Vector_const_i32_ref, Matcher_Vector_const_i32_ref_vtable, Matcher_Vector_i32_ref,
    Matcher_Vector_i32_ref_vtable, Matcher_ZoneVector_BasicBlock_ptr_ref, Matcher_ZoneVector_BasicBlock_ptr_ref_vtable,
    Matcher_ZoneVector_Node_ptr_ref, Matcher_ZoneVector_Node_ptr_ref_vtable, Matcher_aa53_vtable, Matcher_ce2f_vtable,
    Matcher_const_CallDescriptor_ptr_vtable, Matcher_d043_vtable, Matcher_f32_vtable, Matcher_f37d,
    Matcher_f37d_vtable, Matcher_f64_ref_vtable, Matcher_f64_vtable, Matcher_i8_ptr_ref_vtable, Matcher_isize_vtable,
    Matcher_map_UseCounterFeature_i32_ref_vtable, Matcher_span_const_i32_ref, Matcher_span_const_i32_ref_vtable,
    Matcher_span_i32_ref, Matcher_span_i32_ref_vtable, Matcher_string_ref, Matcher_string_ref_VTABLE,
    Matcher_tuple_EmbedderStackState_ref, Matcher_tuple_GCConfig_ref, Matcher_tuple_GCConfig_ref_vtable,
    Matcher_tuple_Isolate_ptr_ref, Matcher_tuple_Isolate_ptr_ref_vtable, Matcher_tuple_Isolate_ptr_u32_ref_vtable,
    Matcher_tuple_Node_ptr_Node_ptr_ref_vtable, Matcher_tuple_Node_ptr_ref, Matcher_tuple_Node_ptr_ref_vtable,
    Matcher_tuple_f64_ref, Matcher_tuple_f64_ref_vtable, Matcher_tuple_ref_vtable, Matcher_tuple_usize_ref,
    Matcher_tuple_usize_ref_vtable, Matcher_u16_ref_vtable, Matcher_u32_array_ref, Matcher_u32_array_ref_vtable,
    Matcher_u32_ref_vtable, Matcher_u32_vtable, Matcher_u8_ref_vtable, Matcher_unique_ptr_IdleTask_vtable,
    Matcher_unique_ptr_Task_ref_vtable, Matcher_unique_ptr_Task_vtable, Matcher_unordered_set_string_ref_vtable,
    Matcher_usize_ref_vtable, Matcher_usize_vtable, Matcher_vector_i32_ref_vtable, Matcher_vector_string_ref_vtable,
    Matcher_vector_u16_ref_vtable, Matcher_vector_u8_ref_vtable, Matcher_vtable, MatchesRegexMatcher,
    PolymorphicMatcher, PolymorphicMatcher_MonomorphicImpl, PolymorphicMatcher_MonomorphicImpl_vtable, SharedPayload,
    SharedPayloadBase, SharedPayload_00cb, SharedPayload_044f, SharedPayload_0b6d, SharedPayload_140d,
    SharedPayload_1889, SharedPayload_1eda, SharedPayload_2252, SharedPayload_2378, SharedPayload_32e9,
    SharedPayload_3406, SharedPayload_3718, SharedPayload_5138, SharedPayload_551a, SharedPayload_60af,
    SharedPayload_61e5, SharedPayload_668e, SharedPayload_8aaf, SharedPayload_afc0, SharedPayload_bd61,
    SharedPayload_c22c, SharedPayload_c27c, SharedPayload_c653, SharedPayload_d78c,
    internal_MatcherBase_ValuePolicy_60423,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrint_f32, UniversalPrint_f64, UniversalPrint_mutrtcvoid, UniversalPrint_u32, UniversalPrint_usize,
    internal_UniversalPrint_T_ostream_ptr_1190_19955, internal_UniversalPrint_T_ostream_ptr_1190_3f3cd,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTEST_FATAL, GTestLog, RE};
use crate::third_party::googletest::src::googletest::src::gtest::IsTrue;
use crate::third_party::inspector_protocol::crdtp::status::Status;

impl MatchResultListener {
    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn op_shl_const_CallDescriptor_ptr(this: *mut Self, x: *const *const CallDescriptor) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_void_ptr((*this).stream_, *x as *const rt::c_void);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_f64(this: *mut Self, x: *const f64) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_f64((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_f32(this: *mut Self, x: *const f32) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_f32((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_i32(this: *mut Self, x: *const i32) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_i32((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_isize(this: *mut Self, x: *const isize) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_isize((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_ExternalReference(this: *mut Self, x: *const ExternalReference) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_Handle_HeapObject(this: *mut Self, x: *const Handle<HeapObject>) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_HeapObject((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_MachineRepresentation(this: *mut Self, x: *const MachineRepresentation) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_MachineRepresentation((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_MachineType(this: *mut Self, x: *const MachineType) -> *mut Self {
        if !(*this).stream_.is_null() {
            crate::src::codegen::machine_type::op_shl((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_ContextAccess(this: *mut Self, x: *const ContextAccess) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_ContextAccess_ref((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_ElementAccess(this: *mut Self, x: *const ElementAccess) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_ElementAccess_ref((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_FieldAccess(this: *mut Self, x: *const FieldAccess) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_FieldAccess_ref((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_IfValueParameters(this: *mut Self, x: *const IfValueParameters) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_IfValueParameters_ref((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_Node_ptr(this: *mut Self, x: *const *mut Node) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_void_ptr((*this).stream_, *x as *const rt::c_void);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_NumberOperationHint(this: *mut Self, x: *const NumberOperationHint) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_NumberOperationHint((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_ObjectAccess(this: *mut Self, x: *const ObjectAccess) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_ObjectAccess_ref((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_StackSlotRepresentation(this: *mut Self, x: *const StackSlotRepresentation) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_StackSlotRepresentation((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_StoreRepresentation(this: *mut Self, x: *const StoreRepresentation) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_StoreRepresentation((*this).stream_, *x);
        }
        this
    }
}

/// The implementation of a matcher.
pub static MatcherInterface_i8_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const *mut i8> {
            destroy: MatcherInterface::<*const *mut i8>::testing_dtor_fe0b1,
            delete: |p0| unsafe {
                MatcherInterface::<*const *mut i8>::testing_dtor_fe0b1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const *mut i8> {
    #[inline]
    pub unsafe fn testing_new_c5576() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_i8_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_fe0b1(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_GCConfig_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const GCConfig> {
            destroy: MatcherInterface::<*const GCConfig>::testing_dtor_fa1ca,
            delete: |p0| unsafe {
                MatcherInterface::<*const GCConfig>::testing_dtor_fa1ca(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const GCConfig> {
    #[inline]
    pub unsafe fn testing_new_b7f8f() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_fa1ca(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_f64_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const f64> {
            destroy: MatcherInterface::<*const f64>::testing_dtor_5e4b7,
            delete: |p0| unsafe {
                MatcherInterface::<*const f64>::testing_dtor_5e4b7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const f64> {
    #[inline]
    pub unsafe fn testing_new_0ac9b() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5e4b7(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_f32_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const f32> {
            destroy: MatcherInterface::<*const f32>::testing_dtor_c0260,
            delete: |p0| unsafe {
                MatcherInterface::<*const f32>::testing_dtor_c0260(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const f32> {
    #[inline]
    pub unsafe fn testing_new_bea70() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_f32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_c0260(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const i32> {
            destroy: MatcherInterface::<*const i32>::testing_dtor_cba7c,
            delete: |p0| unsafe {
                MatcherInterface::<*const i32>::testing_dtor_cba7c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const i32> {
    #[inline]
    pub unsafe fn testing_new_dc7f5() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_cba7c(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn testing_new_8c2a4() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_e2ce9(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_map_UseCounterFeature_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const map_u32_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const map_u32_i32> {
        destroy: MatcherInterface::<*const map_u32_i32>::testing_dtor_11489,
        delete: |p0| unsafe {
            MatcherInterface::<*const map_u32_i32>::testing_dtor_11489(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const map_u32_i32> {
    #[inline]
    pub unsafe fn testing_new_bc80d() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_map_UseCounterFeature_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_11489(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_span_const_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_span_const_i32_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_span_const_i32_ref_vtable {
        destroy: MatcherInterface_span_const_i32_ref::testing_dtor_3bb50,
        delete: |p0| unsafe {
            MatcherInterface_span_const_i32_ref::testing_dtor_3bb50(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface_span_const_i32_ref {
    #[inline]
    pub unsafe fn testing_new_5d858() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_span_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_3bb50(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_span_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_span_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_span_i32_ref_vtable {
            destroy: MatcherInterface_span_i32_ref::testing_dtor_b24c0,
            delete: |p0| unsafe {
                MatcherInterface_span_i32_ref::testing_dtor_b24c0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface_span_i32_ref {
    #[inline]
    pub unsafe fn testing_new_2bcf0() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_span_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_b24c0(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_string_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const string> {
            destroy: MatcherInterface::<*const string>::testing_dtor_6dda5,
            delete: |p0| unsafe {
                MatcherInterface::<*const string>::testing_dtor_6dda5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const string> {
    #[inline]
    pub unsafe fn testing_new_ba011() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_6dda5(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_unique_ptr_Task_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const __Cr_unique_ptr_Task_abff1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const __Cr_unique_ptr_Task_abff1> {
        destroy: MatcherInterface::<*const __Cr_unique_ptr_Task_abff1>::testing_dtor_11e7c,
        delete: |p0| unsafe {
            MatcherInterface::<*const __Cr_unique_ptr_Task_abff1>::testing_dtor_11e7c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn testing_new_bdace() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_unique_ptr_Task_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_11e7c(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_unordered_set_string_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const unordered_set_string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const unordered_set_string> {
        destroy: MatcherInterface::<*const unordered_set_string>::testing_dtor_876f9,
        delete: |p0| unsafe {
            MatcherInterface::<*const unordered_set_string>::testing_dtor_876f9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const unordered_set_string> {
    #[inline]
    pub unsafe fn testing_new_a9ac7() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_unordered_set_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_876f9(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_vector_i32_ref_VTABLE: rt::Const<
    (rt::VTable<MatcherInterface_vtable<*const vector_i32>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const vector_i32> {
        destroy: MatcherInterface::<*const vector_i32>::testing_dtor_ed0a6,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector_i32>::testing_dtor_ed0a6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const vector_i32> {
    #[inline]
    pub unsafe fn testing_new_f6d64() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_ed0a6(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_vector_string_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const vector_string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const vector_string> {
        destroy: MatcherInterface::<*const vector_string>::testing_dtor_49cb6,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector_string>::testing_dtor_49cb6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const vector_string> {
    #[inline]
    pub unsafe fn testing_new_88f97() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_vector_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_49cb6(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_vector_u8_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const vector_JsType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const vector_JsType> {
        destroy: MatcherInterface::<*const vector_JsType>::testing_dtor_5df3e,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector_JsType>::testing_dtor_5df3e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const vector_JsType> {
    #[inline]
    pub unsafe fn testing_new_5b439() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_vector_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5df3e(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_vector_u16_ref_VTABLE: rt::Const<
    (rt::VTable<MatcherInterface_vtable<*const vector_u16>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const vector_u16> {
        destroy: MatcherInterface::<*const vector_u16>::testing_dtor_8a15a,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector_u16>::testing_dtor_8a15a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const vector_u16> {
    #[inline]
    pub unsafe fn testing_new_3f35a() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_vector_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_8a15a(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_u32_array_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const [u32; 4]> {
            destroy: MatcherInterface::<*const [u32; 4]>::testing_dtor_6755f,
            delete: |p0| unsafe {
                MatcherInterface::<*const [u32; 4]>::testing_dtor_6755f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const [u32; 4]> {
    #[inline]
    pub unsafe fn testing_new_b6225() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_u32_array_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_6755f(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Local_Value_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const Local<Value>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const Local<Value>> {
        destroy: MatcherInterface::<*const Local<Value>>::testing_dtor_00b98,
        delete: |p0| unsafe {
            MatcherInterface::<*const Local<Value>>::testing_dtor_00b98(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const Local<Value>> {
    #[inline]
    pub unsafe fn testing_new_944bc() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_00b98(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Vector_const_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const base_Vector_d161b<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const base_Vector_d161b<i32>> {
        destroy: MatcherInterface::<*const base_Vector_d161b<i32>>::testing_dtor_66088,
        delete: |p0| unsafe {
            MatcherInterface::<*const base_Vector_d161b<i32>>::testing_dtor_66088(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const base_Vector_d161b<i32>> {
    #[inline]
    pub unsafe fn testing_new_5971e() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Vector_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_66088(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Vector_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const base_Vector_02473<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const base_Vector_02473<i32>> {
        destroy: MatcherInterface::<*const base_Vector_02473<i32>>::testing_dtor_03a9c,
        delete: |p0| unsafe {
            MatcherInterface::<*const base_Vector_02473<i32>>::testing_dtor_03a9c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const base_Vector_02473<i32>> {
    #[inline]
    pub unsafe fn testing_new_55798() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_03a9c(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_Context_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<Context>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<Context>> {
        destroy: MatcherInterface::<*const TNode<Context>>::testing_dtor_764f0,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<Context>>::testing_dtor_764f0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<Context>> {
    #[inline]
    pub unsafe fn testing_new_b8c7e() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_Context_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_764f0(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_Int32T_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<Int32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<Int32T>> {
        destroy: MatcherInterface::<*const TNode<Int32T>>::testing_dtor_d22d6,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<Int32T>>::testing_dtor_d22d6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<Int32T>> {
    #[inline]
    pub unsafe fn testing_new_9bf1f() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_Int32T_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_d22d6(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_IntPtrT_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<IntPtrT>> {
        destroy: MatcherInterface::<*const TNode<IntPtrT>>::testing_dtor_616b5,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<IntPtrT>>::testing_dtor_616b5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn testing_new_a50b3() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_IntPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_616b5(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_Object_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<Object>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<Object>> {
        destroy: MatcherInterface::<*const TNode<Object>>::testing_dtor_f3e39,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<Object>>::testing_dtor_f3e39(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<Object>> {
    #[inline]
    pub unsafe fn testing_new_a814f() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_Object_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_f3e39(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_Smi_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const TNode<Smi>> {
            destroy: MatcherInterface::<*const TNode<Smi>>::testing_dtor_25333,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Smi>>::testing_dtor_25333(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const TNode<Smi>> {
    #[inline]
    pub unsafe fn testing_new_183a7() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_Smi_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_25333(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_Uint32T_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<Uint32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<Uint32T>> {
        destroy: MatcherInterface::<*const TNode<Uint32T>>::testing_dtor_416dd,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<Uint32T>>::testing_dtor_416dd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<Uint32T>> {
    #[inline]
    pub unsafe fn testing_new_db565() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_Uint32T_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_416dd(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TNode_UintPtrT_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const TNode<UintPtrT>> {
        destroy: MatcherInterface::<*const TNode<UintPtrT>>::testing_dtor_2aab9,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<UintPtrT>>::testing_dtor_2aab9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn testing_new_0f05b() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_TNode_UintPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_2aab9(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_TryAbortResult_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const i32> {
            destroy: MatcherInterface::<*const i32>::testing_dtor_e2ce9,
            delete: |p0| unsafe {
                MatcherInterface::<*const i32>::testing_dtor_e2ce9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MatcherInterface_ZoneVector_BasicBlock_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const ZoneVector<*mut BasicBlock>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const ZoneVector<*mut BasicBlock>> {
        destroy: MatcherInterface::<*const ZoneVector<*mut BasicBlock>>::testing_dtor_3bc32,
        delete: |p0| unsafe {
            MatcherInterface::<*const ZoneVector<*mut BasicBlock>>::testing_dtor_3bc32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const ZoneVector<*mut BasicBlock>> {
    #[inline]
    pub unsafe fn testing_new_73044() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_ZoneVector_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_3bc32(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_ZoneVector_Node_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const ZoneVector<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const ZoneVector<*mut Node>> {
        destroy: MatcherInterface::<*const ZoneVector<*mut Node>>::testing_dtor_34db2,
        delete: |p0| unsafe {
            MatcherInterface::<*const ZoneVector<*mut Node>>::testing_dtor_34db2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const ZoneVector<*mut Node>> {
    #[inline]
    pub unsafe fn testing_new_7ccaf() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_ZoneVector_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_34db2(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_BasicBlock_ref_VTABLE: rt::Const<
    (rt::VTable<MatcherInterface_vtable<*const BasicBlock>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const BasicBlock> {
        destroy: MatcherInterface::<*const BasicBlock>::testing_dtor_f2fe0,
        delete: |p0| unsafe {
            MatcherInterface::<*const BasicBlock>::testing_dtor_f2fe0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const BasicBlock> {
    #[inline]
    pub unsafe fn testing_new_1b29b() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_BasicBlock_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_f2fe0(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Inputs_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const Node_Inputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const Node_Inputs> {
            destroy: MatcherInterface::<*const Node_Inputs>::testing_dtor_c3867,
            delete: |p0| unsafe {
                MatcherInterface::<*const Node_Inputs>::testing_dtor_c3867(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const Node_Inputs> {
    #[inline]
    pub unsafe fn testing_new_c404f() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Inputs_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_c3867(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Uses_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const Node_Uses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const Node_Uses> {
            destroy: MatcherInterface::<*const Node_Uses>::testing_dtor_8d805,
            delete: |p0| unsafe {
                MatcherInterface::<*const Node_Uses>::testing_dtor_8d805(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const Node_Uses> {
    #[inline]
    pub unsafe fn testing_new_0c214() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Uses_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_8d805(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_BitMask_u32_16_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const BitMask_u32_16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const BitMask_u32_16> {
        destroy: MatcherInterface::<*const BitMask_u32_16>::testing_dtor_15db2,
        delete: |p0| unsafe {
            MatcherInterface::<*const BitMask_u32_16>::testing_dtor_15db2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const BitMask_u32_16> {
    #[inline]
    pub unsafe fn testing_new_53b59() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_BitMask_u32_16_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_15db2(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_BitMask_usize_8_3_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherInterface_vtable<*const BitMask_usize_8_3>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterface_vtable::<*const BitMask_usize_8_3> {
        destroy: MatcherInterface::<*const BitMask_usize_8_3>::testing_dtor_af791,
        delete: |p0| unsafe {
            MatcherInterface::<*const BitMask_usize_8_3>::testing_dtor_af791(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| rt::pure_virtual(),
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
        },
        MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl MatcherInterface<*const BitMask_usize_8_3> {
    #[inline]
    pub unsafe fn testing_new_a7954() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_BitMask_usize_8_3_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_af791(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Status_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const Status> {
            destroy: MatcherInterface::<*const Status>::testing_dtor_66d0e,
            delete: |p0| unsafe {
                MatcherInterface::<*const Status>::testing_dtor_66d0e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const Status> {
    #[inline]
    pub unsafe fn testing_new_ab76f() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Status_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_66d0e(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_f64_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<f64> {
            destroy: MatcherInterface::<f64>::testing_dtor_5d6b2,
            delete: |p0| unsafe {
                MatcherInterface::<f64>::testing_dtor_5d6b2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<f64> {
    #[inline]
    pub unsafe fn testing_new_78cd2() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5d6b2(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Node_ptr_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*mut Node> {
            destroy: MatcherInterface::<*mut Node>::testing_dtor_5905b,
            delete: |p0| unsafe {
                MatcherInterface::<*mut Node>::testing_dtor_5905b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*mut Node> {
    #[inline]
    pub unsafe fn testing_new_71ab3() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5905b(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<*const *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<*const *mut Node> {
            destroy: MatcherInterface::<*const *mut Node>::testing_dtor_1348d,
            delete: |p0| unsafe {
                MatcherInterface::<*const *mut Node>::testing_dtor_1348d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<*const *mut Node> {
    #[inline]
    pub unsafe fn testing_new_a03b1() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_1348d(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

pub static MatcherInterface_Status_VTABLE: rt::Const<(rt::VTable<MatcherInterface_vtable<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterface_vtable::<Status> {
            destroy: MatcherInterface::<Status>::testing_dtor_d769f,
            delete: |p0| unsafe {
                MatcherInterface::<Status>::testing_dtor_d769f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherDescriberInterface::DescribeNegationTo(p0 as *const MatcherDescriberInterface, p1)
            },
            MatchAndExplain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl MatcherInterface<Status> {
    #[inline]
    pub unsafe fn testing_new_26c59() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = &raw const MatcherInterface_Status_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_d769f(this: *mut Self) {
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_83400(this: *mut Self, v: *const EqMatcher<string>) {
        *(this as *mut SharedPayloadBase) = SharedPayloadBase::new();
        EqMatcher::<string>::internal_ctor_EqMatcher_string_ref_d464f(&raw mut (*this).value, v);
    }
}

impl SharedPayload<EqMatcher<FieldAccess>> {
    #[inline]
    pub unsafe fn new_EqMatcher_FieldAccess_ref(v: *mut EqMatcher<FieldAccess>) -> Self {
        Self { base: SharedPayloadBase::new(), value: *v }
    }

    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_2d310(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_1eda {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_f6fa8(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_5138 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_a07d0(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_3406 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_2e868(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_afc0 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_2f351(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_3718 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_37e60(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_8dca9(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_044f {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_28029(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface_span_const_i32_ref>> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_33d69(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface_span_i32_ref>> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_af3a0(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_140d {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_d4976(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_551a {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_5c1a2(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_d78c {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_8c1dd(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_0b6d {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_f82df(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_668e {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_31b11(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_2378 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_7c7e3(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_00cb {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_f6bba(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_715f> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_0a2ee(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<__Cr_unique_ptr_25e6_125e6> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_56a2f(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_ce25> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_d17dd(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_6717> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_fb9a7(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_1407> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_24b08(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_f767> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_ec066(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_9360> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_c6aa0(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_2fe9> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_f367c(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_6735> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_86a8a(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_13c8> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_b2ab7(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_3617> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_24724(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<__Cr_unique_ptr_37d2_737d2> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_2a0ac(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<unique_ptr_f038> {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_f7695(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_61e5 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_cd566(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_60af {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_d4e49(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_8aaf {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_36a87(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_bd61 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_3b1a2(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_1889 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_ea2a4(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_c27c {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_cb6fc(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_32e9 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_19e49(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_c22c {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_dd27a(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_c653 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_43673(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload_2252 {
    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_4507e(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_cdca3(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MatcherBase_i8_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const *mut i8, *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const *mut i8, *mut i8> {
            destroy: MatcherBase::<*const *mut i8, *mut i8>::internal_dtor_dd318,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::internal_dtor_dd318(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const *mut i8, *mut i8>::internal_DescribeTo_ostream_ptr_const_ae6e7,
            DescribeNegationTo:
                MatcherBase::<*const *mut i8, *mut i8>::internal_DescribeNegationTo_ostream_ptr_const_f8a64,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_EmbedderStackState_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const i32, i32> {
            destroy: MatcherBase::<*const i32, i32>::internal_dtor_3094a,
            delete: |p0| unsafe {
                MatcherBase::<*const i32, i32>::internal_dtor_3094a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_de347,
            DescribeNegationTo: MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_182af,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_f64_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const f64, f64> {
            destroy: MatcherBase::<*const f64, f64>::internal_dtor_31979,
            delete: |p0| unsafe {
                MatcherBase::<*const f64, f64>::internal_dtor_31979(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const f64, f64>::internal_DescribeTo_ostream_ptr_const_d5e98,
            DescribeNegationTo: MatcherBase::<*const f64, f64>::internal_DescribeNegationTo_ostream_ptr_const_72d31,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const i32, i32> {
            destroy: MatcherBase::<*const i32, i32>::internal_dtor_2d0fa,
            delete: |p0| unsafe {
                MatcherBase::<*const i32, i32>::internal_dtor_2d0fa(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_f1b5c,
            DescribeNegationTo: MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_16acd,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_map_UseCounterFeature_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const map_u32_i32, map_u32_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const map_u32_i32, map_u32_i32> {
        destroy: MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_dtor_c2557,
        delete: |p0| unsafe {
            MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_dtor_c2557(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_DescribeTo_ostream_ptr_const_28e67,
        DescribeNegationTo:
            MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_DescribeNegationTo_ostream_ptr_const_346bd,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_dd2b_VTABLE: rt::Const<(rt::VTable<MatcherBase_dd2b_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_dd2b_vtable {
        destroy: MatcherBase_dd2b::internal_dtor_7b15f,
        delete: |p0| unsafe {
            MatcherBase_dd2b::internal_dtor_7b15f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_dd2b::internal_DescribeTo_ostream_ptr_const_5fda6,
        DescribeNegationTo: MatcherBase_dd2b::internal_DescribeNegationTo_ostream_ptr_const_ec1fd,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_span_const_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_span_const_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_span_const_i32_ref_vtable {
            destroy: MatcherBase_span_const_i32_ref::internal_dtor_1604d,
            delete: |p0| unsafe {
                MatcherBase_span_const_i32_ref::internal_dtor_1604d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_span_const_i32_ref::internal_DescribeTo_ostream_ptr_const_aa0d2,
            DescribeNegationTo: MatcherBase_span_const_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_4258d,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_span_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_span_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_span_i32_ref_vtable {
            destroy: MatcherBase_span_i32_ref::internal_dtor_82114,
            delete: |p0| unsafe {
                MatcherBase_span_i32_ref::internal_dtor_82114(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_span_i32_ref::internal_DescribeTo_ostream_ptr_const_b0c5f,
            DescribeNegationTo: MatcherBase_span_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_93435,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_tuple_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const __Cr_tuple_ae173, __Cr_tuple_ae173>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const __Cr_tuple_ae173, __Cr_tuple_ae173> { destroy: MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_dtor_7f7f0, delete: |p0| unsafe {
        MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_dtor_7f7f0(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeTo_ostream_ptr_const_585a3, DescribeNegationTo: MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeNegationTo_ostream_ptr_const_cc30d, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_EmbedderStackState_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_tuple_EmbedderStackState_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_tuple_EmbedderStackState_ref_vtable {
        destroy: MatcherBase_tuple_EmbedderStackState_ref::internal_dtor_dddd5,
        delete: |p0| unsafe {
            MatcherBase_tuple_EmbedderStackState_ref::internal_dtor_dddd5(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_tuple_EmbedderStackState_ref::internal_DescribeTo_ostream_ptr_const_54e6d,
        DescribeNegationTo:
            MatcherBase_tuple_EmbedderStackState_ref::internal_DescribeNegationTo_ostream_ptr_const_60e28,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_tuple_GCConfig_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_tuple_GCConfig_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_tuple_GCConfig_ref_vtable {
            destroy: MatcherBase_tuple_GCConfig_ref::internal_dtor_15675,
            delete: |p0| unsafe {
                MatcherBase_tuple_GCConfig_ref::internal_dtor_15675(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_tuple_GCConfig_ref::internal_DescribeTo_ostream_ptr_const_dc25b,
            DescribeNegationTo: MatcherBase_tuple_GCConfig_ref::internal_DescribeNegationTo_ostream_ptr_const_7ceb4,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_tuple_f64_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_tuple_f64_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_tuple_f64_ref_vtable {
            destroy: MatcherBase_tuple_f64_ref::internal_dtor_e7498,
            delete: |p0| unsafe {
                MatcherBase_tuple_f64_ref::internal_dtor_e7498(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_tuple_f64_ref::internal_DescribeTo_ostream_ptr_const_29c8a,
            DescribeNegationTo: MatcherBase_tuple_f64_ref::internal_DescribeNegationTo_ostream_ptr_const_778ab,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_eea0_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_122e, tuple_122e>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const tuple_122e, tuple_122e> {
            destroy: MatcherBase::<*const tuple_122e, tuple_122e>::internal_dtor_41829,
            delete: |p0| unsafe {
                MatcherBase::<*const tuple_122e, tuple_122e>::internal_dtor_41829(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const tuple_122e, tuple_122e>::internal_DescribeTo_ostream_ptr_const_704a1,
            DescribeNegationTo:
                MatcherBase::<*const tuple_122e, tuple_122e>::internal_DescribeNegationTo_ostream_ptr_const_1a22f,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_81dc_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724> { destroy: MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_dtor_fea09, delete: |p0| unsafe {
        MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_dtor_fea09(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeTo_ostream_ptr_const_bcc0f, DescribeNegationTo: MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeNegationTo_ostream_ptr_const_0e8e7, _of: std::marker::PhantomData } },
));

pub static MatcherBase_7554_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d> { destroy: MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_dtor_37ac7, delete: |p0| unsafe {
        MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_dtor_37ac7(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_DescribeTo_ostream_ptr_const_41ce7, DescribeNegationTo: MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_DescribeNegationTo_ostream_ptr_const_4bf4d, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_usize_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_tuple_usize_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_tuple_usize_ref_vtable {
            destroy: MatcherBase_tuple_usize_ref::internal_dtor_77d1c,
            delete: |p0| unsafe {
                MatcherBase_tuple_usize_ref::internal_dtor_77d1c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_tuple_usize_ref::internal_DescribeTo_ostream_ptr_const_18a97,
            DescribeNegationTo: MatcherBase_tuple_usize_ref::internal_DescribeNegationTo_ostream_ptr_const_86877,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_tuple_Isolate_ptr_u32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32> { destroy: MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_dtor_c9237, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_dtor_c9237(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeTo_ostream_ptr_const_f5465, DescribeNegationTo: MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeNegationTo_ostream_ptr_const_0f919, _of: std::marker::PhantomData } },
));

pub static MatcherBase_d8e1_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object> { destroy: MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_dtor_4b3a4, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_dtor_4b3a4(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeTo_ostream_ptr_const_9bfc8, DescribeNegationTo: MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeNegationTo_ostream_ptr_const_9a3dd, _of: std::marker::PhantomData } },
));

pub static MatcherBase_c2c4_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82> { destroy: MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_dtor_a61bc, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_dtor_a61bc(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeTo_ostream_ptr_const_bba47, DescribeNegationTo: MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeNegationTo_ostream_ptr_const_0d7b0, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_Isolate_ptr_ref_VTABLE: rt::Const<
    (rt::VTable<MatcherBase_tuple_Isolate_ptr_ref_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_tuple_Isolate_ptr_ref_vtable {
        destroy: MatcherBase_tuple_Isolate_ptr_ref::internal_dtor_484b2,
        delete: |p0| unsafe {
            MatcherBase_tuple_Isolate_ptr_ref::internal_dtor_484b2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeTo_ostream_ptr_const_a5e11,
        DescribeNegationTo: MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_fe205,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_tuple_FunctionRef_fn_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn> { destroy: MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_dtor_0d7bf, delete: |p0| unsafe {
        MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_dtor_0d7bf(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_DescribeTo_ostream_ptr_const_0b8e0220cfe2199f, DescribeNegationTo: MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_DescribeNegationTo_ostream_ptr_const_5f0db, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_Node_ptr_Node_ptr_u32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32> { destroy: MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_dtor_559f6, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_dtor_559f6(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_DescribeTo_ostream_ptr_const_6b409, DescribeNegationTo: MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_DescribeNegationTo_ostream_ptr_const_ea982, _of: std::marker::PhantomData } },
));

pub static MatcherBase_cd6b_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a> { destroy: MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_dtor_937aa, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_dtor_937aa(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeTo_ostream_ptr_const_13f85, DescribeNegationTo: MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeNegationTo_ostream_ptr_const_fb32e, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_Node_ptr_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr> { destroy: MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_dtor_a0bad, delete: |p0| unsafe {
        MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_dtor_a0bad(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeTo_ostream_ptr_const_7d3e3, DescribeNegationTo: MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeNegationTo_ostream_ptr_const_879a6, _of: std::marker::PhantomData } },
));

pub static MatcherBase_tuple_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_tuple_Node_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_tuple_Node_ptr_ref_vtable {
            destroy: MatcherBase_tuple_Node_ptr_ref::internal_dtor_ee1d1,
            delete: |p0| unsafe {
                MatcherBase_tuple_Node_ptr_ref::internal_dtor_ee1d1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_tuple_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_b16c7,
            DescribeNegationTo: MatcherBase_tuple_Node_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_00860,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_unique_ptr_Task_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> { destroy: MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_6b01b, delete: |p0| unsafe {
        MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_6b01b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeTo_ostream_ptr_const_bbb84, DescribeNegationTo: MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeNegationTo_ostream_ptr_const_e5236, _of: std::marker::PhantomData } },
));

pub static MatcherBase_unordered_set_string_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const unordered_set_string, unordered_set_string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const unordered_set_string, unordered_set_string> { destroy: MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_dtor_6e764, delete: |p0| unsafe {
        MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_dtor_6e764(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_DescribeTo_ostream_ptr_const_2cf3b, DescribeNegationTo: MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_DescribeNegationTo_ostream_ptr_const_e118c, _of: std::marker::PhantomData } },
));

pub static MatcherBase_vector_i32_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const vector_i32, vector_i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const vector_i32, vector_i32> {
        destroy: MatcherBase::<*const vector_i32, vector_i32>::internal_dtor_9ac8d,
        delete: |p0| unsafe {
            MatcherBase::<*const vector_i32, vector_i32>::internal_dtor_9ac8d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const vector_i32, vector_i32>::internal_DescribeTo_ostream_ptr_const_a61f3,
        DescribeNegationTo:
            MatcherBase::<*const vector_i32, vector_i32>::internal_DescribeNegationTo_ostream_ptr_const_8c59d,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_vector_string_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const vector_string, vector_string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const vector_string, vector_string> {
        destroy: MatcherBase::<*const vector_string, vector_string>::internal_dtor_ed8cb,
        delete: |p0| unsafe {
            MatcherBase::<*const vector_string, vector_string>::internal_dtor_ed8cb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const vector_string, vector_string>::internal_DescribeTo_ostream_ptr_const_f9c16,
        DescribeNegationTo:
            MatcherBase::<*const vector_string, vector_string>::internal_DescribeNegationTo_ostream_ptr_const_afc2c,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_vector_u8_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const vector_JsType, vector_JsType>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const vector_JsType, vector_JsType> {
        destroy: MatcherBase::<*const vector_JsType, vector_JsType>::internal_dtor_ffb28,
        delete: |p0| unsafe {
            MatcherBase::<*const vector_JsType, vector_JsType>::internal_dtor_ffb28(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const vector_JsType, vector_JsType>::internal_DescribeTo_ostream_ptr_const_4db96,
        DescribeNegationTo:
            MatcherBase::<*const vector_JsType, vector_JsType>::internal_DescribeNegationTo_ostream_ptr_const_d08b1,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_vector_u16_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const vector_u16, vector_u16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const vector_u16, vector_u16> {
        destroy: MatcherBase::<*const vector_u16, vector_u16>::internal_dtor_3f6b3,
        delete: |p0| unsafe {
            MatcherBase::<*const vector_u16, vector_u16>::internal_dtor_3f6b3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const vector_u16, vector_u16>::internal_DescribeTo_ostream_ptr_const_e9a7b,
        DescribeNegationTo:
            MatcherBase::<*const vector_u16, vector_u16>::internal_DescribeNegationTo_ostream_ptr_const_abd9a,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_u8_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const u8, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const u8, u8> {
            destroy: MatcherBase::<*const u8, u8>::internal_dtor_63b46,
            delete: |p0| unsafe {
                MatcherBase::<*const u8, u8>::internal_dtor_63b46(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const u8, u8>::internal_DescribeTo_ostream_ptr_const_74dfe,
            DescribeNegationTo: MatcherBase::<*const u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_8ac3c,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_u32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const u32, u32> {
            destroy: MatcherBase::<*const u32, u32>::internal_dtor_c3bb9,
            delete: |p0| unsafe {
                MatcherBase::<*const u32, u32>::internal_dtor_c3bb9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const u32, u32>::internal_DescribeTo_ostream_ptr_const_88ca2,
            DescribeNegationTo: MatcherBase::<*const u32, u32>::internal_DescribeNegationTo_ostream_ptr_const_82a71,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_u32_array_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_u32_array_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_u32_array_ref_vtable {
            destroy: MatcherBase_u32_array_ref::internal_dtor_43103,
            delete: |p0| unsafe {
                MatcherBase_u32_array_ref::internal_dtor_43103(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_u32_array_ref::internal_DescribeTo_ostream_ptr_const_163dc,
            DescribeNegationTo: MatcherBase_u32_array_ref::internal_DescribeNegationTo_ostream_ptr_const_cab9f,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_usize_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const usize, usize> {
            destroy: MatcherBase::<*const usize, usize>::internal_dtor_7378e,
            delete: |p0| unsafe {
                MatcherBase::<*const usize, usize>::internal_dtor_7378e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const usize, usize>::internal_DescribeTo_ostream_ptr_const_e60c7,
            DescribeNegationTo: MatcherBase::<*const usize, usize>::internal_DescribeNegationTo_ostream_ptr_const_60107,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_u16_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const u16, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const u16, u16> {
            destroy: MatcherBase::<*const u16, u16>::internal_dtor_fced3,
            delete: |p0| unsafe {
                MatcherBase::<*const u16, u16>::internal_dtor_fced3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const u16, u16>::internal_DescribeTo_ostream_ptr_const_f18c9,
            DescribeNegationTo: MatcherBase::<*const u16, u16>::internal_DescribeNegationTo_ostream_ptr_const_8c04e,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Local_Value_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_Local_Value_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_Local_Value_ref_vtable {
            destroy: MatcherBase_Local_Value_ref::internal_dtor_b48d2,
            delete: |p0| unsafe {
                MatcherBase_Local_Value_ref::internal_dtor_b48d2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_Local_Value_ref::internal_DescribeTo_ostream_ptr_const_a74fd,
            DescribeNegationTo: MatcherBase_Local_Value_ref::internal_DescribeNegationTo_ostream_ptr_const_34566,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_SourceLocation_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const SourceLocation, SourceLocation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const SourceLocation, SourceLocation> {
        destroy: MatcherBase::<*const SourceLocation, SourceLocation>::internal_dtor_04c4e,
        delete: |p0| unsafe {
            MatcherBase::<*const SourceLocation, SourceLocation>::internal_dtor_04c4e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const SourceLocation, SourceLocation>::internal_DescribeTo_ostream_ptr_const_0d24f,
        DescribeNegationTo:
            MatcherBase::<*const SourceLocation, SourceLocation>::internal_DescribeNegationTo_ostream_ptr_const_392c9,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_Vector_const_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_Vector_const_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_Vector_const_i32_ref_vtable {
            destroy: MatcherBase_Vector_const_i32_ref::internal_dtor_b4ba6,
            delete: |p0| unsafe {
                MatcherBase_Vector_const_i32_ref::internal_dtor_b4ba6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_Vector_const_i32_ref::internal_DescribeTo_ostream_ptr_const_27275,
            DescribeNegationTo: MatcherBase_Vector_const_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_b8e97,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Vector_i32_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_Vector_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_Vector_i32_ref_vtable {
            destroy: MatcherBase_Vector_i32_ref::internal_dtor_1f5f3,
            delete: |p0| unsafe {
                MatcherBase_Vector_i32_ref::internal_dtor_1f5f3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_Vector_i32_ref::internal_DescribeTo_ostream_ptr_const_9ed82,
            DescribeNegationTo: MatcherBase_Vector_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_f6a25,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_Context_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_Context_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_Context_ref_vtable {
            destroy: MatcherBase_TNode_Context_ref::internal_dtor_82387,
            delete: |p0| unsafe {
                MatcherBase_TNode_Context_ref::internal_dtor_82387(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_Context_ref::internal_DescribeTo_ostream_ptr_const_32b97,
            DescribeNegationTo: MatcherBase_TNode_Context_ref::internal_DescribeNegationTo_ostream_ptr_const_3a9f5,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_Int32T_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_Int32T_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_Int32T_ref_vtable {
            destroy: MatcherBase_TNode_Int32T_ref::internal_dtor_87df2,
            delete: |p0| unsafe {
                MatcherBase_TNode_Int32T_ref::internal_dtor_87df2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_Int32T_ref::internal_DescribeTo_ostream_ptr_const_be43c,
            DescribeNegationTo: MatcherBase_TNode_Int32T_ref::internal_DescribeNegationTo_ostream_ptr_const_520ed,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_IntPtrT_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_IntPtrT_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_IntPtrT_ref_vtable {
            destroy: MatcherBase_TNode_IntPtrT_ref::internal_dtor_e73d5,
            delete: |p0| unsafe {
                MatcherBase_TNode_IntPtrT_ref::internal_dtor_e73d5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_IntPtrT_ref::internal_DescribeTo_ostream_ptr_const_e8ce2,
            DescribeNegationTo: MatcherBase_TNode_IntPtrT_ref::internal_DescribeNegationTo_ostream_ptr_const_71ff7,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_Object_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_Object_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_Object_ref_vtable {
            destroy: MatcherBase_TNode_Object_ref::internal_dtor_df420,
            delete: |p0| unsafe {
                MatcherBase_TNode_Object_ref::internal_dtor_df420(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_Object_ref::internal_DescribeTo_ostream_ptr_const_7145e,
            DescribeNegationTo: MatcherBase_TNode_Object_ref::internal_DescribeNegationTo_ostream_ptr_const_b0059,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_Smi_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_Smi_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_Smi_ref_vtable {
            destroy: MatcherBase_TNode_Smi_ref::internal_dtor_97bfe,
            delete: |p0| unsafe {
                MatcherBase_TNode_Smi_ref::internal_dtor_97bfe(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_Smi_ref::internal_DescribeTo_ostream_ptr_const_3c2f1,
            DescribeNegationTo: MatcherBase_TNode_Smi_ref::internal_DescribeNegationTo_ostream_ptr_const_c754e,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_Uint32T_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_Uint32T_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_Uint32T_ref_vtable {
            destroy: MatcherBase_TNode_Uint32T_ref::internal_dtor_1d527,
            delete: |p0| unsafe {
                MatcherBase_TNode_Uint32T_ref::internal_dtor_1d527(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_Uint32T_ref::internal_DescribeTo_ostream_ptr_const_f8642,
            DescribeNegationTo: MatcherBase_TNode_Uint32T_ref::internal_DescribeNegationTo_ostream_ptr_const_57b38,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TNode_UintPtrT_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_TNode_UintPtrT_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_TNode_UintPtrT_ref_vtable {
            destroy: MatcherBase_TNode_UintPtrT_ref::internal_dtor_36ea3,
            delete: |p0| unsafe {
                MatcherBase_TNode_UintPtrT_ref::internal_dtor_36ea3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_TNode_UintPtrT_ref::internal_DescribeTo_ostream_ptr_const_94b7d,
            DescribeNegationTo: MatcherBase_TNode_UintPtrT_ref::internal_DescribeNegationTo_ostream_ptr_const_60580,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_TryAbortResult_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const i32, i32> {
            destroy: MatcherBase::<*const i32, i32>::internal_dtor_00fe2,
            delete: |p0| unsafe {
                MatcherBase::<*const i32, i32>::internal_dtor_00fe2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_ed0df,
            DescribeNegationTo: MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_0d5a4,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_ZoneVector_BasicBlock_ptr_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_ZoneVector_BasicBlock_ptr_ref_vtable {
        destroy: MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_dtor_6492c,
        delete: |p0| unsafe {
            MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_dtor_6492c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_DescribeTo_ostream_ptr_const_9ea70,
        DescribeNegationTo:
            MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_9d7d9,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_ZoneVector_Node_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_ZoneVector_Node_ptr_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_ZoneVector_Node_ptr_ref_vtable {
        destroy: MatcherBase_ZoneVector_Node_ptr_ref::internal_dtor_9da69,
        delete: |p0| unsafe {
            MatcherBase_ZoneVector_Node_ptr_ref::internal_dtor_9da69(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_ZoneVector_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_47377,
        DescribeNegationTo: MatcherBase_ZoneVector_Node_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_aec7d,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_BasicBlock_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const BasicBlock, BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const BasicBlock, BasicBlock> {
        destroy: MatcherBase::<*const BasicBlock, BasicBlock>::internal_dtor_82c27,
        delete: |p0| unsafe {
            MatcherBase::<*const BasicBlock, BasicBlock>::internal_dtor_82c27(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const BasicBlock, BasicBlock>::internal_DescribeTo_ostream_ptr_const_2d697,
        DescribeNegationTo:
            MatcherBase::<*const BasicBlock, BasicBlock>::internal_DescribeNegationTo_ostream_ptr_const_53586,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_const_CallDescriptor_ptr_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const CallDescriptor, *const CallDescriptor>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const CallDescriptor, *const CallDescriptor> { destroy: MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_dtor_c913a, delete: |p0| unsafe {
        MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_dtor_c913a(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_DescribeTo_ostream_ptr_const_a1041, DescribeNegationTo: MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_DescribeNegationTo_ostream_ptr_const_da5ad, _of: std::marker::PhantomData } },
));

pub static MatcherBase_Inputs_ref_VTABLE: rt::Const<
    (rt::VTable<MatcherBase_vtable<*const Node_Inputs, Node_Inputs>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const Node_Inputs, Node_Inputs> {
        destroy: MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_dtor_643c6,
        delete: |p0| unsafe {
            MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_dtor_643c6(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_DescribeTo_ostream_ptr_const_fbe88,
        DescribeNegationTo:
            MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_DescribeNegationTo_ostream_ptr_const_998b1,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_Uses_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const Node_Uses, Node_Uses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const Node_Uses, Node_Uses> {
            destroy: MatcherBase::<*const Node_Uses, Node_Uses>::internal_dtor_efa7e,
            delete: |p0| unsafe {
                MatcherBase::<*const Node_Uses, Node_Uses>::internal_dtor_efa7e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const Node_Uses, Node_Uses>::internal_DescribeTo_ostream_ptr_const_2795d,
            DescribeNegationTo:
                MatcherBase::<*const Node_Uses, Node_Uses>::internal_DescribeNegationTo_ostream_ptr_const_550b8,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_BitMask_u32_16_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const BitMask_u32_16, BitMask_u32_16>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const BitMask_u32_16, BitMask_u32_16> {
        destroy: MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_dtor_cc040,
        delete: |p0| unsafe {
            MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_dtor_cc040(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_DescribeTo_ostream_ptr_const_fd60a,
        DescribeNegationTo:
            MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_DescribeNegationTo_ostream_ptr_const_df23f,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_BitMask_usize_8_3_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const BitMask_usize_8_3, BitMask_usize_8_3>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<*const BitMask_usize_8_3, BitMask_usize_8_3> { destroy: MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_dtor_0b3cd, delete: |p0| unsafe {
        MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_dtor_0b3cd(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_DescribeTo_ostream_ptr_const_237f5, DescribeNegationTo: MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_DescribeNegationTo_ostream_ptr_const_7b1ac, _of: std::marker::PhantomData } },
));

pub static MatcherBase_Status_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const Status, Status> {
            destroy: MatcherBase::<*const Status, Status>::internal_dtor_66541,
            delete: |p0| unsafe {
                MatcherBase::<*const Status, Status>::internal_dtor_66541(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const Status, Status>::internal_DescribeTo_ostream_ptr_const_9a5d5,
            DescribeNegationTo:
                MatcherBase::<*const Status, Status>::internal_DescribeNegationTo_ostream_ptr_const_db2fd,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_EmbedderStackState_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<i32, i32> {
            destroy: MatcherBase::<i32, i32>::internal_dtor_2a840,
            delete: |p0| unsafe {
                MatcherBase::<i32, i32>::internal_dtor_2a840(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_c46a2,
            DescribeNegationTo: MatcherBase::<i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_617ab,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_GCConfig_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<GCConfig, GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<GCConfig, GCConfig> {
            destroy: MatcherBase::<GCConfig, GCConfig>::internal_dtor_842ce,
            delete: |p0| unsafe {
                MatcherBase::<GCConfig, GCConfig>::internal_dtor_842ce(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<GCConfig, GCConfig>::internal_DescribeTo_ostream_ptr_const_8c4ed,
            DescribeNegationTo: MatcherBase::<GCConfig, GCConfig>::internal_DescribeNegationTo_ostream_ptr_const_9591a,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_f64_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<f64, f64> {
            destroy: MatcherBase::<f64, f64>::internal_dtor_8dfd0,
            delete: |p0| unsafe {
                MatcherBase::<f64, f64>::internal_dtor_8dfd0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<f64, f64>::internal_DescribeTo_ostream_ptr_const_e98bfb8c1ac2199f,
            DescribeNegationTo: MatcherBase::<f64, f64>::internal_DescribeNegationTo_ostream_ptr_const_c2ee5,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_f32_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<f32, f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<f32, f32> {
            destroy: MatcherBase::<f32, f32>::internal_dtor_5580e,
            delete: |p0| unsafe {
                MatcherBase::<f32, f32>::internal_dtor_5580e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<f32, f32>::internal_DescribeTo_ostream_ptr_const_8b0ff,
            DescribeNegationTo: MatcherBase::<f32, f32>::internal_DescribeNegationTo_ostream_ptr_const_1657e,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_i32_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<i32, i32> {
            destroy: MatcherBase::<i32, i32>::internal_dtor_c1061,
            delete: |p0| unsafe {
                MatcherBase::<i32, i32>::internal_dtor_c1061(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_a6d1b,
            DescribeNegationTo: MatcherBase::<i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_709b3,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_isize_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<isize, isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<isize, isize> {
            destroy: MatcherBase::<isize, isize>::internal_dtor_11663,
            delete: |p0| unsafe {
                MatcherBase::<isize, isize>::internal_dtor_11663(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<isize, isize>::internal_DescribeTo_ostream_ptr_const_90c97,
            DescribeNegationTo: MatcherBase::<isize, isize>::internal_DescribeNegationTo_ostream_ptr_const_5080e,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_unique_ptr_IdleTask_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<unique_ptr_IdleTask, unique_ptr_IdleTask>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<unique_ptr_IdleTask, unique_ptr_IdleTask> {
        destroy: MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_dtor_869e1,
        delete: |p0| unsafe {
            MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_dtor_869e1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo:
            MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_DescribeTo_ostream_ptr_const_83221,
        DescribeNegationTo:
            MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_DescribeNegationTo_ostream_ptr_const_e2c10,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_unique_ptr_Task_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> { destroy: MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_bbd9b, delete: |p0| unsafe {
        MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_bbd9b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeTo_ostream_ptr_const_e020f, DescribeNegationTo: MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeNegationTo_ostream_ptr_const_f5307, _of: std::marker::PhantomData } },
));

pub static MatcherBase_u32_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<u32, u32> {
            destroy: MatcherBase::<u32, u32>::internal_dtor_2a259,
            delete: |p0| unsafe {
                MatcherBase::<u32, u32>::internal_dtor_2a259(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<u32, u32>::internal_DescribeTo_ostream_ptr_const_0badd,
            DescribeNegationTo: MatcherBase::<u32, u32>::internal_DescribeNegationTo_ostream_ptr_const_65c30,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_usize_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<usize, usize> {
            destroy: MatcherBase::<usize, usize>::internal_dtor_d87bc,
            delete: |p0| unsafe {
                MatcherBase::<usize, usize>::internal_dtor_d87bc(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<usize, usize>::internal_DescribeTo_ostream_ptr_const_74edb,
            DescribeNegationTo: MatcherBase::<usize, usize>::internal_DescribeNegationTo_ostream_ptr_const_9af45,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Isolate_ptr_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*mut Isolate, *mut Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*mut Isolate, *mut Isolate> {
            destroy: MatcherBase::<*mut Isolate, *mut Isolate>::internal_dtor_f893f,
            delete: |p0| unsafe {
                MatcherBase::<*mut Isolate, *mut Isolate>::internal_dtor_f893f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*mut Isolate, *mut Isolate>::internal_DescribeTo_ostream_ptr_const_fdbe1,
            DescribeNegationTo:
                MatcherBase::<*mut Isolate, *mut Isolate>::internal_DescribeNegationTo_ostream_ptr_const_5257a,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Local_Object_VTABLE: rt::Const<(rt::VTable<MatcherBase_Local_Object_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_Local_Object_vtable {
            destroy: MatcherBase_Local_Object::internal_dtor_2b280,
            delete: |p0| unsafe {
                MatcherBase_Local_Object::internal_dtor_2b280(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_Local_Object::internal_DescribeTo_ostream_ptr_const_3357f,
            DescribeNegationTo: MatcherBase_Local_Object::internal_DescribeNegationTo_ostream_ptr_const_43067,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Local_SharedArrayBuffer_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_Local_SharedArrayBuffer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_Local_SharedArrayBuffer_vtable {
        destroy: MatcherBase_Local_SharedArrayBuffer::internal_dtor_98089,
        delete: |p0| unsafe {
            MatcherBase_Local_SharedArrayBuffer::internal_dtor_98089(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase_Local_SharedArrayBuffer::internal_DescribeTo_ostream_ptr_const_f21e0,
        DescribeNegationTo: MatcherBase_Local_SharedArrayBuffer::internal_DescribeNegationTo_ostream_ptr_const_5e0ce,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_FunctionRef_fn_VTABLE: rt::Const<(rt::VTable<MatcherBase_FunctionRef_fn_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_FunctionRef_fn_vtable {
            destroy: MatcherBase_FunctionRef_fn::internal_dtor_70868,
            delete: |p0| unsafe {
                MatcherBase_FunctionRef_fn::internal_dtor_70868(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_FunctionRef_fn::internal_DescribeTo_ostream_ptr_const_5fd3c,
            DescribeNegationTo: MatcherBase_FunctionRef_fn::internal_DescribeNegationTo_ostream_ptr_const_32cc5,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_ExternalReference_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<ExternalReference, ExternalReference>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<ExternalReference, ExternalReference> {
        destroy: MatcherBase::<ExternalReference, ExternalReference>::internal_dtor_a7c24,
        delete: |p0| unsafe {
            MatcherBase::<ExternalReference, ExternalReference>::internal_dtor_a7c24(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<ExternalReference, ExternalReference>::internal_DescribeTo_ostream_ptr_const_66107,
        DescribeNegationTo:
            MatcherBase::<ExternalReference, ExternalReference>::internal_DescribeNegationTo_ostream_ptr_const_47b5b,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_Handle_HeapObject_VTABLE: rt::Const<(rt::VTable<MatcherBase_Handle_HeapObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_Handle_HeapObject_vtable {
            destroy: MatcherBase_Handle_HeapObject::internal_dtor_0c0a2,
            delete: |p0| unsafe {
                MatcherBase_Handle_HeapObject::internal_dtor_0c0a2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_Handle_HeapObject::internal_DescribeTo_ostream_ptr_const_145cd,
            DescribeNegationTo: MatcherBase_Handle_HeapObject::internal_DescribeNegationTo_ostream_ptr_const_f590a,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_MachineRepresentation_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<u8, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<u8, u8> {
            destroy: MatcherBase::<u8, u8>::internal_dtor_2f768,
            delete: |p0| unsafe {
                MatcherBase::<u8, u8>::internal_dtor_2f768(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95,
            DescribeNegationTo: MatcherBase::<u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_3dae3,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_MachineType_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<MachineType, MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<MachineType, MachineType> {
            destroy: MatcherBase::<MachineType, MachineType>::internal_dtor_fee01,
            delete: |p0| unsafe {
                MatcherBase::<MachineType, MachineType>::internal_dtor_fee01(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54,
            DescribeNegationTo:
                MatcherBase::<MachineType, MachineType>::internal_DescribeNegationTo_ostream_ptr_const_45f3f,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_BasicBlock_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<*const *mut BasicBlock, *mut BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<*const *mut BasicBlock, *mut BasicBlock> {
        destroy: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_dtor_6faee,
        delete: |p0| unsafe {
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_dtor_6faee(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_DescribeTo_ostream_ptr_const_692a4,
        DescribeNegationTo:
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_DescribeNegationTo_ostream_ptr_const_2d63a,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_ContextAccess_VTABLE: rt::Const<
    (rt::VTable<MatcherBase_vtable<ContextAccess, ContextAccess>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<ContextAccess, ContextAccess> {
        destroy: MatcherBase::<ContextAccess, ContextAccess>::internal_dtor_caa37,
        delete: |p0| unsafe {
            MatcherBase::<ContextAccess, ContextAccess>::internal_dtor_caa37(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<ContextAccess, ContextAccess>::internal_DescribeTo_ostream_ptr_const_2f6b9,
        DescribeNegationTo:
            MatcherBase::<ContextAccess, ContextAccess>::internal_DescribeNegationTo_ostream_ptr_const_c0f34,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_ElementAccess_VTABLE: rt::Const<
    (rt::VTable<MatcherBase_vtable<ElementAccess, ElementAccess>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<ElementAccess, ElementAccess> {
        destroy: MatcherBase::<ElementAccess, ElementAccess>::internal_dtor_99c2d,
        delete: |p0| unsafe {
            MatcherBase::<ElementAccess, ElementAccess>::internal_dtor_99c2d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeTo_ostream_ptr_const_3a6d5,
        DescribeNegationTo:
            MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeNegationTo_ostream_ptr_const_eaec4,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_FieldAccess_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<FieldAccess, FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<FieldAccess, FieldAccess> {
            destroy: MatcherBase::<FieldAccess, FieldAccess>::internal_dtor_661a6,
            delete: |p0| unsafe {
                MatcherBase::<FieldAccess, FieldAccess>::internal_dtor_661a6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeTo_ostream_ptr_const_50a98,
            DescribeNegationTo:
                MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeNegationTo_ostream_ptr_const_b2e96,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_IfValueParameters_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<IfValueParameters, IfValueParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<IfValueParameters, IfValueParameters> {
        destroy: MatcherBase::<IfValueParameters, IfValueParameters>::internal_dtor_c03bf,
        delete: |p0| unsafe {
            MatcherBase::<IfValueParameters, IfValueParameters>::internal_dtor_c03bf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: MatcherBase::<IfValueParameters, IfValueParameters>::internal_DescribeTo_ostream_ptr_const_478ca,
        DescribeNegationTo:
            MatcherBase::<IfValueParameters, IfValueParameters>::internal_DescribeNegationTo_ostream_ptr_const_b668e,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_Node_ptr_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*mut Node, *mut Node> {
            destroy: MatcherBase::<*mut Node, *mut Node>::internal_dtor_636d0,
            delete: |p0| unsafe {
                MatcherBase::<*mut Node, *mut Node>::internal_dtor_636d0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f,
            DescribeNegationTo:
                MatcherBase::<*mut Node, *mut Node>::internal_DescribeNegationTo_ostream_ptr_const_85b07,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const *mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const *mut Node, *mut Node> {
            destroy: MatcherBase::<*const *mut Node, *mut Node>::internal_dtor_15b14,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::internal_dtor_15b14(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const *mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_86e79,
            DescribeNegationTo:
                MatcherBase::<*const *mut Node, *mut Node>::internal_DescribeNegationTo_ostream_ptr_const_d3578,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_NumberOperationHint_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<u8, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<u8, u8> {
            destroy: MatcherBase::<u8, u8>::internal_dtor_96564,
            delete: |p0| unsafe {
                MatcherBase::<u8, u8>::internal_dtor_96564(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_8d4b5,
            DescribeNegationTo: MatcherBase::<u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_b83c9,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_ObjectAccess_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<ObjectAccess, ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<ObjectAccess, ObjectAccess> {
            destroy: MatcherBase::<ObjectAccess, ObjectAccess>::internal_dtor_57c92,
            delete: |p0| unsafe {
                MatcherBase::<ObjectAccess, ObjectAccess>::internal_dtor_57c92(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<ObjectAccess, ObjectAccess>::internal_DescribeTo_ostream_ptr_const_5eb74,
            DescribeNegationTo:
                MatcherBase::<ObjectAccess, ObjectAccess>::internal_DescribeNegationTo_ostream_ptr_const_2213c,
            _of: std::marker::PhantomData,
        },
    },));

pub static MatcherBase_StackSlotRepresentation_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<StackSlotRepresentation, StackSlotRepresentation>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MatcherBase_vtable::<StackSlotRepresentation, StackSlotRepresentation> { destroy: MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_dtor_52fee, delete: |p0| unsafe {
        MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_dtor_52fee(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_DescribeTo_ostream_ptr_const_4514c, DescribeNegationTo: MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_DescribeNegationTo_ostream_ptr_const_848f1, _of: std::marker::PhantomData } },
));

pub static MatcherBase_StoreRepresentation_VTABLE: rt::Const<(
    rt::VTable<MatcherBase_vtable<StoreRepresentation, StoreRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBase_vtable::<StoreRepresentation, StoreRepresentation> {
        destroy: MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_dtor_70304,
        delete: |p0| unsafe {
            MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_dtor_70304(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo:
            MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_DescribeTo_ostream_ptr_const_c0d37,
        DescribeNegationTo:
            MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_DescribeNegationTo_ostream_ptr_const_0c42e,
        _of: std::marker::PhantomData,
    },
},));

pub static MatcherBase_Status_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<Status, Status> {
            destroy: MatcherBase::<Status, Status>::internal_dtor_fa72e,
            delete: |p0| unsafe {
                MatcherBase::<Status, Status>::internal_dtor_fa72e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<Status, Status>::internal_DescribeTo_ostream_ptr_const_2fc9f,
            DescribeNegationTo: MatcherBase::<Status, Status>::internal_DescribeNegationTo_ostream_ptr_const_7403e,
            _of: std::marker::PhantomData,
        },
    },));

impl MatcherBase<*const *mut i8, *mut i8> {
    /// Describes this matcher to an ostream.
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_ae6e7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    /// Describes the negation of this matcher to an ostream.
    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_f8a64(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn ctor_i8_ptr_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const *mut i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_i8_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut i8, *mut i8>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const *mut i8>);
        Self::Init_154e(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_dd318(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_i8_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ad1b(
        m: *const Self,
        value: *const *mut i8,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_i8_ptr_ref_ValuePolicy_ca0b::Get::<*mut i8>(m);
        PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::MatchAndExplain(
            this_1 as *const PolymorphicMatcher_MonomorphicImpl<StrEqualityMatcher_string, *const *mut i8>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_8610(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_i8_ptr_ref_ValuePolicy_ca0b::Get::<*mut i8>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_i8_ptr_ref_ValuePolicy_ca0b::Get::<*mut i8>(m) as *const MatcherDescriberInterface;
            PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::testing_DescribeTo_ostream_ptr_const_1e717(this_2 as *const PolymorphicMatcher_MonomorphicImpl<StrEqualityMatcher_string, *const *mut i8>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_1ed9(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_7aab(&mut make_tuple_db12(m, MatcherBase_i8_ptr_ref_ValuePolicy_ca0b::Get::<*mut i8>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_7830(this: *mut Self) -> *const MatcherBase_VTable<*const *mut i8, *mut i8> {
        MatcherBase_i8_ptr_ref_GetVTable_7830_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_154e(this: *mut Self, m: *mut *const MatcherInterface<*const *mut i8>) {
        (*this).vtable_ = Self::GetVTable_7830(this);
        MatcherBase_i8_ptr_ref_ValuePolicy_ca0b::Init::<*mut i8>(this, *m);
    }
}

impl MatcherBase<*const i32, i32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_de347(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f1b5c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_ed0df(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_182af(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_16acd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_0d5a4(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_e1117() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const i32, i32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_new_0e782() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const i32, i32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_i32_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const i32>);
        Self::Init_MatcherInterface_i32_ref_ptr_ref(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn ctor_TryAbortResult_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const i32>);
        Self::Init_62b9(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn ctor_4a1f(this: *mut Self, m: *mut EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const i32>);
        // NOLINT
        Self::Init_EqMatcher_EmbedderStackState(this, m);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_i32_void_EqMatcher_i32_ref_276_523fa(
        this: *mut Self,
        m: *mut EqMatcher<i32>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const i32>);
        // NOLINT
        Self::internal_Init_EqMatcher_i32_EqMatcher_i32_ref_439_eb9c7(this, m);
    }

    #[inline]
    pub unsafe fn ctor_c1d9(this: *mut Self, m: *const EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const i32>);
        // NOLINT
        Self::Init_EqMatcher_TryAbortResult_ref(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_EmbedderStackState_ref_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_i32_ref_ref_43531(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_i32_ref_ref_ca20e(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        this
    }

    #[inline]
    pub unsafe fn new_MatcherBase_TryAbortResult_ref_ref(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const i32, i32>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_3094a(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn internal_dtor_2d0fa(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn internal_dtor_00fe2(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_f172_plain(
        p0: *const Self,
        p1: *const EmbedderStackState,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_91967(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_i32_1_plain_MatcherBase_i32_ref_ref(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_91967(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_c36a_plain(
        p0: *const Self,
        p1: *const TryAbortResult,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_91967(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_436a(
        m: *const Self,
        value: *const i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_i32_ref_ValuePolicy_d6da::Get::<i32>(m);
        AnyOfMatcherImpl::<*const i32, Matcher_i32_ref>::MatchAndExplain(
            this_1 as *const AnyOfMatcherImpl<*const i32, Matcher_i32_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_e68c(
        m: *const Self,
        value: *const TryAbortResult,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_i32_ref_ValuePolicy_d6da::Get::<TryAbortResult>(m);
        AnyOfMatcherImpl::<*const TryAbortResult, Matcher_TryAbortResult_ref>::MatchAndExplain_TryAbortResult_ref(
            this_1 as *const AnyOfMatcherImpl<*const TryAbortResult, Matcher_TryAbortResult_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_4147(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<i32>::internal_DescribeNegationTo_ostream_ptr_const_86a99(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<EmbedderStackState>(
                    m,
                ) as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::internal_DescribeTo_ostream_ptr_const_11c39(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<EmbedderStackState>(
                    m,
                ) as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_740e(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_i32_ref_ValuePolicy_d6da::Get::<i32>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_i32_ref_ValuePolicy_d6da::Get::<i32>(m) as *const MatcherDescriberInterface;
            AnyOfMatcherImpl::<*const i32, Matcher_i32_ref>::internal_DescribeTo_ostream_ptr_const_dd6b8(
                this_2 as *const AnyOfMatcherImpl<*const i32, Matcher_i32_ref>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_i32_1_MatcherBase_i32_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<i32>::internal_DescribeNegationTo_ostream_ptr_const_c688f(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<i32>(m)
                    as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::internal_DescribeTo_ostream_ptr_const_60b28(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<i32>(m)
                    as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_1c06(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_i32_ref_ValuePolicy_d6da::Get::<TryAbortResult>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_i32_ref_ValuePolicy_d6da::Get::<TryAbortResult>(m) as *const MatcherDescriberInterface;
            AnyOfMatcherImpl::<*const TryAbortResult, Matcher_TryAbortResult_ref>::internal_DescribeTo_ostream_ptr_const_ff2fe(this_2 as *const AnyOfMatcherImpl<*const TryAbortResult, Matcher_TryAbortResult_ref>, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_b824(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<i32>::internal_DescribeNegationTo_ostream_ptr_const_86a99(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<TryAbortResult>(m)
                    as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::internal_DescribeTo_ostream_ptr_const_11c39(
                MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<TryAbortResult>(m)
                    as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_0170(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_9af3(&mut make_tuple_655a(
            m,
            MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<EmbedderStackState>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_b288(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_7781(&mut make_tuple_f249(m, MatcherBase_i32_ref_ValuePolicy_d6da::Get::<i32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_i32_1_MatcherBase_i32_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_573c(&mut make_tuple_8e56(
            m,
            MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<i32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_d0b8(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_8915(&mut make_tuple_ac56(m, MatcherBase_i32_ref_ValuePolicy_d6da::Get::<TryAbortResult>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ec9a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_67b1(&mut make_tuple_caa3(
            m,
            MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Get::<TryAbortResult>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_269d(this: *mut Self) -> *const MatcherBase_VTable<*const i32, i32> {
        MatcherBase_EmbedderStackState_ref_GetVTable_269d_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_305a(this: *mut Self) -> *const MatcherBase_VTable<*const i32, i32> {
        MatcherBase_i32_ref_GetVTable_305a_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_i32_1_367_5c6fb(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const i32, i32> {
        MatcherBase_i32_ref_GetVTable_ValuePolicy_EqMatcher_i32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_200d(this: *mut Self) -> *const MatcherBase_VTable<*const i32, i32> {
        MatcherBase_TryAbortResult_ref_GetVTable_200d_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_a4aa(this: *mut Self) -> *const MatcherBase_VTable<*const i32, i32> {
        MatcherBase_TryAbortResult_ref_GetVTable_a4aa_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_EmbedderStackState(this: *mut Self, m: *mut EqMatcher<i32>) {
        (*this).vtable_ = Self::GetVTable_269d(this);
        MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Init::<EmbedderStackState>(
            this, *m,
        );
    }

    #[inline]
    pub unsafe fn Init_MatcherInterface_i32_ref_ptr_ref(this: *mut Self, m: *mut *const MatcherInterface<*const i32>) {
        (*this).vtable_ = Self::GetVTable_305a(this);
        MatcherBase_i32_ref_ValuePolicy_d6da::Init::<i32>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_i32_EqMatcher_i32_ref_439_eb9c7(this: *mut Self, m: *mut EqMatcher<i32>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_i32_1_367_5c6fb(this);
        MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Init::<i32>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_62b9(this: *mut Self, m: *mut *const MatcherInterface<*const i32>) {
        (*this).vtable_ = Self::GetVTable_200d(this);
        MatcherBase_i32_ref_ValuePolicy_d6da::Init::<TryAbortResult>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TryAbortResult_ref(this: *mut Self, m: *const EqMatcher<i32>) {
        (*this).vtable_ = Self::GetVTable_a4aa(this);
        MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1::Init::<TryAbortResult>(this, *m);
    }
}

impl MatcherBase<*const f64, f64> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_d5e98(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_72d31(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_55286() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const f64, f64>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_f64_ref_MatcherInterface_f64_ref_ptr_269_52cff(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const f64>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const f64, f64>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const f64>);
        Self::internal_Init_MatcherInterface_f64_ref_ptr_ref_MatcherInterface_f64_ref_ptr_ref_439_b4992(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_276_e9623(
        this: *mut Self,
        m: *mut EqMatcher<f64>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const f64, f64>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const f64>);
        // NOLINT
        Self::internal_Init_EqMatcher_f64_EqMatcher_f64_ref_439_1009f(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_31979(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_f64_1_plain_MatcherBase_f64_ref_ref(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_f64_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_b5a4(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_f64_ref_ValuePolicy_300e::Get::<f64>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const f64>)).MatchAndExplain)(this_1, value, listener)
    }

    #[inline]
    pub unsafe fn DescribeImpl_7613(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_f64_ref_ValuePolicy_300e::Get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_f64_ref_ValuePolicy_300e::Get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_f64_1_MatcherBase_f64_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<f64>::internal_DescribeNegationTo_ostream_ptr_const_18671(
                MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        } else {
            ComparisonBase::<f64>::internal_DescribeTo_ostream_ptr_const_0dccf(
                MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_15f3(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_1d20(&mut make_tuple_665b(m, MatcherBase_f64_ref_ValuePolicy_300e::Get::<f64>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_f64_1_MatcherBase_f64_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_18d1(&mut make_tuple_a157(m, MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_9daf(this: *mut Self) -> *const MatcherBase_VTable<*const f64, f64> {
        MatcherBase_f64_ref_GetVTable_9daf_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_f64_1_367_5ee33(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const f64, f64> {
        MatcherBase_f64_ref_GetVTable_ValuePolicy_EqMatcher_f64_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_MatcherInterface_f64_ref_ptr_ref_MatcherInterface_f64_ref_ptr_ref_439_b4992(
        this: *mut Self,
        m: *mut *const MatcherInterface<*const f64>,
    ) {
        (*this).vtable_ = Self::GetVTable_9daf(this);
        MatcherBase_f64_ref_ValuePolicy_300e::Init::<f64>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_f64_EqMatcher_f64_ref_439_1009f(this: *mut Self, m: *mut EqMatcher<f64>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_f64_1_367_5ee33(this);
        MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1::Init::<f64>(this, *m);
    }
}

impl MatcherBase<*const map_u32_i32, map_u32_i32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_28e67(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_346bd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_map_UseCounterFeature_i32_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const map_u32_i32>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_map_UseCounterFeature_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const map_u32_i32, map_u32_i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const map_u32_i32>);
        Self::Init_9c38(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_c2557(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_map_UseCounterFeature_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_fc07(
        m: *const Self,
        value: *const map_u32_i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a::Get::<map_u32_i32>(m);
        UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref::MatchAndExplain(
            this_1 as *const UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_b80b(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a::Get::<map_u32_i32>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a::Get::<map_u32_i32>(m)
                as *const MatcherDescriberInterface;
            UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref::DescribeTo(
                this_2 as *const UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_3039(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_9504(&mut make_tuple_95e2(
            m,
            MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a::Get::<map_u32_i32>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_b6cb(this: *mut Self) -> *const MatcherBase_VTable<*const map_u32_i32, map_u32_i32> {
        MatcherBase_map_UseCounterFeature_i32_ref_GetVTable_b6cb_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_9c38(this: *mut Self, m: *mut *const MatcherInterface<*const map_u32_i32>) {
        (*this).vtable_ = Self::GetVTable_b6cb(this);
        MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a::Init::<map_u32_i32>(this, *m);
    }
}

impl MatcherBase_dd2b {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_5fda6(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_ec1fd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_a5613() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_dd2b_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_dd2b_Buffer),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_dd2b_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_4dae(this: *mut Self, m: *mut EqMatcher_pair_const_UseCounterFeature_i32) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_dd2b_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_dd2b_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_dd2b_Buffer);
        // NOLINT
        Self::Init_e466(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_dd2b_ref(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_dd2b_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_dd2b_VTable>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_7b15f(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_dd2b_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn MatchAndExplainImpl_4620(
        m: *const Self,
        value: pair<u32, i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase_57a1::MatchAndExplain_pair_const_UseCounterFeature_i32(
            MatcherBase_dd2b_ValuePolicy_380a::Get::<pair<u32, i32>>(m) as *const ComparisonBase_57a1,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_4620_plain(
        p0: *const Self,
        p1: *const pair<u32, i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_4620(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_6380(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase_57a1::internal_DescribeNegationTo_ostream_ptr_const_2c940(
                MatcherBase_dd2b_ValuePolicy_380a::Get::<pair<u32, i32>>(m) as *const ComparisonBase_57a1,
                os,
            );
        } else {
            ComparisonBase_57a1::internal_DescribeTo_ostream_ptr_const_11b9a(
                MatcherBase_dd2b_ValuePolicy_380a::Get::<pair<u32, i32>>(m) as *const ComparisonBase_57a1,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_c494(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_3fd6(&mut make_tuple_1473(m, MatcherBase_dd2b_ValuePolicy_380a::Get::<pair<u32, i32>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ff8d(this: *mut Self) -> *const MatcherBase_dd2b_VTable {
        MatcherBase_dd2b_GetVTable_ff8d_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_e466(this: *mut Self, m: *mut EqMatcher_pair_const_UseCounterFeature_i32) {
        (*this).vtable_ = Self::GetVTable_ff8d(this);
        MatcherBase_dd2b_ValuePolicy_380a::Init::<pair<u32, i32>>(this, *m);
    }
}

impl MatcherBase_span_const_i32_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_aa0d2(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_4258d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_span_const_i32_ref(this: *mut Self, mut impl_: *const MatcherInterface_span_const_i32_ref) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_span_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_span_const_i32_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_span_const_i32_ref_Buffer);
        Self::Init_adce(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_1604d(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_span_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_4f5f(
        m: *const Self,
        value: *const __Cr_span_af3c9<i32, *const i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_span_const_i32_ref_ValuePolicy_9eca::Get::<__Cr_span_af3c9<i32, *const i32>>(m);
        ElementsAreMatcherImpl_span_const_i32_ref::MatchAndExplain_span_const_i32_ref(
            this_1 as *const ElementsAreMatcherImpl_span_const_i32_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_04f4(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_span_const_i32_ref_ValuePolicy_9eca::Get::<__Cr_span_af3c9<i32, *const i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_span_const_i32_ref_ValuePolicy_9eca::Get::<__Cr_span_af3c9<i32, *const i32>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_span_const_i32_ref::internal_DescribeTo_ostream_ptr_const_756ec(
                this_2 as *const ElementsAreMatcherImpl_span_const_i32_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_2da8(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_97ce(&mut make_tuple_352a(
            m,
            MatcherBase_span_const_i32_ref_ValuePolicy_9eca::Get::<__Cr_span_af3c9<i32, *const i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_08cc(this: *mut Self) -> *const MatcherBase_span_const_i32_ref_VTable {
        MatcherBase_span_const_i32_ref_GetVTable_08cc_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_adce(this: *mut Self, m: *mut *const MatcherInterface_span_const_i32_ref) {
        (*this).vtable_ = Self::GetVTable_08cc(this);
        MatcherBase_span_const_i32_ref_ValuePolicy_9eca::Init::<__Cr_span_af3c9<i32, *const i32>>(this, *m);
    }
}

impl MatcherBase_span_i32_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_b0c5f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_93435(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_span_i32_ref(this: *mut Self, mut impl_: *const MatcherInterface_span_i32_ref) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_span_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_span_i32_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_span_i32_ref_Buffer);
        Self::Init_e544(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_82114(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_span_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_7081(
        m: *const Self,
        value: *const __Cr_span_af3c9<i32, *mut i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_span_i32_ref_ValuePolicy_0a41::Get::<__Cr_span_af3c9<i32, *mut i32>>(m);
        ElementsAreMatcherImpl_span_i32_ref::MatchAndExplain_span_i32_ref(
            this_1 as *const ElementsAreMatcherImpl_span_i32_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_e777(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_span_i32_ref_ValuePolicy_0a41::Get::<__Cr_span_af3c9<i32, *mut i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_span_i32_ref_ValuePolicy_0a41::Get::<__Cr_span_af3c9<i32, *mut i32>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_span_i32_ref::internal_DescribeTo_ostream_ptr_const_78503(
                this_2 as *const ElementsAreMatcherImpl_span_i32_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_6e77(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_70bc(&mut make_tuple_fc61(
            m,
            MatcherBase_span_i32_ref_ValuePolicy_0a41::Get::<__Cr_span_af3c9<i32, *mut i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_64c9(this: *mut Self) -> *const MatcherBase_span_i32_ref_VTable {
        MatcherBase_span_i32_ref_GetVTable_64c9_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_e544(this: *mut Self, m: *mut *const MatcherInterface_span_i32_ref) {
        (*this).vtable_ = Self::GetVTable_64c9(this);
        MatcherBase_span_i32_ref_ValuePolicy_0a41::Init::<__Cr_span_af3c9<i32, *mut i32>>(this, *m);
    }
}

impl MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_585a3(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_cc30d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_44998(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const __Cr_tuple_ae173, __Cr_tuple_ae173>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_ae173>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_cf40b(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_7f7f0(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1(
        m: *const Self,
        value: __Cr_tuple_ae173,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const __Cr_tuple_ae173, AnythingMatcher>::Get::<__Cr_tuple_ae173>(
            m,
        ))
        .MatchAndExplain::<__Cr_tuple_ae173>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_plain(
        p0: *const Self,
        p1: *const __Cr_tuple_ae173,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const __Cr_tuple_ae173, AnythingMatcher>::Get::<
                __Cr_tuple_ae173,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const __Cr_tuple_ae173, AnythingMatcher>::Get::<
                __Cr_tuple_ae173,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_9737(&mut make_tuple_6ee8(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const __Cr_tuple_ae173, AnythingMatcher>::Get::<__Cr_tuple_ae173>(
                m,
            ),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2b422(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const __Cr_tuple_ae173, __Cr_tuple_ae173> {
        MatcherBase_tuple_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_cf40b(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2b422(this);
        internal_MatcherBase_ValuePolicy_60423::<*const __Cr_tuple_ae173, AnythingMatcher>::Init_AnythingMatcher::<
            __Cr_tuple_ae173,
        >(this, *m);
    }
}

impl MatcherBase_tuple_EmbedderStackState_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_54e6d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_60e28(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_dtor_dddd5(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase_tuple_GCConfig_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_dc25b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_7ceb4(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_c9e94(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_tuple_GCConfig_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_39ed7<GCConfig>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_ac1c4(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_15675(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref(
        m: *const Self,
        value: *const __Cr_tuple_39ed7<GCConfig>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<GCConfig>>(m))
            .MatchAndExplain::<*const __Cr_tuple_39ed7<GCConfig>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<GCConfig>>(m))
                .DescribeNegationTo(os);
        } else {
            (*MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<GCConfig>>(m))
                .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5dab(&mut make_tuple_61f0(
            m,
            MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<GCConfig>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_53bf0(
        this: *mut Self,
    ) -> *const MatcherBase_tuple_GCConfig_ref_VTable {
        MatcherBase_tuple_GCConfig_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_ac1c4(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_53bf0(this);
        MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<__Cr_tuple_39ed7<GCConfig>>(
            this, *m,
        );
    }
}

impl MatcherBase_tuple_f64_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_29c8a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_778ab(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_388ed(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_tuple_f64_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_39ed7<f64>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_a8c2a(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_e7498(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref(
        m: *const Self,
        value: *const __Cr_tuple_39ed7<f64>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<f64>>(m))
            .MatchAndExplain::<*const __Cr_tuple_39ed7<f64>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<f64>>(m))
                .DescribeNegationTo(os);
        } else {
            (*MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<f64>>(m)).DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_54bb(&mut make_tuple_fa8a(
            m,
            MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<f64>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_69a8c(
        this: *mut Self,
    ) -> *const MatcherBase_tuple_f64_ref_VTable {
        MatcherBase_tuple_f64_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_a8c2a(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_69a8c(this);
        MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<__Cr_tuple_39ed7<f64>>(
            this, *m,
        );
    }
}

impl MatcherBase<*const tuple_122e, tuple_122e> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_704a1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_1a22f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_dtor_41829(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_eea0_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_bcc0f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_0e8e7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_988b8(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_81dc_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ =
            std::ptr::null::<MatcherBase_VTable<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_unique_ptr_Task_e724>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_64334(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_fea09(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_81dc_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_81dc_ref(
        m: *const Self,
        value: *const tuple_unique_ptr_Task_e724,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_unique_ptr_Task_e724, AnythingMatcher>::Get::<
            tuple_unique_ptr_Task_e724,
        >(m))
        .MatchAndExplain::<*const tuple_unique_ptr_Task_e724>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_unique_ptr_Task_e724, AnythingMatcher>::Get::<
                tuple_unique_ptr_Task_e724,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_unique_ptr_Task_e724, AnythingMatcher>::Get::<
                tuple_unique_ptr_Task_e724,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_c43f(&mut make_tuple_3cfd(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_unique_ptr_Task_e724, AnythingMatcher>::Get::<
                tuple_unique_ptr_Task_e724,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_a9476(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724> {
        MatcherBase_81dc_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_64334(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_a9476(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_unique_ptr_Task_e724, AnythingMatcher>::Init_AnythingMatcher::<tuple_unique_ptr_Task_e724>(this, *m);
    }
}

impl MatcherBase<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_41ce7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_4bf4d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_dtor_37ac7(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_7554_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase_tuple_usize_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_18a97(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_86877(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_30a46(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_usize_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_tuple_usize_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_39ed7<usize>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_da754(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_77d1c(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_usize_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref(
        m: *const Self,
        value: *const __Cr_tuple_39ed7<usize>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<usize>>(m))
            .MatchAndExplain::<*const __Cr_tuple_39ed7<usize>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<usize>>(m))
                .DescribeNegationTo(os);
        } else {
            (*MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<usize>>(m))
                .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_c291(&mut make_tuple_e889(
            m,
            MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<usize>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_5de42(
        this: *mut Self,
    ) -> *const MatcherBase_tuple_usize_ref_VTable {
        MatcherBase_tuple_usize_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_da754(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_5de42(this);
        MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<__Cr_tuple_39ed7<usize>>(
            this, *m,
        );
    }
}

impl MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f5465(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_0f919(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_004ec(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_Isolate_ptr_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_Isolate_ptr_u32>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f1b9c(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_c9237(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_Isolate_ptr_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref(
        m: *const Self,
        value: *const tuple_Isolate_ptr_u32,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_u32, AnythingMatcher>::Get::<
            tuple_Isolate_ptr_u32,
        >(m))
        .MatchAndExplain::<*const tuple_Isolate_ptr_u32>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_u32, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_u32,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_u32, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_u32,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_9a33(&mut make_tuple_d601(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_u32, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_u32,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_e64b4(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32> {
        MatcherBase_tuple_Isolate_ptr_u32_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f1b9c(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_e64b4(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_u32, AnythingMatcher>::Init_AnythingMatcher::<
            tuple_Isolate_ptr_u32,
        >(this, *m);
    }
}

impl MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_9bfc8(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_9a3dd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_921a4(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_d8e1_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<
            MatcherBase_VTable<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>,
        >();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_Isolate_ptr_Local_Object>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_90384(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_4b3a4(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_d8e1_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref(
        m: *const Self,
        value: *const tuple_Isolate_ptr_Local_Object,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_Local_Object, AnythingMatcher>::Get::<
            tuple_Isolate_ptr_Local_Object,
        >(m))
        .MatchAndExplain::<*const tuple_Isolate_ptr_Local_Object>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_Local_Object, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_Local_Object,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_Local_Object, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_Local_Object,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_f237(&mut make_tuple_84fd(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_Local_Object, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_Local_Object,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_47f39(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object> {
        MatcherBase_d8e1_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_90384(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_47f39(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_Local_Object, AnythingMatcher>::Init_AnythingMatcher::<tuple_Isolate_ptr_Local_Object>(this, *m);
    }
}

impl MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_bba47(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_0d7b0(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_80a9d(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_c2c4_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_Isolate_ptr_8b82>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_fe12c(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_a61bc(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_c2c4_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref(
        m: *const Self,
        value: *const tuple_Isolate_ptr_8b82,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_8b82, AnythingMatcher>::Get::<
            tuple_Isolate_ptr_8b82,
        >(m))
        .MatchAndExplain::<*const tuple_Isolate_ptr_8b82>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_8b82, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_8b82,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_8b82, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_8b82,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_f3b3(&mut make_tuple_dd31(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_8b82, AnythingMatcher>::Get::<
                tuple_Isolate_ptr_8b82,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0a71a(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82> {
        MatcherBase_c2c4_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_fe12c(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0a71a(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_Isolate_ptr_8b82, AnythingMatcher>::Init_AnythingMatcher::<
            tuple_Isolate_ptr_8b82,
        >(this, *m);
    }
}

impl MatcherBase_tuple_Isolate_ptr_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_a5e11(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_fe205(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_99f4c(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_Isolate_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_tuple_Isolate_ptr_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_39ed7<*mut Isolate>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_eefae(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_484b2(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_Isolate_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref(
        m: *const Self,
        value: *const __Cr_tuple_39ed7<*mut Isolate>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Isolate>>(m))
            .MatchAndExplain::<*const __Cr_tuple_39ed7<*mut Isolate>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Isolate>>(
                m,
            ))
            .DescribeNegationTo(os);
        } else {
            (*MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Isolate>>(
                m,
            ))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_a43a(&mut make_tuple_53bd(
            m,
            MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Isolate>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_9d177(
        this: *mut Self,
    ) -> *const MatcherBase_tuple_Isolate_ptr_ref_VTable {
        MatcherBase_tuple_Isolate_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_eefae(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_9d177(this);
        MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<
            __Cr_tuple_39ed7<*mut Isolate>,
        >(this, *m);
    }
}

impl MatcherBase<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0b8e0220cfe2199f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_5f0db(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_dtor_0d7bf(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_FunctionRef_fn_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_6b409(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_ea982(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_dtor_559f6(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_Node_ptr_Node_ptr_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_13f85(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_fb32e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_6ee6f(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_cd6b_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_Node_ptr_458a>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_1f055(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_937aa(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_cd6b_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref(
        m: *const Self,
        value: *const tuple_Node_ptr_458a,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_458a, AnythingMatcher>::Get::<
            tuple_Node_ptr_458a,
        >(m))
        .MatchAndExplain::<*const tuple_Node_ptr_458a>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_458a, AnythingMatcher>::Get::<
                tuple_Node_ptr_458a,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_458a, AnythingMatcher>::Get::<
                tuple_Node_ptr_458a,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_e659(&mut make_tuple_143e(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_458a, AnythingMatcher>::Get::<
                tuple_Node_ptr_458a,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_3d598(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a> {
        MatcherBase_cd6b_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_1f055(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_3d598(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_458a, AnythingMatcher>::Init_AnythingMatcher::<
            tuple_Node_ptr_458a,
        >(this, *m);
    }
}

impl MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_7d3e3(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_879a6(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_b29b2(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_Node_ptr_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ =
            std::ptr::null::<MatcherBase_VTable<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const tuple_Node_ptr_Node_ptr>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_7cdb8(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_a0bad(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_Node_ptr_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref(
        m: *const Self,
        value: *const tuple_Node_ptr_Node_ptr,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_Node_ptr, AnythingMatcher>::Get::<
            tuple_Node_ptr_Node_ptr,
        >(m))
        .MatchAndExplain::<*const tuple_Node_ptr_Node_ptr>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_Node_ptr, AnythingMatcher>::Get::<
                tuple_Node_ptr_Node_ptr,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_Node_ptr, AnythingMatcher>::Get::<
                tuple_Node_ptr_Node_ptr,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_0df4(&mut make_tuple_d775(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_Node_ptr, AnythingMatcher>::Get::<
                tuple_Node_ptr_Node_ptr,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_d7139(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr> {
        MatcherBase_tuple_Node_ptr_Node_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_7cdb8(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_d7139(this);
        internal_MatcherBase_ValuePolicy_60423::<*const tuple_Node_ptr_Node_ptr, AnythingMatcher>::Init_AnythingMatcher::<
            tuple_Node_ptr_Node_ptr,
        >(this, *m);
    }
}

impl MatcherBase_tuple_Node_ptr_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_b16c7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_00860(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_0085d(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_tuple_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_tuple_Node_ptr_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_tuple_39ed7<*mut Node>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f1639(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_ee1d1(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_tuple_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref(
        m: *const Self,
        value: *const __Cr_tuple_39ed7<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Node>>(m))
            .MatchAndExplain::<*const __Cr_tuple_39ed7<*mut Node>>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Node>>(m))
                .DescribeNegationTo(os);
        } else {
            (*MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Node>>(m))
                .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_8254(&mut make_tuple_9c25(
            m,
            MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1::Get::<__Cr_tuple_39ed7<*mut Node>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_7ee0c(
        this: *mut Self,
    ) -> *const MatcherBase_tuple_Node_ptr_ref_VTable {
        MatcherBase_tuple_Node_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f1639(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_7ee0c(this);
        MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<__Cr_tuple_39ed7<*mut Node>>(
            this, *m,
        );
    }
}

impl MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_bbb84(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_e5236(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_unique_ptr_Task_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_unique_ptr_Task_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ =
            std::ptr::null::<MatcherBase_VTable<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const __Cr_unique_ptr_Task_abff1>);
        Self::Init_83c3(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_6b01b(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_unique_ptr_Task_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_a2ef(
        m: *const Self,
        value: *const __Cr_unique_ptr_Task_abff1,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c::Get::<__Cr_unique_ptr_Task_abff1>(m);
        PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::MatchAndExplain_unique_ptr_Task_ref(this_1 as *const PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>, value, listener)
    }

    #[inline]
    pub unsafe fn DescribeImpl_0677(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c::Get::<__Cr_unique_ptr_Task_abff1>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c::Get::<__Cr_unique_ptr_Task_abff1>(m)
                as *const MatcherDescriberInterface;
            PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_DescribeTo_ostream_ptr_const_8ebcf(this_2 as *const PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_9914(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_56c7(&mut make_tuple_aafd(
            m,
            MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c::Get::<__Cr_unique_ptr_Task_abff1>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_a609(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
        MatcherBase_unique_ptr_Task_ref_GetVTable_a609_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_83c3(this: *mut Self, m: *mut *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>) {
        (*this).vtable_ = Self::GetVTable_a609(this);
        MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c::Init::<__Cr_unique_ptr_Task_abff1>(this, *m);
    }
}

impl MatcherBase<*const unordered_set_string, unordered_set_string> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2cf3b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_e118c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_unordered_set_string_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const unordered_set_string>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_unordered_set_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const unordered_set_string, unordered_set_string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const unordered_set_string>);
        Self::Init_04cf(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_6e764(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_unordered_set_string_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_7473(
        m: *const Self,
        value: *const unordered_set_string,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_unordered_set_string_ref_ValuePolicy_b105::Get::<unordered_set_string>(m);
        PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::MatchAndExplain_unordered_set_string_ref(this_1 as *const PolymorphicMatcher_MonomorphicImpl<IsEmptyMatcher, *const unordered_set_string>, value, listener)
    }

    #[inline]
    pub unsafe fn DescribeImpl_4a85(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_unordered_set_string_ref_ValuePolicy_b105::Get::<unordered_set_string>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_unordered_set_string_ref_ValuePolicy_b105::Get::<unordered_set_string>(m)
                as *const MatcherDescriberInterface;
            PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::testing_DescribeTo_ostream_ptr_const_725a4(this_2 as *const PolymorphicMatcher_MonomorphicImpl<IsEmptyMatcher, *const unordered_set_string>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_e849(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_8872(&mut make_tuple_1acd(
            m,
            MatcherBase_unordered_set_string_ref_ValuePolicy_b105::Get::<unordered_set_string>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_75af(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const unordered_set_string, unordered_set_string> {
        MatcherBase_unordered_set_string_ref_GetVTable_75af_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_04cf(this: *mut Self, m: *mut *const MatcherInterface<*const unordered_set_string>) {
        (*this).vtable_ = Self::GetVTable_75af(this);
        MatcherBase_unordered_set_string_ref_ValuePolicy_b105::Init::<unordered_set_string>(this, *m);
    }
}

impl MatcherBase<*const vector_i32, vector_i32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_a61f3(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_8c59d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_vector_i32_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const vector_i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const vector_i32, vector_i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const vector_i32>);
        Self::Init_edee(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_9ac8d(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_fe3f(
        m: *const Self,
        value: *const vector_i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_vector_i32_ref_ValuePolicy_5312::Get::<vector_i32>(m);
        ElementsAreMatcherImpl::<*const vector_i32, Matcher_i32_ref>::MatchAndExplain_vector_i32_ref(
            this_1 as *const ElementsAreMatcherImpl<*const vector_i32, Matcher_i32_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_c779(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_vector_i32_ref_ValuePolicy_5312::Get::<vector_i32>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_vector_i32_ref_ValuePolicy_5312::Get::<vector_i32>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl::<*const vector_i32, Matcher_i32_ref>::internal_DescribeTo_ostream_ptr_const_df626(
                this_2 as *const ElementsAreMatcherImpl<*const vector_i32, Matcher_i32_ref>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_eb01(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_dc9a(&mut make_tuple_67a1(m, MatcherBase_vector_i32_ref_ValuePolicy_5312::Get::<vector_i32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_dac5(this: *mut Self) -> *const MatcherBase_VTable<*const vector_i32, vector_i32> {
        MatcherBase_vector_i32_ref_GetVTable_dac5_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_edee(this: *mut Self, m: *mut *const MatcherInterface<*const vector_i32>) {
        (*this).vtable_ = Self::GetVTable_dac5(this);
        MatcherBase_vector_i32_ref_ValuePolicy_5312::Init::<vector_i32>(this, *m);
    }
}

impl MatcherBase<*const vector_string, vector_string> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f9c16(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_afc2c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_vector_string_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const vector_string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_vector_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const vector_string, vector_string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const vector_string>);
        Self::Init_90bf(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_ed8cb(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_vector_string_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_b8cc(
        m: *const Self,
        value: *const vector_string,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_vector_string_ref_ValuePolicy_9315::Get::<vector_string>(m);
        ElementsAreMatcherImpl::<*const vector_string, Matcher_string_ref>::MatchAndExplain_vector_string_ref(
            this_1 as *const ElementsAreMatcherImpl<*const vector_string, Matcher_string_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_6f60(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_vector_string_ref_ValuePolicy_9315::Get::<vector_string>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_vector_string_ref_ValuePolicy_9315::Get::<vector_string>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl::<*const vector_string, Matcher_string_ref>::internal_DescribeTo_ostream_ptr_const_8402c(this_2 as *const ElementsAreMatcherImpl<*const vector_string, Matcher_string_ref>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_5455(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_89ae(&mut make_tuple_bfaf(m, MatcherBase_vector_string_ref_ValuePolicy_9315::Get::<vector_string>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_c303(this: *mut Self) -> *const MatcherBase_VTable<*const vector_string, vector_string> {
        MatcherBase_vector_string_ref_GetVTable_c303_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_90bf(this: *mut Self, m: *mut *const MatcherInterface<*const vector_string>) {
        (*this).vtable_ = Self::GetVTable_c303(this);
        MatcherBase_vector_string_ref_ValuePolicy_9315::Init::<vector_string>(this, *m);
    }
}

impl MatcherBase<*const vector_JsType, vector_JsType> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_4db96(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_d08b1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_vector_u8_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const vector_JsType>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_vector_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const vector_JsType, vector_JsType>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const vector_JsType>);
        Self::Init_8897(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_ffb28(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_vector_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_4b47(
        m: *const Self,
        value: *const vector_JsType,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_vector_u8_ref_ValuePolicy_b07c::Get::<vector_JsType>(m);
        ElementsAreMatcherImpl_vector_u8_ref::MatchAndExplain_vector_u8_ref(
            this_1 as *const ElementsAreMatcherImpl_vector_u8_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_1d31(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_vector_u8_ref_ValuePolicy_b07c::Get::<vector_JsType>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_vector_u8_ref_ValuePolicy_b07c::Get::<vector_JsType>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_vector_u8_ref::internal_DescribeTo_ostream_ptr_const_33c1e(
                this_2 as *const ElementsAreMatcherImpl_vector_u8_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_6e3d(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_5581(&mut make_tuple_b9d5(m, MatcherBase_vector_u8_ref_ValuePolicy_b07c::Get::<vector_JsType>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_32f2(this: *mut Self) -> *const MatcherBase_VTable<*const vector_JsType, vector_JsType> {
        MatcherBase_vector_u8_ref_GetVTable_32f2_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_8897(this: *mut Self, m: *mut *const MatcherInterface<*const vector_JsType>) {
        (*this).vtable_ = Self::GetVTable_32f2(this);
        MatcherBase_vector_u8_ref_ValuePolicy_b07c::Init::<vector_JsType>(this, *m);
    }
}

impl MatcherBase<*const vector_u16, vector_u16> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_e9a7b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_abd9a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_vector_u16_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const vector_u16>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_vector_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const vector_u16, vector_u16>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const vector_u16>);
        Self::Init_18d7(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_3f6b3(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_vector_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_0b16(
        m: *const Self,
        value: *const vector_u16,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_vector_u16_ref_ValuePolicy_65a0::Get::<vector_u16>(m);
        ElementsAreMatcherImpl_vector_u16_ref::MatchAndExplain_vector_u16_ref(
            this_1 as *const ElementsAreMatcherImpl_vector_u16_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_39b9(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_vector_u16_ref_ValuePolicy_65a0::Get::<vector_u16>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_vector_u16_ref_ValuePolicy_65a0::Get::<vector_u16>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_vector_u16_ref::internal_DescribeTo_ostream_ptr_const_e4a44(
                this_2 as *const ElementsAreMatcherImpl_vector_u16_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_d530(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_2a59(&mut make_tuple_1a5a(m, MatcherBase_vector_u16_ref_ValuePolicy_65a0::Get::<vector_u16>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ae80(this: *mut Self) -> *const MatcherBase_VTable<*const vector_u16, vector_u16> {
        MatcherBase_vector_u16_ref_GetVTable_ae80_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_18d7(this: *mut Self, m: *mut *const MatcherInterface<*const vector_u16>) {
        (*this).vtable_ = Self::GetVTable_ae80(this);
        MatcherBase_vector_u16_ref_ValuePolicy_65a0::Init::<vector_u16>(this, *m);
    }
}

impl MatcherBase<*const u8, u8> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_74dfe(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_8ac3c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_f337c() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const u8, u8>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const u8>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u8_void(this: *mut Self, m: *mut EqMatcher<u8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u8, u8>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const u8>);
        // NOLINT
        Self::Init_EqMatcher_u8(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u8_ref_ref_b2137(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u8_ref_ref_11e6d(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u8, u8>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_63b46(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u8_1_plain(
        p0: *const Self,
        p1: *const u8,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_5e5dd(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_u8_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u8>::internal_DescribeNegationTo_ostream_ptr_const_7f745(
                MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1::Get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        } else {
            ComparisonBase::<u8>::internal_DescribeTo_ostream_ptr_const_c804f(
                MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1::Get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_u8_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_de72(&mut make_tuple_e25b(m, MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1::Get::<u8>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_u8_1(this: *mut Self) -> *const MatcherBase_VTable<*const u8, u8> {
        MatcherBase_u8_ref_GetVTable_ValuePolicy_EqMatcher_u8_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_u8(this: *mut Self, m: *mut EqMatcher<u8>) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_u8_1(this);
        MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1::Init::<u8>(this, *m);
    }
}

impl MatcherBase<*const u32, u32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_88ca2(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_82a71(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_686f9() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const u32, u32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_276_50575(
        this: *mut Self,
        m: *mut EqMatcher<u32>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u32, u32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const u32>);
        // NOLINT
        Self::internal_Init_EqMatcher_u32_EqMatcher_u32_ref_439_8b0dd(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u32_ref_ref_eca73(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u32_ref_ref_fa2b1(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u32, u32>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_c3bb9(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain_MatcherBase_u32_ref_ref(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_u32_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_u32_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<u32>::internal_DescribeNegationTo_ostream_ptr_const_6b120(
                MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::internal_DescribeTo_ostream_ptr_const_c0012(
                MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_u32_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_3d94(&mut make_tuple_ad43(m, MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_47d3c(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const u32, u32> {
        MatcherBase_u32_ref_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_u32_EqMatcher_u32_ref_439_8b0dd(this: *mut Self, m: *mut EqMatcher<u32>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_47d3c(this);
        MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1::Init::<u32>(this, *m);
    }
}

impl MatcherBase_u32_array_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_163dc(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_cab9f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_u32_array_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const [u32; 4]>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_u32_array_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_u32_array_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const [u32; 4]>);
        Self::Init_daca(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_43103(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_u32_array_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_bfa9(
        m: *const Self,
        value: *const [u32; 4],
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_u32_array_ref_ValuePolicy_36c0::Get::<[u32; 4]>(m);
        ElementsAreMatcherImpl_u32_array_ref::MatchAndExplain_u32_array_ref(
            this_1 as *const ElementsAreMatcherImpl_u32_array_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_7944(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_u32_array_ref_ValuePolicy_36c0::Get::<[u32; 4]>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_u32_array_ref_ValuePolicy_36c0::Get::<[u32; 4]>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_u32_array_ref::internal_DescribeTo_ostream_ptr_const_26f43(
                this_2 as *const ElementsAreMatcherImpl_u32_array_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_3e4e(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_2b5f(&mut make_tuple_a756(m, MatcherBase_u32_array_ref_ValuePolicy_36c0::Get::<[u32; 4]>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_a73d(this: *mut Self) -> *const MatcherBase_u32_array_ref_VTable {
        MatcherBase_u32_array_ref_GetVTable_a73d_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_daca(this: *mut Self, m: *mut *const MatcherInterface<*const [u32; 4]>) {
        (*this).vtable_ = Self::GetVTable_a73d(this);
        MatcherBase_u32_array_ref_ValuePolicy_36c0::Init::<[u32; 4]>(this, *m);
    }
}

impl MatcherBase<*const usize, usize> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_e60c7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_60107(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u32_ref_void(this: *mut Self, m: *const EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_usize_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const usize, usize>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const usize>);
        // NOLINT
        Self::Init_EqMatcher_u32_ref(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_7378e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_usize_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1(
        m: *const Self,
        value: usize,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<u32>::internal_MatchAndExplain_usize_usize_ref_ostream_ptr_const_698_3915e(
            MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1::Get::<usize>(m) as *const ComparisonBase<u32>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain_MatcherBase_usize_ref_ref(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_usize_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<u32>::internal_DescribeNegationTo_ostream_ptr_const_6b120(
                MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1::Get::<usize>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::internal_DescribeTo_ostream_ptr_const_c0012(
                MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1::Get::<usize>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_usize_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_b685(&mut make_tuple_2b89(m, MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1::Get::<usize>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_21f55(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const usize, usize> {
        MatcherBase_usize_ref_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_u32_ref(this: *mut Self, m: *const EqMatcher<u32>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_21f55(this);
        MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1::Init::<usize>(this, *m);
    }
}

impl MatcherBase<*const u16, u16> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f18c9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_8c04e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_8fe6f() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const u16, u16>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const u16>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u16_void(this: *mut Self, m: *mut EqMatcher<u16>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u16, u16>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const u16>);
        // NOLINT
        Self::Init_EqMatcher_u16(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_u16_ref_ref(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const u16, u16>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_fced3(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u16_1(
        m: *const Self,
        value: u16,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<u16>::MatchAndExplain_u16(
            MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1::Get::<u16>(m) as *const ComparisonBase<u16>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u16_1_plain(
        p0: *const Self,
        p1: *const u16,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_u16_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_u16_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u16>::internal_DescribeNegationTo_ostream_ptr_const_ee351(
                MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1::Get::<u16>(m) as *const ComparisonBase<u16>,
                os,
            );
        } else {
            ComparisonBase::<u16>::internal_DescribeTo_ostream_ptr_const_2a498(
                MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1::Get::<u16>(m) as *const ComparisonBase<u16>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_u16_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_e201(&mut make_tuple_5ab6(m, MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1::Get::<u16>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_u16_1(this: *mut Self) -> *const MatcherBase_VTable<*const u16, u16> {
        MatcherBase_u16_ref_GetVTable_ValuePolicy_EqMatcher_u16_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_u16(this: *mut Self, m: *mut EqMatcher<u16>) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_u16_1(this);
        MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1::Init::<u16>(this, *m);
    }
}

impl MatcherBase_Local_Value_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_a74fd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_34566(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Local_Value_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const Local<Value>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Local_Value_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const Local<Value>>);
        Self::Init_50ef(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_b48d2(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_a1aa(
        m: *const Self,
        value: *const Local<Value>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Local_Value_ref_ValuePolicy_c088::Get::<Local<Value>>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const Local<Value>>)).MatchAndExplain)(
            this_1, value, listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_5e6c(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Local_Value_ref_ValuePolicy_c088::Get::<Local<Value>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Local_Value_ref_ValuePolicy_c088::Get::<Local<Value>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_480b(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_1ac4(&mut make_tuple_b8e5(m, MatcherBase_Local_Value_ref_ValuePolicy_c088::Get::<Local<Value>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_a17a(this: *mut Self) -> *const MatcherBase_Local_Value_ref_VTable {
        MatcherBase_Local_Value_ref_GetVTable_a17a_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_50ef(this: *mut Self, m: *mut *const MatcherInterface<*const Local<Value>>) {
        (*this).vtable_ = Self::GetVTable_a17a(this);
        MatcherBase_Local_Value_ref_ValuePolicy_c088::Init::<Local<Value>>(this, *m);
    }
}

impl MatcherBase<*const SourceLocation, SourceLocation> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0d24f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_392c9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_58456(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const SourceLocation, SourceLocation>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const SourceLocation>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_7aa0d(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_SourceLocation_ref_ref_76d40(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_SourceLocation_ref_ref_85ad1(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const SourceLocation, SourceLocation>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_04c4e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref(
        m: *const Self,
        value: *const SourceLocation,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const SourceLocation, AnythingMatcher>::Get::<SourceLocation>(m))
            .MatchAndExplain::<*const SourceLocation>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const SourceLocation, AnythingMatcher>::Get::<SourceLocation>(
                m,
            ))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const SourceLocation, AnythingMatcher>::Get::<SourceLocation>(
                m,
            ))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_719d(&mut make_tuple_9ab1(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const SourceLocation, AnythingMatcher>::Get::<SourceLocation>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2c3ca(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const SourceLocation, SourceLocation> {
        MatcherBase_SourceLocation_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_7aa0d(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2c3ca(this);
        internal_MatcherBase_ValuePolicy_60423::<*const SourceLocation, AnythingMatcher>::Init_AnythingMatcher::<
            SourceLocation,
        >(this, *m);
    }
}

impl MatcherBase_Vector_const_i32_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_27275(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b8e97(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Vector_const_i32_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const base_Vector_d161b<i32>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Vector_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Vector_const_i32_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const base_Vector_d161b<i32>>);
        Self::Init_5d0b(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_b4ba6(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Vector_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_522c(
        m: *const Self,
        value: *const base_Vector_d161b<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7::Get::<base_Vector_d161b<i32>>(m);
        ElementsAreMatcherImpl_Vector_const_i32_ref::MatchAndExplain_Vector_const_i32_ref(
            this_1 as *const ElementsAreMatcherImpl_Vector_const_i32_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_6dcd(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7::Get::<base_Vector_d161b<i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7::Get::<base_Vector_d161b<i32>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_Vector_const_i32_ref::internal_DescribeTo_ostream_ptr_const_bfff0(
                this_2 as *const ElementsAreMatcherImpl_Vector_const_i32_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_59c3(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_e214(&mut make_tuple_17a4(
            m,
            MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7::Get::<base_Vector_d161b<i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_c4e8(this: *mut Self) -> *const MatcherBase_Vector_const_i32_ref_VTable {
        MatcherBase_Vector_const_i32_ref_GetVTable_c4e8_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_5d0b(this: *mut Self, m: *mut *const MatcherInterface<*const base_Vector_d161b<i32>>) {
        (*this).vtable_ = Self::GetVTable_c4e8(this);
        MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7::Init::<base_Vector_d161b<i32>>(this, *m);
    }
}

impl MatcherBase_Vector_i32_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_9ed82(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_f6a25(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Vector_i32_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const base_Vector_02473<i32>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Vector_i32_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const base_Vector_02473<i32>>);
        Self::Init_6bdb(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_1f5f3(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_0e6b(
        m: *const Self,
        value: *const base_Vector_02473<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Vector_i32_ref_ValuePolicy_35c7::Get::<base_Vector_02473<i32>>(m);
        ElementsAreMatcherImpl_Vector_i32_ref::MatchAndExplain_Vector_i32_ref(
            this_1 as *const ElementsAreMatcherImpl_Vector_i32_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_74ce(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Vector_i32_ref_ValuePolicy_35c7::Get::<base_Vector_02473<i32>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Vector_i32_ref_ValuePolicy_35c7::Get::<base_Vector_02473<i32>>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_Vector_i32_ref::internal_DescribeTo_ostream_ptr_const_aa17c(
                this_2 as *const ElementsAreMatcherImpl_Vector_i32_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_62b1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_b3b0(&mut make_tuple_fc07(
            m,
            MatcherBase_Vector_i32_ref_ValuePolicy_35c7::Get::<base_Vector_02473<i32>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_3d9d(this: *mut Self) -> *const MatcherBase_Vector_i32_ref_VTable {
        MatcherBase_Vector_i32_ref_GetVTable_3d9d_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_6bdb(this: *mut Self, m: *mut *const MatcherInterface<*const base_Vector_02473<i32>>) {
        (*this).vtable_ = Self::GetVTable_3d9d(this);
        MatcherBase_Vector_i32_ref_ValuePolicy_35c7::Init::<base_Vector_02473<i32>>(this, *m);
    }
}

impl MatcherBase_TNode_Context_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_32b97(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_3a9f5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_Context_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Context>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_Context_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_Context_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<Context>>);
        Self::Init_f8f8(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_82387(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_Context_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_0a4c(
        m: *const Self,
        value: *const TNode<Context>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_Context_ref_ValuePolicy_710f::Get::<TNode<Context>>(m);
        MatcherCastImpl_a6ab_Impl::MatchAndExplain_TNode_Context_ref(
            this_1 as *const MatcherCastImpl_a6ab_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_26b4(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_Context_ref_ValuePolicy_710f::Get::<TNode<Context>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_Context_ref_ValuePolicy_710f::Get::<TNode<Context>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_a6ab_Impl::internal_DescribeTo_ostream_ptr_const_a6364(
                this_2 as *const MatcherCastImpl_a6ab_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_88e9(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_7ce5(&mut make_tuple_ee5e(m, MatcherBase_TNode_Context_ref_ValuePolicy_710f::Get::<TNode<Context>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_5784(this: *mut Self) -> *const MatcherBase_TNode_Context_ref_VTable {
        MatcherBase_TNode_Context_ref_GetVTable_5784_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_f8f8(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<Context>>) {
        (*this).vtable_ = Self::GetVTable_5784(this);
        MatcherBase_TNode_Context_ref_ValuePolicy_710f::Init::<TNode<Context>>(this, *m);
    }
}

impl MatcherBase_TNode_Int32T_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_be43c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_520ed(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_Int32T_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Int32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_Int32T_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_Int32T_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<Int32T>>);
        Self::Init_993a(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_87df2(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_Int32T_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_b429(
        m: *const Self,
        value: *const TNode<Int32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada::Get::<TNode<Int32T>>(m);
        MatcherCastImpl_TNode_Int32T_ref_3515_Impl::MatchAndExplain_TNode_Int32T_ref(
            this_1 as *const MatcherCastImpl_TNode_Int32T_ref_3515_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_7a36(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada::Get::<TNode<Int32T>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada::Get::<TNode<Int32T>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_TNode_Int32T_ref_3515_Impl::internal_DescribeTo_ostream_ptr_const_1fa0b(
                this_2 as *const MatcherCastImpl_TNode_Int32T_ref_3515_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_d09a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_8a23(&mut make_tuple_3242(m, MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada::Get::<TNode<Int32T>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_3f20(this: *mut Self) -> *const MatcherBase_TNode_Int32T_ref_VTable {
        MatcherBase_TNode_Int32T_ref_GetVTable_3f20_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_993a(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<Int32T>>) {
        (*this).vtable_ = Self::GetVTable_3f20(this);
        MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada::Init::<TNode<Int32T>>(this, *m);
    }
}

impl MatcherBase_TNode_IntPtrT_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_e8ce2(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_71ff7(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_IntPtrT_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<IntPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_IntPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_IntPtrT_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<IntPtrT>>);
        Self::Init_f346(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_e73d5(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_IntPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_a853(
        m: *const Self,
        value: *const TNode<IntPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826::Get::<TNode<IntPtrT>>(m);
        MatcherCastImpl_f366_Impl::MatchAndExplain_TNode_IntPtrT_ref(
            this_1 as *const MatcherCastImpl_f366_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_2fbe(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826::Get::<TNode<IntPtrT>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826::Get::<TNode<IntPtrT>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_f366_Impl::internal_DescribeTo_ostream_ptr_const_56eff(
                this_2 as *const MatcherCastImpl_f366_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_23d8(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_a563(&mut make_tuple_100d(m, MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826::Get::<TNode<IntPtrT>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_e646(this: *mut Self) -> *const MatcherBase_TNode_IntPtrT_ref_VTable {
        MatcherBase_TNode_IntPtrT_ref_GetVTable_e646_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_f346(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<IntPtrT>>) {
        (*this).vtable_ = Self::GetVTable_e646(this);
        MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826::Init::<TNode<IntPtrT>>(this, *m);
    }
}

impl MatcherBase_TNode_Object_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_7145e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b0059(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_Object_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Object>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_Object_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_Object_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<Object>>);
        Self::Init_7a13(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_df420(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_Object_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_20fb(
        m: *const Self,
        value: *const TNode<Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_Object_ref_ValuePolicy_2ff1::Get::<TNode<Object>>(m);
        MatcherCastImpl_TNode_Object_ref_239f_Impl::MatchAndExplain_TNode_Object_ref(
            this_1 as *const MatcherCastImpl_TNode_Object_ref_239f_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_1b13(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_Object_ref_ValuePolicy_2ff1::Get::<TNode<Object>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_Object_ref_ValuePolicy_2ff1::Get::<TNode<Object>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_TNode_Object_ref_239f_Impl::internal_DescribeTo_ostream_ptr_const_52776(
                this_2 as *const MatcherCastImpl_TNode_Object_ref_239f_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_7d7e(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_c3e9(&mut make_tuple_272e(m, MatcherBase_TNode_Object_ref_ValuePolicy_2ff1::Get::<TNode<Object>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_167f(this: *mut Self) -> *const MatcherBase_TNode_Object_ref_VTable {
        MatcherBase_TNode_Object_ref_GetVTable_167f_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_7a13(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<Object>>) {
        (*this).vtable_ = Self::GetVTable_167f(this);
        MatcherBase_TNode_Object_ref_ValuePolicy_2ff1::Init::<TNode<Object>>(this, *m);
    }
}

impl MatcherBase_TNode_Smi_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_3c2f1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_c754e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_Smi_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Smi>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_Smi_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_Smi_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<Smi>>);
        Self::Init_abd4(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_97bfe(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_Smi_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_b548(
        m: *const Self,
        value: *const TNode<Smi>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_Smi_ref_ValuePolicy_adb2::Get::<TNode<Smi>>(m);
        MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl::MatchAndExplain_TNode_Smi_ref(
            this_1 as *const MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_350a(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_TNode_Smi_ref_ValuePolicy_adb2::Get::<TNode<Smi>>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_TNode_Smi_ref_ValuePolicy_adb2::Get::<TNode<Smi>>(m) as *const MatcherDescriberInterface;
            MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl::internal_DescribeTo_ostream_ptr_const_a2304(
                this_2 as *const MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_4058(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_2563(&mut make_tuple_c9bc(m, MatcherBase_TNode_Smi_ref_ValuePolicy_adb2::Get::<TNode<Smi>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_d4f0(this: *mut Self) -> *const MatcherBase_TNode_Smi_ref_VTable {
        MatcherBase_TNode_Smi_ref_GetVTable_d4f0_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_abd4(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<Smi>>) {
        (*this).vtable_ = Self::GetVTable_d4f0(this);
        MatcherBase_TNode_Smi_ref_ValuePolicy_adb2::Init::<TNode<Smi>>(this, *m);
    }
}

impl MatcherBase_TNode_Uint32T_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f8642(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_57b38(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_Uint32T_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Uint32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_Uint32T_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_Uint32T_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<Uint32T>>);
        Self::Init_8db9(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_1d527(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_Uint32T_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_c174(
        m: *const Self,
        value: *const TNode<Uint32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678::Get::<TNode<Uint32T>>(m);
        MatcherCastImpl_5c36_Impl::MatchAndExplain_TNode_Uint32T_ref(
            this_1 as *const MatcherCastImpl_5c36_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_de74(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678::Get::<TNode<Uint32T>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678::Get::<TNode<Uint32T>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_5c36_Impl::internal_DescribeTo_ostream_ptr_const_3af0d(
                this_2 as *const MatcherCastImpl_5c36_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_22b4(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_3da8(&mut make_tuple_1097(m, MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678::Get::<TNode<Uint32T>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_fb7c(this: *mut Self) -> *const MatcherBase_TNode_Uint32T_ref_VTable {
        MatcherBase_TNode_Uint32T_ref_GetVTable_fb7c_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_8db9(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<Uint32T>>) {
        (*this).vtable_ = Self::GetVTable_fb7c(this);
        MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678::Init::<TNode<Uint32T>>(this, *m);
    }
}

impl MatcherBase_TNode_UintPtrT_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_94b7d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_60580(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_TNode_UintPtrT_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<UintPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_TNode_UintPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_TNode_UintPtrT_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const TNode<UintPtrT>>);
        Self::Init_188e(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_36ea3(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_TNode_UintPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_daeb(
        m: *const Self,
        value: *const TNode<UintPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60::Get::<TNode<UintPtrT>>(m);
        MatcherCastImpl_5863_Impl::MatchAndExplain_TNode_UintPtrT_ref(
            this_1 as *const MatcherCastImpl_5863_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_9865(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60::Get::<TNode<UintPtrT>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60::Get::<TNode<UintPtrT>>(m)
                as *const MatcherDescriberInterface;
            MatcherCastImpl_5863_Impl::internal_DescribeTo_ostream_ptr_const_d5bb8(
                this_2 as *const MatcherCastImpl_5863_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_be6a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_af20(&mut make_tuple_1f43(m, MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60::Get::<TNode<UintPtrT>>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_faea(this: *mut Self) -> *const MatcherBase_TNode_UintPtrT_ref_VTable {
        MatcherBase_TNode_UintPtrT_ref_GetVTable_faea_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_188e(this: *mut Self, m: *mut *const MatcherInterface<*const TNode<UintPtrT>>) {
        (*this).vtable_ = Self::GetVTable_faea(this);
        MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60::Init::<TNode<UintPtrT>>(this, *m);
    }
}

impl MatcherBase_ZoneVector_BasicBlock_ptr_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_9ea70(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_9d7d9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_ZoneVector_BasicBlock_ptr_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const ZoneVector<*mut BasicBlock>>);
        Self::Init_b506(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_6492c(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_3f35(
        m: *const Self,
        value: *const ZoneVector<*mut BasicBlock>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d::Get::<ZoneVector<*mut BasicBlock>>(m);
        ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref::MatchAndExplain_ZoneVector_BasicBlock_ptr_ref(
            this_1 as *const ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_5af9(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d::Get::<ZoneVector<*mut BasicBlock>>(m)
                    as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d::Get::<ZoneVector<*mut BasicBlock>>(m)
                    as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref::internal_DescribeTo_ostream_ptr_const_0f97b(
                this_2 as *const ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_689e(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_4c49(&mut make_tuple_b4b2(
            m,
            MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d::Get::<ZoneVector<*mut BasicBlock>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_e9dd(this: *mut Self) -> *const MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable {
        MatcherBase_ZoneVector_BasicBlock_ptr_ref_GetVTable_e9dd_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_b506(this: *mut Self, m: *mut *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>) {
        (*this).vtable_ = Self::GetVTable_e9dd(this);
        MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d::Init::<ZoneVector<*mut BasicBlock>>(this, *m);
    }
}

impl MatcherBase_ZoneVector_Node_ptr_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_47377(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_aec7d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_ZoneVector_Node_ptr_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const ZoneVector<*mut Node>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_ZoneVector_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_ZoneVector_Node_ptr_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const ZoneVector<*mut Node>>);
        Self::Init_e2e5(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_9da69(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ZoneVector_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ff27(
        m: *const Self,
        value: *const ZoneVector<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50::Get::<ZoneVector<*mut Node>>(m);
        ContainsMatcherImpl::<*const ZoneVector<*mut Node>>::MatchAndExplain_ZoneVector_Node_ptr_ref(
            this_1 as *const ContainsMatcherImpl<*const ZoneVector<*mut Node>>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_3f77(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50::Get::<ZoneVector<*mut Node>>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50::Get::<ZoneVector<*mut Node>>(m)
                as *const MatcherDescriberInterface;
            ContainsMatcherImpl::<*const ZoneVector<*mut Node>>::internal_DescribeTo_ostream_ptr_const_b3599(
                this_2 as *const ContainsMatcherImpl<*const ZoneVector<*mut Node>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_189f(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_05e8(&mut make_tuple_2abf(
            m,
            MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50::Get::<ZoneVector<*mut Node>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_6fef(this: *mut Self) -> *const MatcherBase_ZoneVector_Node_ptr_ref_VTable {
        MatcherBase_ZoneVector_Node_ptr_ref_GetVTable_6fef_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_e2e5(this: *mut Self, m: *mut *const MatcherInterface<*const ZoneVector<*mut Node>>) {
        (*this).vtable_ = Self::GetVTable_6fef(this);
        MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50::Init::<ZoneVector<*mut Node>>(this, *m);
    }
}

impl MatcherBase<*const BasicBlock, BasicBlock> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2d697(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_53586(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_BasicBlock_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_BasicBlock_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const BasicBlock, BasicBlock>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const BasicBlock>);
        Self::Init_7d9b(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_82c27(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_BasicBlock_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_7bed(
        m: *const Self,
        value: *const BasicBlock,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_BasicBlock_ref_ValuePolicy_3cca::Get::<BasicBlock>(m);
        ElementsAreMatcherImpl_BasicBlock_ref::MatchAndExplain_BasicBlock_ref(
            this_1 as *const ElementsAreMatcherImpl_BasicBlock_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_89df(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_BasicBlock_ref_ValuePolicy_3cca::Get::<BasicBlock>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_BasicBlock_ref_ValuePolicy_3cca::Get::<BasicBlock>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_BasicBlock_ref::internal_DescribeTo_ostream_ptr_const_f9685(
                this_2 as *const ElementsAreMatcherImpl_BasicBlock_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_3579(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_4dc4(&mut make_tuple_2a75(m, MatcherBase_BasicBlock_ref_ValuePolicy_3cca::Get::<BasicBlock>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_87b6(this: *mut Self) -> *const MatcherBase_VTable<*const BasicBlock, BasicBlock> {
        MatcherBase_BasicBlock_ref_GetVTable_87b6_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_7d9b(this: *mut Self, m: *mut *const MatcherInterface<*const BasicBlock>) {
        (*this).vtable_ = Self::GetVTable_87b6(this);
        MatcherBase_BasicBlock_ref_ValuePolicy_3cca::Init::<BasicBlock>(this, *m);
    }
}

impl MatcherBase<*const CallDescriptor, *const CallDescriptor> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_a1041(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_da5ad(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_f0ab4(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const CallDescriptor, *const CallDescriptor>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const CallDescriptor>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_d17e9(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_const_CallDescriptor_ptr_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_c913a(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref(
        m: *const Self,
        value: *const *const CallDescriptor,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*const CallDescriptor, AnythingMatcher>::Get::<*const CallDescriptor>(m)).MatchAndExplain::<*const *const CallDescriptor>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*const CallDescriptor, AnythingMatcher>::Get::<
                *const CallDescriptor,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*const CallDescriptor, AnythingMatcher>::Get::<
                *const CallDescriptor,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_e1f1(&mut make_tuple_8215(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*const CallDescriptor, AnythingMatcher>::Get::<
                *const CallDescriptor,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2016e(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const CallDescriptor, *const CallDescriptor> {
        MatcherBase_const_CallDescriptor_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_d17e9(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_2016e(this);
        internal_MatcherBase_ValuePolicy_60423::<*const CallDescriptor, AnythingMatcher>::Init_AnythingMatcher::<
            *const CallDescriptor,
        >(this, *m);
    }
}

impl MatcherBase<*const Node_Inputs, Node_Inputs> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_fbe88(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_998b1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Inputs_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const Node_Inputs>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Inputs_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const Node_Inputs, Node_Inputs>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const Node_Inputs>);
        Self::Init_7d76(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_643c6(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Inputs_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_7a22(
        m: *const Self,
        value: *const Node_Inputs,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Inputs_ref_ValuePolicy_d4d2::Get::<Node_Inputs>(m);
        ElementsAreMatcherImpl_Inputs_ref::MatchAndExplain_Inputs_ref(
            this_1 as *const ElementsAreMatcherImpl_Inputs_ref,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_fe3c(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_Inputs_ref_ValuePolicy_d4d2::Get::<Node_Inputs>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_Inputs_ref_ValuePolicy_d4d2::Get::<Node_Inputs>(m) as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl_Inputs_ref::internal_DescribeTo_ostream_ptr_const_ce3fe(
                this_2 as *const ElementsAreMatcherImpl_Inputs_ref,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_980a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_2eaa(&mut make_tuple_3140(m, MatcherBase_Inputs_ref_ValuePolicy_d4d2::Get::<Node_Inputs>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_86bd(this: *mut Self) -> *const MatcherBase_VTable<*const Node_Inputs, Node_Inputs> {
        MatcherBase_Inputs_ref_GetVTable_86bd_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_7d76(this: *mut Self, m: *mut *const MatcherInterface<*const Node_Inputs>) {
        (*this).vtable_ = Self::GetVTable_86bd(this);
        MatcherBase_Inputs_ref_ValuePolicy_d4d2::Init::<Node_Inputs>(this, *m);
    }
}

impl MatcherBase<*const Node_Uses, Node_Uses> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2795d(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_550b8(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Uses_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const Node_Uses>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Uses_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const Node_Uses, Node_Uses>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const Node_Uses>);
        Self::Init_2843(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_efa7e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Uses_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_0786(
        m: *const Self,
        value: *const Node_Uses,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Uses_ref_ValuePolicy_80fd::Get::<Node_Uses>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const Node_Uses>)).MatchAndExplain)(
            this_1, value, listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_08c7(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Uses_ref_ValuePolicy_80fd::Get::<Node_Uses>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Uses_ref_ValuePolicy_80fd::Get::<Node_Uses>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ce0d(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_055c(&mut make_tuple_1d1f(m, MatcherBase_Uses_ref_ValuePolicy_80fd::Get::<Node_Uses>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_40b4(this: *mut Self) -> *const MatcherBase_VTable<*const Node_Uses, Node_Uses> {
        MatcherBase_Uses_ref_GetVTable_40b4_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_2843(this: *mut Self, m: *mut *const MatcherInterface<*const Node_Uses>) {
        (*this).vtable_ = Self::GetVTable_40b4(this);
        MatcherBase_Uses_ref_ValuePolicy_80fd::Init::<Node_Uses>(this, *m);
    }
}

impl MatcherBase<*const BitMask_u32_16, BitMask_u32_16> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_fd60a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_df23f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_BitMask_u32_16_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const BitMask_u32_16>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_BitMask_u32_16_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const BitMask_u32_16, BitMask_u32_16>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const BitMask_u32_16>);
        Self::Init_8f53(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_cc040(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_BitMask_u32_16_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_a1ae(
        m: *const Self,
        value: *const BitMask_u32_16,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5::Get::<BitMask_u32_16>(m);
        ElementsAreMatcherImpl::<*const BitMask_u32_16, Matcher_i32_ref>::MatchAndExplain_BitMask_u32_16_ref(
            this_1 as *const ElementsAreMatcherImpl<*const BitMask_u32_16, Matcher_i32_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_4fed(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5::Get::<BitMask_u32_16>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5::Get::<BitMask_u32_16>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl::<*const BitMask_u32_16, Matcher_i32_ref>::internal_DescribeTo_ostream_ptr_const_8b958(this_2 as *const ElementsAreMatcherImpl<*const BitMask_u32_16, Matcher_i32_ref>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_7ffd(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_fcdb(&mut make_tuple_bfeb(m, MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5::Get::<BitMask_u32_16>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_1108(this: *mut Self) -> *const MatcherBase_VTable<*const BitMask_u32_16, BitMask_u32_16> {
        MatcherBase_BitMask_u32_16_ref_GetVTable_1108_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_8f53(this: *mut Self, m: *mut *const MatcherInterface<*const BitMask_u32_16>) {
        (*this).vtable_ = Self::GetVTable_1108(this);
        MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5::Init::<BitMask_u32_16>(this, *m);
    }
}

impl MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_237f5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_7b1ac(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_BitMask_usize_8_3_ref(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const BitMask_usize_8_3>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_BitMask_usize_8_3_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const BitMask_usize_8_3, BitMask_usize_8_3>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const BitMask_usize_8_3>);
        Self::Init_be64(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_0b3cd(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_BitMask_usize_8_3_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_4dd5(
        m: *const Self,
        value: *const BitMask_usize_8_3,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d::Get::<BitMask_usize_8_3>(m);
        ElementsAreMatcherImpl::<*const BitMask_usize_8_3, Matcher_i32_ref>::MatchAndExplain_BitMask_usize_8_3_ref(
            this_1 as *const ElementsAreMatcherImpl<*const BitMask_usize_8_3, Matcher_i32_ref>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_522b(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d::Get::<BitMask_usize_8_3>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d::Get::<BitMask_usize_8_3>(m)
                as *const MatcherDescriberInterface;
            ElementsAreMatcherImpl::<*const BitMask_usize_8_3, Matcher_i32_ref>::internal_DescribeTo_ostream_ptr_const_564af(this_2 as *const ElementsAreMatcherImpl<*const BitMask_usize_8_3, Matcher_i32_ref>, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_b2d1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_cb00(&mut make_tuple_8c62(
            m,
            MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d::Get::<BitMask_usize_8_3>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_435e(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const BitMask_usize_8_3, BitMask_usize_8_3> {
        MatcherBase_BitMask_usize_8_3_ref_GetVTable_435e_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_be64(this: *mut Self, m: *mut *const MatcherInterface<*const BitMask_usize_8_3>) {
        (*this).vtable_ = Self::GetVTable_435e(this);
        MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d::Init::<BitMask_usize_8_3>(this, *m);
    }
}

impl MatcherBase<*const Status, Status> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_9a5d5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_db2fd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Status_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Status_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const Status, Status>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const Status>);
        Self::Init_10ae(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_dtor_66541(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Status_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ace8(
        m: *const Self,
        value: *const Status,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Status_ref_ValuePolicy_6bab::Get::<Status>(m);
        MatcherCastImpl_Status_ref_Matcher_Status_Impl::MatchAndExplain(
            this_1 as *const MatcherCastImpl_Status_ref_Matcher_Status_Impl,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_2147(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Status_ref_ValuePolicy_6bab::Get::<Status>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Status_ref_ValuePolicy_6bab::Get::<Status>(m) as *const MatcherDescriberInterface;
            MatcherCastImpl_Status_ref_Matcher_Status_Impl::internal_DescribeTo_ostream_ptr_const_3cef7(
                this_2 as *const MatcherCastImpl_Status_ref_Matcher_Status_Impl,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_5c0a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_89e5(&mut make_tuple_7518(m, MatcherBase_Status_ref_ValuePolicy_6bab::Get::<Status>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_3048(this: *mut Self) -> *const MatcherBase_VTable<*const Status, Status> {
        MatcherBase_Status_ref_GetVTable_3048_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_10ae(this: *mut Self, m: *mut *const MatcherInterface<*const Status>) {
        (*this).vtable_ = Self::GetVTable_3048(this);
        MatcherBase_Status_ref_ValuePolicy_6bab::Init::<Status>(this, *m);
    }
}

impl MatcherBase<i32, i32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_c46a2(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_a6d1b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_617ab(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_709b3(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_c1614() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<i32, i32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_i32_void_EqMatcher_i32_ref_276_add06(
        this: *mut Self,
        m: *mut EqMatcher<i32>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<i32, i32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<i32>);
        // NOLINT
        Self::internal_Init_EqMatcher_i32_EqMatcher_i32_ref_439_170fc(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_EmbedderStackState_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_EmbedderStackState_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_MatcherBase_i32_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_i32_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2a840(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_EmbedderStackState_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn internal_dtor_c1061(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_i32_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_i32_1_plain(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_91967(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_i32_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<i32>::internal_DescribeNegationTo_ostream_ptr_const_c688f(
                MatcherBase_i32_ValuePolicy_EqMatcher_i32_1::Get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        } else {
            ComparisonBase::<i32>::internal_DescribeTo_ostream_ptr_const_60b28(
                MatcherBase_i32_ValuePolicy_EqMatcher_i32_1::Get::<i32>(m) as *const ComparisonBase<i32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_i32_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_7d8f(&mut make_tuple_b9e8(m, MatcherBase_i32_ValuePolicy_EqMatcher_i32_1::Get::<i32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_i32_1_367_2768b(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<i32, i32> {
        MatcherBase_i32_GetVTable_ValuePolicy_EqMatcher_i32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_i32_EqMatcher_i32_ref_439_170fc(this: *mut Self, m: *mut EqMatcher<i32>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_i32_1_367_2768b(this);
        MatcherBase_i32_ValuePolicy_EqMatcher_i32_1::Init::<i32>(this, *m);
    }
}

impl MatcherBase<GCConfig, GCConfig> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8c4ed(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_9591a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_GCConfig_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const GCConfig>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<GCConfig, GCConfig>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<GCConfig>);
        Self::Init_32c7(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_693e5(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<GCConfig, GCConfig>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<GCConfig>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f3396(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_GCConfig_ref_fc3b7(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_GCConfig_ref_45af2(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<GCConfig, GCConfig>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_842ce(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref(
        m: *const Self,
        value: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<GCConfig, AnythingMatcher>::Get::<GCConfig>(m))
            .MatchAndExplain::<*const GCConfig>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_f0ba(
        m: *const Self,
        value: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_GCConfig_ValuePolicy_6bc2::Get::<GCConfig>(m);
        PolymorphicMatcher_MonomorphicImpl::<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>::MatchAndExplain_GCConfig_ref(this_1 as *const PolymorphicMatcher_MonomorphicImpl<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>, value, listener)
    }

    #[inline]
    pub unsafe fn DescribeImpl_2fdd(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_GCConfig_ValuePolicy_6bc2::Get::<GCConfig>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_GCConfig_ValuePolicy_6bc2::Get::<GCConfig>(m) as *const MatcherDescriberInterface;
            PolymorphicMatcher_MonomorphicImpl::<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>::testing_DescribeTo_ostream_ptr_const_22c1e(this_2 as *const PolymorphicMatcher_MonomorphicImpl<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<GCConfig, AnythingMatcher>::Get::<GCConfig>(m))
                .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<GCConfig, AnythingMatcher>::Get::<GCConfig>(m)).DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_f7a6(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_df71(&mut make_tuple_55b3(m, MatcherBase_GCConfig_ValuePolicy_6bc2::Get::<GCConfig>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_df95(&mut make_tuple_fd10(
            m,
            internal_MatcherBase_ValuePolicy_60423::<GCConfig, AnythingMatcher>::Get::<GCConfig>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_7fd3(this: *mut Self) -> *const MatcherBase_VTable<GCConfig, GCConfig> {
        MatcherBase_GCConfig_GetVTable_7fd3_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_3ea48(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<GCConfig, GCConfig> {
        MatcherBase_GCConfig_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_32c7(this: *mut Self, m: *mut *const MatcherInterface<*const GCConfig>) {
        (*this).vtable_ = Self::GetVTable_7fd3(this);
        MatcherBase_GCConfig_ValuePolicy_6bc2::Init::<GCConfig>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_f3396(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_3ea48(this);
        internal_MatcherBase_ValuePolicy_60423::<GCConfig, AnythingMatcher>::Init_AnythingMatcher::<GCConfig>(this, *m);
    }
}

impl MatcherBase<f64, f64> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_e98bfb8c1ac2199f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_c2ee5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_1b263() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<f64, f64>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_f64_ref_MatcherInterface_f64_ref_ptr_269_89a03(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const f64>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<f64, f64>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<f64>);
        Self::internal_Init_MatcherInterface_f64_ref_ptr_ref_MatcherInterface_f64_ref_ptr_ref_439_cc96c(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn ctor_f64(this: *mut Self, mut impl_: *const MatcherInterface<f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<f64, f64>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<f64>);
        Self::Init_MatcherInterface_f64_ptr_ref(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_276_e2dd6(
        this: *mut Self,
        m: *mut EqMatcher<f64>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<f64, f64>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<f64>);
        // NOLINT
        Self::internal_Init_EqMatcher_f64_EqMatcher_f64_ref_439_714ce(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_f64_ref_4abb4(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_f64_ref_84386(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<f64, f64>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8dfd0(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_f64_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_f64_1_plain(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_f64_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_2f24(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_f64_ValuePolicy_595d::Get::<f64>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const f64>)).MatchAndExplain)(this_1, value, listener)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ef32(m: *const Self, value: f64, listener: *mut MatchResultListener) -> bool {
        let this_1 = MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1::Get::<f64>(m);
        FloatingEqMatcher_Impl::<f64>::MatchAndExplain(this_1 as *const FloatingEqMatcher_Impl<f64>, value, listener)
    }

    pub unsafe fn MatchAndExplainImpl_ef32_plain(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ef32(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_004b(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_f64_ValuePolicy_595d::Get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_f64_ValuePolicy_595d::Get::<f64>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_f9b5(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1::Get::<f64>(m)
                as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1::Get::<f64>(m)
                as *const MatcherDescriberInterface;
            FloatingEqMatcher_Impl::<f64>::internal_DescribeTo_ostream_ptr_const_6ddcd(
                this_2 as *const FloatingEqMatcher_Impl<f64>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_f64_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<f64>::internal_DescribeNegationTo_ostream_ptr_const_18671(
                MatcherBase_f64_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        } else {
            ComparisonBase::<f64>::internal_DescribeTo_ostream_ptr_const_0dccf(
                MatcherBase_f64_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m) as *const ComparisonBase<f64>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_8d1f(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_1d5b(&mut make_tuple_c51e(m, MatcherBase_f64_ValuePolicy_595d::Get::<f64>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_031a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_7649(&mut make_tuple_9efb(
            m,
            MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1::Get::<f64>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_f64_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_2e2d(&mut make_tuple_9e28(m, MatcherBase_f64_ValuePolicy_EqMatcher_f64_1::Get::<f64>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_eae6(this: *mut Self) -> *const MatcherBase_VTable<f64, f64> {
        MatcherBase_f64_GetVTable_eae6_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_7894(this: *mut Self) -> *const MatcherBase_VTable<f64, f64> {
        MatcherBase_f64_GetVTable_7894_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_f64_1_367_eb9e1(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<f64, f64> {
        MatcherBase_f64_GetVTable_ValuePolicy_EqMatcher_f64_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_MatcherInterface_f64_ref_ptr_ref_MatcherInterface_f64_ref_ptr_ref_439_cc96c(
        this: *mut Self,
        m: *mut *const MatcherInterface<*const f64>,
    ) {
        (*this).vtable_ = Self::GetVTable_eae6(this);
        MatcherBase_f64_ValuePolicy_595d::Init::<f64>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_MatcherInterface_f64_ptr_ref(this: *mut Self, m: *mut *const MatcherInterface<f64>) {
        (*this).vtable_ = Self::GetVTable_7894(this);
        MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1::Init::<f64>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_f64_EqMatcher_f64_ref_439_714ce(this: *mut Self, m: *mut EqMatcher<f64>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_f64_1_367_eb9e1(this);
        MatcherBase_f64_ValuePolicy_EqMatcher_f64_1::Init::<f64>(this, *m);
    }
}

impl MatcherBase<f32, f32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8b0ff(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_1657e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_9a6a0() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<f32, f32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<f32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_f32_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<f32, f32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<f32>);
        Self::Init_MatcherInterface_f32_ref_ptr_ref(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_f32_void(this: *mut Self, m: *mut EqMatcher<f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_f32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<f32, f32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<f32>);
        // NOLINT
        Self::Init_EqMatcher_f32(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_f32_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_f32_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_5580e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_f32_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_f32_1(
        m: *const Self,
        value: f32,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<f32>::MatchAndExplain_f32(
            MatcherBase_f32_ValuePolicy_EqMatcher_f32_1::Get::<f32>(m) as *const ComparisonBase<f32>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_f32_1_plain(
        p0: *const Self,
        p1: *const f32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_f32_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_aed1(
        m: *const Self,
        value: *const f32,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_f32_ValuePolicy_4457::Get::<f32>(m);
        BitEqMatcherP_gmock_Impl::<f32, f32>::MatchAndExplain(
            this_1 as *const BitEqMatcherP_gmock_Impl<f32, f32>,
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_23c8(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_f32_ValuePolicy_4457::Get::<f32>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_f32_ValuePolicy_4457::Get::<f32>(m) as *const MatcherDescriberInterface;
            BitEqMatcherP_gmock_Impl::<f32, f32>::testing_DescribeTo_ostream_ptr_const_63236(
                this_2 as *const BitEqMatcherP_gmock_Impl<f32, f32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_f32_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<f32>::internal_DescribeNegationTo_ostream_ptr_const_d6b50(
                MatcherBase_f32_ValuePolicy_EqMatcher_f32_1::Get::<f32>(m) as *const ComparisonBase<f32>,
                os,
            );
        } else {
            ComparisonBase::<f32>::internal_DescribeTo_ostream_ptr_const_1e852(
                MatcherBase_f32_ValuePolicy_EqMatcher_f32_1::Get::<f32>(m) as *const ComparisonBase<f32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_fb2c(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_d4bc(&mut make_tuple_ea07(m, MatcherBase_f32_ValuePolicy_4457::Get::<f32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_f32_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_9f77(&mut make_tuple_5daa(m, MatcherBase_f32_ValuePolicy_EqMatcher_f32_1::Get::<f32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_2ab8(this: *mut Self) -> *const MatcherBase_VTable<f32, f32> {
        MatcherBase_f32_GetVTable_2ab8_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_f32_1(this: *mut Self) -> *const MatcherBase_VTable<f32, f32> {
        MatcherBase_f32_GetVTable_ValuePolicy_EqMatcher_f32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_MatcherInterface_f32_ref_ptr_ref(this: *mut Self, m: *mut *const MatcherInterface<*const f32>) {
        (*this).vtable_ = Self::GetVTable_2ab8(this);
        MatcherBase_f32_ValuePolicy_4457::Init::<f32>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_f32(this: *mut Self, m: *mut EqMatcher<f32>) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_f32_1(this);
        MatcherBase_f32_ValuePolicy_EqMatcher_f32_1::Init::<f32>(this, *m);
    }
}

impl MatcherBase<isize, isize> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_90c97(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_5080e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_e9766() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<isize, isize>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<isize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_isize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_isize_void(this: *mut Self, m: *mut EqMatcher<isize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<isize, isize>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<isize>);
        // NOLINT
        Self::Init_EqMatcher_isize(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_isize_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_isize_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_11663(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_isize_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_isize_1(
        m: *const Self,
        value: isize,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<isize>::MatchAndExplain_isize(
            MatcherBase_isize_ValuePolicy_EqMatcher_isize_1::Get::<isize>(m) as *const ComparisonBase<isize>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_isize_1_plain(
        p0: *const Self,
        p1: *const isize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_isize_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_isize_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<isize>::internal_DescribeNegationTo_ostream_ptr_const_2ffc6(
                MatcherBase_isize_ValuePolicy_EqMatcher_isize_1::Get::<isize>(m) as *const ComparisonBase<isize>,
                os,
            );
        } else {
            ComparisonBase::<isize>::internal_DescribeTo_ostream_ptr_const_cccaf(
                MatcherBase_isize_ValuePolicy_EqMatcher_isize_1::Get::<isize>(m) as *const ComparisonBase<isize>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_isize_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_a995(&mut make_tuple_52a8(m, MatcherBase_isize_ValuePolicy_EqMatcher_isize_1::Get::<isize>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_isize_1(this: *mut Self) -> *const MatcherBase_VTable<isize, isize> {
        MatcherBase_isize_GetVTable_ValuePolicy_EqMatcher_isize_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_isize(this: *mut Self, m: *mut EqMatcher<isize>) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_isize_1(this);
        MatcherBase_isize_ValuePolicy_EqMatcher_isize_1::Init::<isize>(this, *m);
    }
}

impl MatcherBase<unique_ptr_IdleTask, unique_ptr_IdleTask> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_83221(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_e2c10(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_unique_ptr_IdleTask_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_unique_ptr_IdleTask_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_869e1(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_unique_ptr_IdleTask_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_e020f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_f5307(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_b85a7(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ =
            std::ptr::null::<MatcherBase_VTable<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<__Cr_unique_ptr_Task_abff1>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_01a35(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_unique_ptr_Task_ref_534c5(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_unique_ptr_Task_ref_b5d40(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ =
            std::ptr::null::<MatcherBase_VTable<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_bbd9b(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref(
        m: *const Self,
        value: *const __Cr_unique_ptr_Task_abff1,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<__Cr_unique_ptr_Task_abff1, AnythingMatcher>::Get::<
            __Cr_unique_ptr_Task_abff1,
        >(m))
        .MatchAndExplain::<*const __Cr_unique_ptr_Task_abff1>(value, MatchResultListener::stream(listener))
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<__Cr_unique_ptr_Task_abff1, AnythingMatcher>::Get::<
                __Cr_unique_ptr_Task_abff1,
            >(m))
            .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<__Cr_unique_ptr_Task_abff1, AnythingMatcher>::Get::<
                __Cr_unique_ptr_Task_abff1,
            >(m))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_682a(&mut make_tuple_ab9b(
            m,
            internal_MatcherBase_ValuePolicy_60423::<__Cr_unique_ptr_Task_abff1, AnythingMatcher>::Get::<
                __Cr_unique_ptr_Task_abff1,
            >(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0b799(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
        MatcherBase_unique_ptr_Task_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_01a35(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0b799(this);
        internal_MatcherBase_ValuePolicy_60423::<__Cr_unique_ptr_Task_abff1, AnythingMatcher>::Init_AnythingMatcher::<
            __Cr_unique_ptr_Task_abff1,
        >(this, *m);
    }
}

impl MatcherBase<u32, u32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0badd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_65c30(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_e0ea1() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<u32, u32>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_276_1f559(
        this: *mut Self,
        m: *mut EqMatcher<u32>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<u32, u32>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<u32>);
        // NOLINT
        Self::internal_Init_EqMatcher_u32_EqMatcher_u32_ref_439_cc8d4(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u32_ref_857cb(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_u32_ref_2f798(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_u32_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<u32, u32>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2a259(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_u32_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_u32_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_u32_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u32>::internal_DescribeNegationTo_ostream_ptr_const_6b120(
                MatcherBase_u32_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        } else {
            ComparisonBase::<u32>::internal_DescribeTo_ostream_ptr_const_c0012(
                MatcherBase_u32_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m) as *const ComparisonBase<u32>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_u32_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_04d3(&mut make_tuple_dbba(m, MatcherBase_u32_ValuePolicy_EqMatcher_u32_1::Get::<u32>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_e6abf(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<u32, u32> {
        MatcherBase_u32_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_u32_EqMatcher_u32_ref_439_cc8d4(this: *mut Self, m: *mut EqMatcher<u32>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_u32_1_367_e6abf(this);
        MatcherBase_u32_ValuePolicy_EqMatcher_u32_1::Init::<u32>(this, *m);
    }
}

impl MatcherBase<usize, usize> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_74edb(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_9af45(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_9ba2f() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<usize, usize>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_usize_void(this: *mut Self, m: *mut EqMatcher<usize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<usize, usize>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<usize>);
        // NOLINT
        Self::Init_EqMatcher_usize(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_usize_ref_70d88(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_usize_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_usize_ref_b35d0(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_usize_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<usize, usize>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_d87bc(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_usize_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_usize_1(
        m: *const Self,
        value: usize,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<usize>::internal_MatchAndExplain_usize_usize_ref_ostream_ptr_const_698_64cd3(
            MatcherBase_usize_ValuePolicy_EqMatcher_usize_1::Get::<usize>(m) as *const ComparisonBase<usize>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_usize_1_plain(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_ValuePolicy_EqMatcher_usize_1(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_usize_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<usize>::internal_DescribeNegationTo_ostream_ptr_const_1554b(
                MatcherBase_usize_ValuePolicy_EqMatcher_usize_1::Get::<usize>(m) as *const ComparisonBase<usize>,
                os,
            );
        } else {
            ComparisonBase::<usize>::internal_DescribeTo_ostream_ptr_const_90f60(
                MatcherBase_usize_ValuePolicy_EqMatcher_usize_1::Get::<usize>(m) as *const ComparisonBase<usize>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_usize_1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_f4f8(&mut make_tuple_5309(m, MatcherBase_usize_ValuePolicy_EqMatcher_usize_1::Get::<usize>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ValuePolicy_EqMatcher_usize_1(this: *mut Self) -> *const MatcherBase_VTable<usize, usize> {
        MatcherBase_usize_GetVTable_ValuePolicy_EqMatcher_usize_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_usize(this: *mut Self, m: *mut EqMatcher<usize>) {
        (*this).vtable_ = Self::GetVTable_ValuePolicy_EqMatcher_usize_1(this);
        MatcherBase_usize_ValuePolicy_EqMatcher_usize_1::Init::<usize>(this, *m);
    }
}

impl MatcherBase<*mut Isolate, *mut Isolate> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_fdbe1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_5257a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_4834f() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*mut Isolate, *mut Isolate>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_18c94(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Isolate, *mut Isolate>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Isolate>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_3d5bd(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_Isolate_ptr_void(this: *mut Self, m: *mut EqMatcher<*mut Isolate>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Isolate, *mut Isolate>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Isolate>);
        // NOLINT
        Self::Init_EqMatcher_Isolate_ptr(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Isolate_ptr_ref_ce9f3(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Isolate_ptr_ref_372cf(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Isolate, *mut Isolate>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_f893f(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref(
        m: *const Self,
        value: *const *mut Isolate,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*mut Isolate, AnythingMatcher>::Get::<*mut Isolate>(m))
            .MatchAndExplain::<*const *mut Isolate>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn MatchAndExplainImpl_350a_plain(
        p0: *const Self,
        p1: *const *mut Isolate,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_6e0ff(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*mut Isolate, AnythingMatcher>::Get::<*mut Isolate>(m))
                .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*mut Isolate, AnythingMatcher>::Get::<*mut Isolate>(m))
                .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_acb6(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut Isolate>::internal_DescribeNegationTo_ostream_ptr_const_b0911(
                MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1::Get::<*mut Isolate>(m)
                    as *const ComparisonBase<*mut Isolate>,
                os,
            );
        } else {
            ComparisonBase::<*mut Isolate>::internal_DescribeTo_ostream_ptr_const_8dea3(
                MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1::Get::<*mut Isolate>(m)
                    as *const ComparisonBase<*mut Isolate>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_279c(&mut make_tuple_c52c(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*mut Isolate, AnythingMatcher>::Get::<*mut Isolate>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_f4dc(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_1c4a(&mut make_tuple_4069(
            m,
            MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1::Get::<*mut Isolate>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_ef572(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*mut Isolate, *mut Isolate> {
        MatcherBase_Isolate_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_dd6d(this: *mut Self) -> *const MatcherBase_VTable<*mut Isolate, *mut Isolate> {
        MatcherBase_Isolate_ptr_GetVTable_dd6d_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_3d5bd(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_ef572(this);
        internal_MatcherBase_ValuePolicy_60423::<*mut Isolate, AnythingMatcher>::Init_AnythingMatcher::<*mut Isolate>(
            this, *m,
        );
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_Isolate_ptr(this: *mut Self, m: *mut EqMatcher<*mut Isolate>) {
        (*this).vtable_ = Self::GetVTable_dd6d(this);
        MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1::Init::<*mut Isolate>(this, *m);
    }
}

impl MatcherBase_Local_Object {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_3357f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_43067(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_bd2ea(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Local_Object_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<Local<crate::include::v8_object::Object>>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_00c67(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Local_Object_ref_5616f(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Local_Object_ref_9c9f0(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_Local_Object_VTable>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2b280(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref(
        m: *const Self,
        value: *const Local<crate::include::v8_object::Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1::Get::<Local<crate::include::v8_object::Object>>(m))
            .MatchAndExplain::<*const Local<crate::include::v8_object::Object>>(
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1::Get::<Local<crate::include::v8_object::Object>>(
                m,
            ))
            .DescribeNegationTo(os);
        } else {
            (*MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1::Get::<Local<crate::include::v8_object::Object>>(
                m,
            ))
            .DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_821b(&mut make_tuple_e366(
            m,
            MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1::Get::<Local<crate::include::v8_object::Object>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0093d(
        this: *mut Self,
    ) -> *const MatcherBase_Local_Object_VTable {
        MatcherBase_Local_Object_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_00c67(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_0093d(this);
        MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1::Init_AnythingMatcher::<
            Local<crate::include::v8_object::Object>,
        >(this, *m);
    }
}

impl MatcherBase_Local_SharedArrayBuffer {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_f21e0(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_5e0ce(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_f0625() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_Local_SharedArrayBuffer_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<Local<SharedArrayBuffer>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_a453(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Local_SharedArrayBuffer_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<Local<SharedArrayBuffer>>);
        // NOLINT
        Self::Init_36ea(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Local_SharedArrayBuffer_ref_24463(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Local_SharedArrayBuffer_ref_09791(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_Local_SharedArrayBuffer_VTable>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_98089(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_2ac4(
        m: *const Self,
        value: *const Local<SharedArrayBuffer>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<Local<SharedArrayBuffer>>::MatchAndExplain_Local_SharedArrayBuffer(
            MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53::Get::<Local<SharedArrayBuffer>>(m)
                as *const ComparisonBase<Local<SharedArrayBuffer>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_654a(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<Local<SharedArrayBuffer>>::internal_DescribeNegationTo_ostream_ptr_const_86a99(
                MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53::Get::<Local<SharedArrayBuffer>>(m)
                    as *const ComparisonBase<Local<SharedArrayBuffer>>,
                os,
            );
        } else {
            ComparisonBase::<Local<SharedArrayBuffer>>::internal_DescribeTo_ostream_ptr_const_11c39(
                MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53::Get::<Local<SharedArrayBuffer>>(m)
                    as *const ComparisonBase<Local<SharedArrayBuffer>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_03fa(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_97ae(&mut make_tuple_8e7d(
            m,
            MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53::Get::<Local<SharedArrayBuffer>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_103d(this: *mut Self) -> *const MatcherBase_Local_SharedArrayBuffer_VTable {
        MatcherBase_Local_SharedArrayBuffer_GetVTable_103d_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_36ea(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        (*this).vtable_ = Self::GetVTable_103d(this);
        MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53::Init::<Local<SharedArrayBuffer>>(this, *m);
    }
}

impl MatcherBase_FunctionRef_fn {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_5fd3c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_32cc5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_FunctionRef_fn_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_FunctionRef_fn_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_70868(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_FunctionRef_fn_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ExternalReference, ExternalReference> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_66107(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_47b5b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_f3768() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<ExternalReference, ExternalReference>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<ExternalReference>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_ExternalReference_void(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<ExternalReference, ExternalReference>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<ExternalReference>);
        // NOLINT
        Self::Init_EqMatcher_ExternalReference(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_ExternalReference_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_a7c24(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_2c20(
        m: *const Self,
        value: ExternalReference,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<ExternalReference>::MatchAndExplain_ExternalReference(
            MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1::Get::<ExternalReference>(m)
                as *const ComparisonBase<ExternalReference>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_2c20_plain(
        p0: *const Self,
        p1: *const ExternalReference,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_2c20(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_32bc(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<ExternalReference>::internal_DescribeNegationTo_ostream_ptr_const_2b9a1(
                MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1::Get::<ExternalReference>(m)
                    as *const ComparisonBase<ExternalReference>,
                os,
            );
        } else {
            ComparisonBase::<ExternalReference>::internal_DescribeTo_ostream_ptr_const_b7ca7(
                MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1::Get::<ExternalReference>(m)
                    as *const ComparisonBase<ExternalReference>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_3aa6(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_b2ff(&mut make_tuple_108d(
            m,
            MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1::Get::<ExternalReference>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_28de(this: *mut Self) -> *const MatcherBase_VTable<ExternalReference, ExternalReference> {
        MatcherBase_ExternalReference_GetVTable_28de_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_ExternalReference(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        (*this).vtable_ = Self::GetVTable_28de(this);
        MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1::Init::<ExternalReference>(this, *m);
    }
}

impl MatcherBase_Handle_HeapObject {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_145cd(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_f590a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_3847d() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_Handle_HeapObject_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<Handle<HeapObject>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_Handle_HeapObject_void(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_Handle_HeapObject_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<Handle<HeapObject>>);
        // NOLINT
        Self::Init_EqMatcher_Handle_HeapObject(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_Handle_HeapObject_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_0c0a2(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_dc26(
        m: *const Self,
        value: Handle<HeapObject>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<Handle<HeapObject>>::MatchAndExplain_Handle_HeapObject(
            MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1::Get::<Handle<HeapObject>>(m)
                as *const ComparisonBase<Handle<HeapObject>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_dc26_plain(
        p0: *const Self,
        p1: *const Handle<HeapObject>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_dc26(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_011a(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<Handle<HeapObject>>::internal_DescribeNegationTo_ostream_ptr_const_22859(
                MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1::Get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        } else {
            ComparisonBase::<Handle<HeapObject>>::internal_DescribeTo_ostream_ptr_const_0f235(
                MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1::Get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_8ae8(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_7650(&mut make_tuple_218c(
            m,
            MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1::Get::<Handle<HeapObject>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_2553(this: *mut Self) -> *const MatcherBase_Handle_HeapObject_VTable {
        MatcherBase_Handle_HeapObject_GetVTable_2553_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_Handle_HeapObject(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        (*this).vtable_ = Self::GetVTable_2553(this);
        MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1::Init::<Handle<HeapObject>>(this, *m);
    }
}

impl MatcherBase<u8, u8> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_08f95(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8d4b5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_3dae3(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b83c9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_55310() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<u8, u8>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<u8>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_new_0b168() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<u8, u8>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<u8>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_5758(this: *mut Self, m: *mut EqMatcher<u8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<u8, u8>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<u8>);
        // NOLINT
        Self::Init_EqMatcher_MachineRepresentation(this, m);
    }

    #[inline]
    pub unsafe fn ctor_aeb9(this: *mut Self, m: *mut EqMatcher<u8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<u8, u8>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<u8>);
        // NOLINT
        Self::Init_EqMatcher_NumberOperationHint(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_MachineRepresentation_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn new_MatcherBase_NumberOperationHint_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_2f768(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn internal_dtor_96564(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_921c_plain(
        p0: *const Self,
        p1: *const MachineRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_5e5dd(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_a06e_plain(
        p0: *const Self,
        p1: *const NumberOperationHint,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_5e5dd(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_87b9(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u8>::internal_DescribeNegationTo_ostream_ptr_const_d7782(
                MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<MachineRepresentation>(m)
                    as *const ComparisonBase<u8>,
                os,
            );
        } else {
            ComparisonBase::<u8>::internal_DescribeTo_ostream_ptr_const_aa8b4(
                MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<MachineRepresentation>(m)
                    as *const ComparisonBase<u8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_a8db(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u8>::internal_DescribeNegationTo_ostream_ptr_const_4571f(
                MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<NumberOperationHint>(m)
                    as *const ComparisonBase<u8>,
                os,
            );
        } else {
            ComparisonBase::<u8>::internal_DescribeTo_ostream_ptr_const_ea955(
                MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<NumberOperationHint>(m)
                    as *const ComparisonBase<u8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_c365(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_42be(&mut make_tuple_fe44(
            m,
            MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<MachineRepresentation>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_e164(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5d2f(&mut make_tuple_3b54(
            m,
            MatcherBase_MachineRepresentation_ValuePolicy_6b90::Get::<NumberOperationHint>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_486a(this: *mut Self) -> *const MatcherBase_VTable<u8, u8> {
        MatcherBase_MachineRepresentation_GetVTable_486a_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_5c42(this: *mut Self) -> *const MatcherBase_VTable<u8, u8> {
        MatcherBase_NumberOperationHint_GetVTable_5c42_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_MachineRepresentation(this: *mut Self, m: *mut EqMatcher<u8>) {
        (*this).vtable_ = Self::GetVTable_486a(this);
        MatcherBase_MachineRepresentation_ValuePolicy_6b90::Init::<MachineRepresentation>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_NumberOperationHint(this: *mut Self, m: *mut EqMatcher<u8>) {
        (*this).vtable_ = Self::GetVTable_5c42(this);
        MatcherBase_MachineRepresentation_ValuePolicy_6b90::Init::<NumberOperationHint>(this, *m);
    }
}

impl MatcherBase<MachineType, MachineType> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_87c54(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_45f3f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_0cbb2() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<MachineType, MachineType>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<MachineType>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_MachineType_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_MachineType_void(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_MachineType_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<MachineType, MachineType>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<MachineType>);
        // NOLINT
        Self::Init_EqMatcher_MachineType(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_MachineType_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_MachineType_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_fee01(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_MachineType_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_22a7(
        m: *const Self,
        value: MachineType,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<MachineType>::MatchAndExplain_MachineType(
            MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1::Get::<MachineType>(m)
                as *const ComparisonBase<MachineType>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_22a7_plain(
        p0: *const Self,
        p1: *const MachineType,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_22a7(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_25b7(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<MachineType>::internal_DescribeNegationTo_ostream_ptr_const_d40c0(
                MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1::Get::<MachineType>(m)
                    as *const ComparisonBase<MachineType>,
                os,
            );
        } else {
            ComparisonBase::<MachineType>::internal_DescribeTo_ostream_ptr_const_81ea4(
                MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1::Get::<MachineType>(m)
                    as *const ComparisonBase<MachineType>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_88df(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_cdad(&mut make_tuple_5628(
            m,
            MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1::Get::<MachineType>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_44ea(this: *mut Self) -> *const MatcherBase_VTable<MachineType, MachineType> {
        MatcherBase_MachineType_GetVTable_44ea_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_MachineType(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        (*this).vtable_ = Self::GetVTable_44ea(this);
        MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1::Init::<MachineType>(this, *m);
    }
}

impl MatcherBase<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_692a4(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_2d63a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_38a23() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const *mut BasicBlock, *mut BasicBlock>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const *mut BasicBlock>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_BasicBlock_ptr_void(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut BasicBlock, *mut BasicBlock>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const *mut BasicBlock>);
        // NOLINT
        Self::Init_EqMatcher_BasicBlock_ptr(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_BasicBlock_ptr_ref_ref_ffeba(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_BasicBlock_ptr_ref_ref_98827(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut BasicBlock, *mut BasicBlock>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_6faee(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_5032_plain(
        p0: *const Self,
        p1: *const *mut BasicBlock,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_6e0ff(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_2c5d(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut BasicBlock>::internal_DescribeNegationTo_ostream_ptr_const_b0911(
                MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1::Get::<*mut BasicBlock>(m)
                    as *const ComparisonBase<*mut BasicBlock>,
                os,
            );
        } else {
            ComparisonBase::<*mut BasicBlock>::internal_DescribeTo_ostream_ptr_const_8dea3(
                MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1::Get::<*mut BasicBlock>(m)
                    as *const ComparisonBase<*mut BasicBlock>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_91c9(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_3c55(&mut make_tuple_25bc(
            m,
            MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1::Get::<*mut BasicBlock>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_e09c(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const *mut BasicBlock, *mut BasicBlock> {
        MatcherBase_BasicBlock_ptr_ref_GetVTable_e09c_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_BasicBlock_ptr(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        (*this).vtable_ = Self::GetVTable_e09c(this);
        MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1::Init::<*mut BasicBlock>(this, *m);
    }
}

impl MatcherBase<ContextAccess, ContextAccess> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2f6b9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_c0f34(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_ContextAccess_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_ContextAccess_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_caa37(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ContextAccess_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ElementAccess, ElementAccess> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_3a6d5(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_eaec4(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_ElementAccess_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_ElementAccess_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_99c2d(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ElementAccess_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<FieldAccess, FieldAccess> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_50a98(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b2e96(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_e6baa() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<FieldAccess, FieldAccess>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<FieldAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_FieldAccess_void(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<FieldAccess, FieldAccess>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<FieldAccess>);
        // NOLINT
        Self::Init_EqMatcher_FieldAccess(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_FieldAccess_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_661a6(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_c73f(
        m: *const Self,
        value: *const FieldAccess,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<FieldAccess>::MatchAndExplain_FieldAccess(
            MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0::Get::<FieldAccess>(m)
                as *const ComparisonBase<FieldAccess>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_a668(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<FieldAccess>::internal_DescribeNegationTo_ostream_ptr_const_b710a(
                MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0::Get::<FieldAccess>(m)
                    as *const ComparisonBase<FieldAccess>,
                os,
            );
        } else {
            ComparisonBase::<FieldAccess>::internal_DescribeTo_ostream_ptr_const_7a3bd(
                MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0::Get::<FieldAccess>(m)
                    as *const ComparisonBase<FieldAccess>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_60aa(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_4cdf(&mut make_tuple_6174(
            m,
            MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0::Get::<FieldAccess>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_aef3(this: *mut Self) -> *const MatcherBase_VTable<FieldAccess, FieldAccess> {
        MatcherBase_FieldAccess_GetVTable_aef3_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_FieldAccess(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        (*this).vtable_ = Self::GetVTable_aef3(this);
        MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0::Init_EqMatcher_FieldAccess(this, m);
    }
}

impl MatcherBase<IfValueParameters, IfValueParameters> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_478ca(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b668e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_IfValueParameters_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_IfValueParameters_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_c03bf(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_IfValueParameters_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*mut Node, *mut Node> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_4da4f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_85b07(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_baafd() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_Node_ptr(this: *mut Self, mut impl_: *const MatcherInterface<*mut Node>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        Self::Init_51c9(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_ctor_Node_ptr_ref_MatcherInterface_Node_ptr_ref_ptr_269_81a08(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const *mut Node>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        Self::Init_371c(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_83834(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_8b304(this, m);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_276_8ed27(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::internal_Init_EqMatcher_mutrtcvoid_EqMatcher_mutrtcvoid_ref_439_da452(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Context_void(this: *mut Self, m: *mut EqMatcher<TNode<Context>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_Context(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_HeapObject_void(this: *mut Self, m: *mut EqMatcher<TNode<HeapObject>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_HeapObject(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_IntPtrT_void(this: *mut Self, m: *mut EqMatcher<TNode<IntPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_IntPtrT(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Object_void(this: *mut Self, m: *mut EqMatcher<TNode<Object>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_Object(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Uint32T_void(this: *mut Self, m: *mut EqMatcher<TNode<Uint32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_Uint32T(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Word32T_void(this: *mut Self, m: *mut EqMatcher<TNode<Word32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::Init_EqMatcher_TNode_Word32T(this, m);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_276_b13af(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*mut Node>);
        // NOLINT
        Self::internal_Init_EqMatcher_Node_ptr_EqMatcher_Node_ptr_ref_439_799f3(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Node_ptr_ref_4995e(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Node_ptr_ref_7403a(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*mut Node, *mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_636d0(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*internal_MatcherBase_ValuePolicy_60423::<*mut Node, AnythingMatcher>::Get::<*mut Node>(m))
            .MatchAndExplain::<*const *mut Node>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn MatchAndExplainImpl_6151_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_Node_ptr_ref(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_28ab_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<Context>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_07d7_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<HeapObject>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_2530_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<IntPtrT>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_a8cc_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<Object>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_1d72_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<Uint32T>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_1723_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_MatcherBase_Node_ptr_ref::<Word32T>(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_Node_ptr_1_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_6e0ff(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_e823_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_335(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_3823(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Node_ptr_ValuePolicy_8422::Get::<*mut Node>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const *mut Node>)).MatchAndExplain)(
            this_1, value, listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_dfd6(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Node_ptr_ValuePolicy_f546::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            MatcherDescriberInterface::DescribeNegationTo(this_1, os);
        } else {
            let this_2 = MatcherBase_Node_ptr_ValuePolicy_f546::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_5097(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Node_ptr_ValuePolicy_8422::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_Node_ptr_ValuePolicy_8422::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            (*internal_MatcherBase_ValuePolicy_60423::<*mut Node, AnythingMatcher>::Get::<*mut Node>(m))
                .DescribeNegationTo(os);
        } else {
            (*internal_MatcherBase_ValuePolicy_60423::<*mut Node, AnythingMatcher>::Get::<*mut Node>(m)).DescribeTo(os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_1c29(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut rt::c_void>::internal_DescribeNegationTo_ostream_ptr_const_7165d(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        } else {
            ComparisonBase::<*mut rt::c_void>::internal_DescribeTo_ostream_ptr_const_8db21(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_5d5a(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<Context>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Context>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Context>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Context>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_37e1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<HeapObject>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<HeapObject>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<HeapObject>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<HeapObject>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_b7a0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<IntPtrT>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<IntPtrT>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<IntPtrT>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<IntPtrT>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_4637(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<Object>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Object>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Object>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Object>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_f6c8(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<Uint32T>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Uint32T>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Uint32T>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Uint32T>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_c32d(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<TNode<Word32T>>::internal_DescribeNegationTo_ostream_ptr_const_077b3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Word32T>>,
                os,
            );
        } else {
            ComparisonBase::<TNode<Word32T>>::internal_DescribeTo_ostream_ptr_const_8357f(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<TNode<Word32T>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_Node_ptr_1(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut Node>::internal_DescribeNegationTo_ostream_ptr_const_b0911(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut Node>,
                os,
            );
        } else {
            ComparisonBase::<*mut Node>::internal_DescribeTo_ostream_ptr_const_8dea3(
                MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut Node>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_5aea(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_0092(&mut make_tuple_7a82(m, MatcherBase_Node_ptr_ValuePolicy_f546::Get::<*mut Node>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_4b9f(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_2154(&mut make_tuple_5885(m, MatcherBase_Node_ptr_ValuePolicy_8422::Get::<*mut Node>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_9751(&mut make_tuple_7b0b(
            m,
            internal_MatcherBase_ValuePolicy_60423::<*mut Node, AnythingMatcher>::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ed5c(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5353(&mut make_tuple_9f02(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_30c0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_4048(&mut make_tuple_131a(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_1953(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_2b22(&mut make_tuple_4803(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_88a6(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_03f1(&mut make_tuple_be9c(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_e3a1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_fe1f(&mut make_tuple_57dd(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_661a(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_d5c4(&mut make_tuple_0015(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_aaf0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_07d1(&mut make_tuple_3464(
            m,
            MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_Node_ptr_1(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_d92d(&mut make_tuple_7e7c(m, MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_4bb0(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_4bb0_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_0c0b(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_0c0b_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_18df9(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_8625(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_8625_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_d07e(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_d07e_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_c966(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_c966_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_454d(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_454d_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_db9b(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_db9b_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_bb91(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_bb91_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_735d(this: *mut Self) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_735d_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_367_e9956(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*mut Node, *mut Node> {
        MatcherBase_Node_ptr_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_51c9(this: *mut Self, m: *mut *const MatcherInterface<*mut Node>) {
        (*this).vtable_ = Self::GetVTable_4bb0(this);
        MatcherBase_Node_ptr_ValuePolicy_f546::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_371c(this: *mut Self, m: *mut *const MatcherInterface<*const *mut Node>) {
        (*this).vtable_ = Self::GetVTable_0c0b(this);
        MatcherBase_Node_ptr_ValuePolicy_8422::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_AnythingMatcher_ref_AnythingMatcher_ref_439_8b304(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_AnythingMatcher_1_367_18df9(this);
        internal_MatcherBase_ValuePolicy_60423::<*mut Node, AnythingMatcher>::Init_AnythingMatcher::<*mut Node>(
            this, *m,
        );
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_mutrtcvoid_EqMatcher_mutrtcvoid_ref_439_da452(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        (*this).vtable_ = Self::GetVTable_8625(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_Context(this: *mut Self, m: *mut EqMatcher<TNode<Context>>) {
        (*this).vtable_ = Self::GetVTable_d07e(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_HeapObject(this: *mut Self, m: *mut EqMatcher<TNode<HeapObject>>) {
        (*this).vtable_ = Self::GetVTable_c966(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_IntPtrT(this: *mut Self, m: *mut EqMatcher<TNode<IntPtrT>>) {
        (*this).vtable_ = Self::GetVTable_454d(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_Object(this: *mut Self, m: *mut EqMatcher<TNode<Object>>) {
        (*this).vtable_ = Self::GetVTable_db9b(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_Uint32T(this: *mut Self, m: *mut EqMatcher<TNode<Uint32T>>) {
        (*this).vtable_ = Self::GetVTable_bb91(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_TNode_Word32T(this: *mut Self, m: *mut EqMatcher<TNode<Word32T>>) {
        (*this).vtable_ = Self::GetVTable_735d(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_Node_ptr_EqMatcher_Node_ptr_ref_439_799f3(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_367_e9956(this);
        MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1::Init::<*mut Node>(this, *m);
    }
}

impl MatcherBase<*const *mut Node, *mut Node> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_86e79(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_d3578(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_da621() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const *mut Node, *mut Node>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const *mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_Node_ptr_ref_MatcherInterface_Node_ptr_ref_ptr_269_e66e3(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const *mut Node>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const *mut Node>);
        Self::Init_461d(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_276_2a4c2(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const *mut Node>);
        // NOLINT
        Self::internal_Init_EqMatcher_mutrtcvoid_EqMatcher_mutrtcvoid_ref_439_30f45(this, m);
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_276_7bad7(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut Node, *mut Node>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const *mut Node>);
        // NOLINT
        Self::internal_Init_EqMatcher_Node_ptr_EqMatcher_Node_ptr_ref_439_cdc64(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Node_ptr_ref_ref_19dbd(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Node_ptr_ref_ref_40d71(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const *mut Node, *mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_15b14(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_7014_plain(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_Node_ptr_ref(p0, *p1, p2)
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_Node_ptr_1_plain_MatcherBase_Node_ptr_ref_ref(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_6e0ff(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_41b7(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_Node_ptr_ref_ValuePolicy_71c5::Get::<*mut Node>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const *mut Node>)).MatchAndExplain)(
            this_1, value, listener,
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_7f56(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 =
                MatcherBase_Node_ptr_ref_ValuePolicy_71c5::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 =
                MatcherBase_Node_ptr_ref_ValuePolicy_71c5::Get::<*mut Node>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_138b(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut rt::c_void>::internal_DescribeNegationTo_ostream_ptr_const_7165d(
                MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        } else {
            ComparisonBase::<*mut rt::c_void>::internal_DescribeTo_ostream_ptr_const_8db21(
                MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_Node_ptr_1_MatcherBase_Node_ptr_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<*mut Node>::internal_DescribeNegationTo_ostream_ptr_const_b0911(
                MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut Node>,
                os,
            );
        } else {
            ComparisonBase::<*mut Node>::internal_DescribeTo_ostream_ptr_const_8dea3(
                MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m)
                    as *const ComparisonBase<*mut Node>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_4eeb(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_9f34(&mut make_tuple_2f09(m, MatcherBase_Node_ptr_ref_ValuePolicy_71c5::Get::<*mut Node>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_3813(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_18cf(&mut make_tuple_8fba(
            m,
            MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_Node_ptr_1_MatcherBase_Node_ptr_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_1d97(&mut make_tuple_e441(
            m,
            MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1::Get::<*mut Node>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_ca26(this: *mut Self) -> *const MatcherBase_VTable<*const *mut Node, *mut Node> {
        MatcherBase_Node_ptr_ref_GetVTable_ca26_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_4b40(this: *mut Self) -> *const MatcherBase_VTable<*const *mut Node, *mut Node> {
        MatcherBase_Node_ptr_ref_GetVTable_4b40_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_367_d1ef2(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const *mut Node, *mut Node> {
        MatcherBase_Node_ptr_ref_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_461d(this: *mut Self, m: *mut *const MatcherInterface<*const *mut Node>) {
        (*this).vtable_ = Self::GetVTable_ca26(this);
        MatcherBase_Node_ptr_ref_ValuePolicy_71c5::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_mutrtcvoid_EqMatcher_mutrtcvoid_ref_439_30f45(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        (*this).vtable_ = Self::GetVTable_4b40(this);
        MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1::Init::<*mut Node>(this, *m);
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_Node_ptr_EqMatcher_Node_ptr_ref_439_cdc64(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_367_d1ef2(this);
        MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1::Init::<*mut Node>(this, *m);
    }
}

impl MatcherBase<ObjectAccess, ObjectAccess> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_5eb74(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_2213c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_ObjectAccess_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_ObjectAccess_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_57c92(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_ObjectAccess_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StackSlotRepresentation, StackSlotRepresentation> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_4514c(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_848f1(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_StackSlotRepresentation_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_StackSlotRepresentation_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_52fee(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_StackSlotRepresentation_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StoreRepresentation, StoreRepresentation> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_c0d37(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_0c42e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_03f78() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<StoreRepresentation, StoreRepresentation>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<StoreRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ctor_856d(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<StoreRepresentation, StoreRepresentation>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<StoreRepresentation>);
        // NOLINT
        Self::Init_EqMatcher_StoreRepresentation(this, m);
    }

    #[inline]
    pub unsafe fn new_MatcherBase_StoreRepresentation_ref(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_70304(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_22ac(
        m: *const Self,
        value: StoreRepresentation,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<StoreRepresentation>::MatchAndExplain_StoreRepresentation(
            MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1::Get::<StoreRepresentation>(m)
                as *const ComparisonBase<StoreRepresentation>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn MatchAndExplainImpl_22ac_plain(
        p0: *const Self,
        p1: *const StoreRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_22ac(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_128b(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<StoreRepresentation>::internal_DescribeNegationTo_ostream_ptr_const_52dcc(
                MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1::Get::<StoreRepresentation>(
                    m,
                ) as *const ComparisonBase<StoreRepresentation>,
                os,
            );
        } else {
            ComparisonBase::<StoreRepresentation>::internal_DescribeTo_ostream_ptr_const_b2ca6(
                MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1::Get::<StoreRepresentation>(
                    m,
                ) as *const ComparisonBase<StoreRepresentation>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_efd1(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_2608(&mut make_tuple_e2a3(
            m,
            MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1::Get::<StoreRepresentation>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_974c(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<StoreRepresentation, StoreRepresentation> {
        MatcherBase_StoreRepresentation_GetVTable_974c_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_StoreRepresentation(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        (*this).vtable_ = Self::GetVTable_974c(this);
        MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1::Init::<StoreRepresentation>(
            this, *m,
        );
    }
}

impl MatcherBase<Status, Status> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2fc9f(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_7403e(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn ctor_Status(this: *mut Self, mut impl_: *const MatcherInterface<Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_Status_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<Status, Status>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<Status>);
        Self::Init_MatcherInterface_Status_ptr_ref(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Status_ref_75bc9(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Status_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_Status_ref_a012f(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_Status_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<Status, Status>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_fa72e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_Status_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_8b5b_plain(
        p0: *const Self,
        p1: *const Status,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_335(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_1a41(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_Status_ValuePolicy_3652::Get::<Status>(m) as *const MatcherDescriberInterface;
            MatcherDescriberInterface::DescribeNegationTo(this_1, os);
        } else {
            let this_2 = MatcherBase_Status_ValuePolicy_3652::Get::<Status>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_35dd(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_04c4(&mut make_tuple_a292(m, MatcherBase_Status_ValuePolicy_3652::Get::<Status>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_a927(this: *mut Self) -> *const MatcherBase_VTable<Status, Status> {
        MatcherBase_Status_GetVTable_a927_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_MatcherInterface_Status_ptr_ref(this: *mut Self, m: *mut *const MatcherInterface<Status>) {
        (*this).vtable_ = Self::GetVTable_a927(this);
        MatcherBase_Status_ValuePolicy_3652::Init::<Status>(this, *m);
    }
}

impl MatcherBase<*const string, string> {
    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, mut impl_: *const MatcherInterface<*const string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const string, string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const string>);
        Self::Init_27ba(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_const_i8_ptr_ref_void(this: *mut Self, m: *const EqMatcher<*const i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const string, string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const string>);
        // NOLINT
        Self::Init_EqMatcher_const_i8_ptr_ref(this, m);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_ref_void(this: *mut Self, m: *const EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const string, string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const string>);
        // NOLINT
        Self::Init_EqMatcher_string_ref(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_string_ref_ref_c4f4f(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        if Self::IsShared(&raw const this) {
            SharedPayloadBase::Ref(*this.buffer_.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_5468(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*const i8>::internal_MatchAndExplain_string_string_ref_ostream_ptr_const_698_336d0(
            MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1::Get::<string>(m)
                as *const ComparisonBase<*const i8>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_489d(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        let this_1 = MatcherBase_string_ref_ValuePolicy_c6c1::Get::<string>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<*const string>)).MatchAndExplain)(this_1, value, listener)
    }

    #[inline]
    pub unsafe fn DescribeImpl_0e54(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            let this_1 = MatcherBase_string_ref_ValuePolicy_c6c1::Get::<string>(m) as *const MatcherDescriberInterface;
            ((**(this_1 as *const *const MatcherDescriberInterface_vtable)).DescribeNegationTo)(this_1, os);
        } else {
            let this_2 = MatcherBase_string_ref_ValuePolicy_c6c1::Get::<string>(m) as *const MatcherDescriberInterface;
            ((**(this_2 as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this_2, os);
        }
    }

    #[inline]
    pub unsafe fn DescribeImpl_26ff(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*const i8>::internal_DescribeNegationTo_ostream_ptr_const_338b8(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1::Get::<string>(m)
                    as *const ComparisonBase<*const i8>,
                os,
            );
        } else {
            ComparisonBase::<*const i8>::internal_DescribeTo_ostream_ptr_const_0e8f1(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1::Get::<string>(m)
                    as *const ComparisonBase<*const i8>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_545c(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_1_c3f9(&mut make_tuple_e6ce(m, MatcherBase_string_ref_ValuePolicy_c6c1::Get::<string>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_bc70(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_08ac(&mut make_tuple_e30f(
            m,
            MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1::Get::<string>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn GetVTable_5e53(this: *mut Self) -> *const MatcherBase_VTable<*const string, string> {
        MatcherBase_string_ref_GetVTable_5e53_kVTable.p()
    }

    #[inline]
    pub unsafe fn GetVTable_f7cf(this: *mut Self) -> *const MatcherBase_VTable<*const string, string> {
        MatcherBase_string_ref_GetVTable_f7cf_kVTable.p()
    }

    #[inline]
    pub unsafe fn Init_27ba(this: *mut Self, m: *mut *const MatcherInterface<*const string>) {
        (*this).vtable_ = Self::GetVTable_5e53(this);
        MatcherBase_string_ref_ValuePolicy_c6c1::Init::<string>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_const_i8_ptr_ref(this: *mut Self, m: *const EqMatcher<*const i8>) {
        (*this).vtable_ = Self::GetVTable_f7cf(this);
        MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1::Init::<string>(this, *m);
    }

    #[inline]
    pub unsafe fn Init_EqMatcher_string_ref(this: *mut Self, m: *const EqMatcher<string>) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_5829b(this);
        MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Init_EqMatcher_string_ref(this, m);
    }
}

pub static MatcherBase_tuple_Isolate_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_tuple_Isolate_ptr_ref_VTable> = rt::Const::new(MatcherBase_tuple_Isolate_ptr_ref_VTable { match_and_explain: Some(MatcherBase_tuple_Isolate_ptr_ref::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref), describe: Some(MatcherBase_tuple_Isolate_ptr_ref::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref), get_describer: Some(MatcherBase_tuple_Isolate_ptr_ref::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_EmbedderStackState_ref_GetVTable_269d_kVTable: rt::Const<MatcherBase_VTable<*const i32, i32>> =
    rt::Const::new(MatcherBase_VTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::MatchAndExplainImpl_f172_plain),
        describe: Some(MatcherBase::<*const i32, i32>::DescribeImpl_4147),
        get_describer: Some(MatcherBase::<*const i32, i32>::GetDescriberImpl_0170),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_unique_ptr_Task_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>> = rt::Const::new(MatcherBase_VTable::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> { match_and_explain: Some(MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref), describe: Some(MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref), get_describer: Some(MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_unique_ptr_Task_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_BasicBlock_ptr_ref_GetVTable_e09c_kVTable: rt::Const<
    MatcherBase_VTable<*const *mut BasicBlock, *mut BasicBlock>,
> = rt::Const::new(MatcherBase_VTable::<*const *mut BasicBlock, *mut BasicBlock> {
    match_and_explain: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::MatchAndExplainImpl_5032_plain),
    describe: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::DescribeImpl_2c5d),
    get_describer: Some(MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::GetDescriberImpl_91c9),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_u32_array_ref_GetVTable_a73d_kVTable: rt::Const<MatcherBase_u32_array_ref_VTable> =
    rt::Const::new(MatcherBase_u32_array_ref_VTable {
        match_and_explain: Some(MatcherBase_u32_array_ref::MatchAndExplainImpl_bfa9),
        describe: Some(MatcherBase_u32_array_ref::DescribeImpl_7944),
        get_describer: Some(MatcherBase_u32_array_ref::GetDescriberImpl_3e4e),
        shared_destroy: Some(SharedPayload::<unique_ptr_715f>::internal_Destroy_SharedPayloadBase_ptr_0a2ee),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_u32_ref_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable: rt::Const<
    MatcherBase_VTable<*const u32, u32>,
> = rt::Const::new(MatcherBase_VTable::<*const u32, u32> {
    match_and_explain: Some(
        MatcherBase::<*const u32, u32>::MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain_MatcherBase_u32_ref_ref,
    ),
    describe: Some(MatcherBase::<*const u32, u32>::DescribeImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_u32_ref_ref),
    get_describer: Some(
        MatcherBase::<*const u32, u32>::GetDescriberImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_u32_ref_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_cd6b_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>> = rt::Const::new(MatcherBase_VTable::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a> { match_and_explain: Some(MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref), describe: Some(MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref), get_describer: Some(MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_cd6b_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_u8_ref_GetVTable_ValuePolicy_EqMatcher_u8_1_kVTable: rt::Const<
    MatcherBase_VTable<*const u8, u8>,
> = rt::Const::new(MatcherBase_VTable::<*const u8, u8> {
    match_and_explain: Some(MatcherBase::<*const u8, u8>::MatchAndExplainImpl_ValuePolicy_EqMatcher_u8_1_plain),
    describe: Some(MatcherBase::<*const u8, u8>::DescribeImpl_ValuePolicy_EqMatcher_u8_1),
    get_describer: Some(MatcherBase::<*const u8, u8>::GetDescriberImpl_ValuePolicy_EqMatcher_u8_1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_isize_GetVTable_ValuePolicy_EqMatcher_isize_1_kVTable: rt::Const<
    MatcherBase_VTable<isize, isize>,
> = rt::Const::new(MatcherBase_VTable::<isize, isize> {
    match_and_explain: Some(MatcherBase::<isize, isize>::MatchAndExplainImpl_ValuePolicy_EqMatcher_isize_1_plain),
    describe: Some(MatcherBase::<isize, isize>::DescribeImpl_ValuePolicy_EqMatcher_isize_1),
    get_describer: Some(MatcherBase::<isize, isize>::GetDescriberImpl_ValuePolicy_EqMatcher_isize_1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_tuple_Isolate_ptr_u32_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>> = rt::Const::new(MatcherBase_VTable::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32> { match_and_explain: Some(MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref), describe: Some(MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref), get_describer: Some(MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Isolate_ptr_u32_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_ZoneVector_Node_ptr_ref_GetVTable_6fef_kVTable: rt::Const<
    MatcherBase_ZoneVector_Node_ptr_ref_VTable,
> = rt::Const::new(MatcherBase_ZoneVector_Node_ptr_ref_VTable {
    match_and_explain: Some(MatcherBase_ZoneVector_Node_ptr_ref::MatchAndExplainImpl_ff27),
    describe: Some(MatcherBase_ZoneVector_Node_ptr_ref::DescribeImpl_3f77),
    get_describer: Some(MatcherBase_ZoneVector_Node_ptr_ref::GetDescriberImpl_189f),
    shared_destroy: Some(SharedPayload::<unique_ptr_f038>::internal_Destroy_SharedPayloadBase_ptr_f7695),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Handle_HeapObject_GetVTable_2553_kVTable: rt::Const<MatcherBase_Handle_HeapObject_VTable> =
    rt::Const::new(MatcherBase_Handle_HeapObject_VTable {
        match_and_explain: Some(MatcherBase_Handle_HeapObject::MatchAndExplainImpl_dc26_plain),
        describe: Some(MatcherBase_Handle_HeapObject::DescribeImpl_011a),
        get_describer: Some(MatcherBase_Handle_HeapObject::GetDescriberImpl_8ae8),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_BasicBlock_ref_GetVTable_87b6_kVTable: rt::Const<
    MatcherBase_VTable<*const BasicBlock, BasicBlock>,
> = rt::Const::new(MatcherBase_VTable::<*const BasicBlock, BasicBlock> {
    match_and_explain: Some(MatcherBase::<*const BasicBlock, BasicBlock>::MatchAndExplainImpl_7bed),
    describe: Some(MatcherBase::<*const BasicBlock, BasicBlock>::DescribeImpl_89df),
    get_describer: Some(MatcherBase::<*const BasicBlock, BasicBlock>::GetDescriberImpl_3579),
    shared_destroy: Some(SharedPayload_61e5::internal_Destroy_SharedPayloadBase_ptr_cd566),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_MachineType_GetVTable_44ea_kVTable: rt::Const<MatcherBase_VTable<MachineType, MachineType>> =
    rt::Const::new(MatcherBase_VTable::<MachineType, MachineType> {
        match_and_explain: Some(MatcherBase::<MachineType, MachineType>::MatchAndExplainImpl_22a7_plain),
        describe: Some(MatcherBase::<MachineType, MachineType>::DescribeImpl_25b7),
        get_describer: Some(MatcherBase::<MachineType, MachineType>::GetDescriberImpl_88df),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Local_Value_ref_GetVTable_a17a_kVTable: rt::Const<MatcherBase_Local_Value_ref_VTable> =
    rt::Const::new(MatcherBase_Local_Value_ref_VTable {
        match_and_explain: Some(MatcherBase_Local_Value_ref::MatchAndExplainImpl_a1aa),
        describe: Some(MatcherBase_Local_Value_ref::DescribeImpl_5e6c),
        get_describer: Some(MatcherBase_Local_Value_ref::GetDescriberImpl_480b),
        shared_destroy: Some(SharedPayload::<__Cr_unique_ptr_25e6_125e6>::internal_Destroy_SharedPayloadBase_ptr_56a2f),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_ZoneVector_BasicBlock_ptr_ref_GetVTable_e9dd_kVTable: rt::Const<
    MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable,
> = rt::Const::new(MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable {
    match_and_explain: Some(MatcherBase_ZoneVector_BasicBlock_ptr_ref::MatchAndExplainImpl_3f35),
    describe: Some(MatcherBase_ZoneVector_BasicBlock_ptr_ref::DescribeImpl_5af9),
    get_describer: Some(MatcherBase_ZoneVector_BasicBlock_ptr_ref::GetDescriberImpl_689e),
    shared_destroy: Some(SharedPayload::<__Cr_unique_ptr_37d2_737d2>::internal_Destroy_SharedPayloadBase_ptr_2a0ac),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Status_GetVTable_a927_kVTable: rt::Const<MatcherBase_VTable<Status, Status>> =
    rt::Const::new(MatcherBase_VTable::<Status, Status> {
        match_and_explain: Some(MatcherBase::<Status, Status>::MatchAndExplainImpl_8b5b_plain),
        describe: Some(MatcherBase::<Status, Status>::DescribeImpl_1a41),
        get_describer: Some(MatcherBase::<Status, Status>::GetDescriberImpl_35dd),
        shared_destroy: Some(SharedPayload_2252::internal_Destroy_SharedPayloadBase_ptr_4507e),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_vector_u16_ref_GetVTable_ae80_kVTable: rt::Const<
    MatcherBase_VTable<*const vector_u16, vector_u16>,
> = rt::Const::new(MatcherBase_VTable::<*const vector_u16, vector_u16> {
    match_and_explain: Some(MatcherBase::<*const vector_u16, vector_u16>::MatchAndExplainImpl_0b16),
    describe: Some(MatcherBase::<*const vector_u16, vector_u16>::DescribeImpl_39b9),
    get_describer: Some(MatcherBase::<*const vector_u16, vector_u16>::GetDescriberImpl_d530),
    shared_destroy: Some(SharedPayload_00cb::internal_Destroy_SharedPayloadBase_ptr_f6bba),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_GCConfig_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<
    MatcherBase_VTable<GCConfig, GCConfig>,
> = rt::Const::new(MatcherBase_VTable::<GCConfig, GCConfig> {
    match_and_explain: Some(
        MatcherBase::<GCConfig, GCConfig>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref,
    ),
    describe: Some(
        MatcherBase::<GCConfig, GCConfig>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref,
    ),
    get_describer: Some(
        MatcherBase::<GCConfig, GCConfig>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_GCConfig_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_GCConfig_GetVTable_7fd3_kVTable: rt::Const<MatcherBase_VTable<GCConfig, GCConfig>> =
    rt::Const::new(MatcherBase_VTable::<GCConfig, GCConfig> {
        match_and_explain: Some(MatcherBase::<GCConfig, GCConfig>::MatchAndExplainImpl_f0ba),
        describe: Some(MatcherBase::<GCConfig, GCConfig>::DescribeImpl_2fdd),
        get_describer: Some(MatcherBase::<GCConfig, GCConfig>::GetDescriberImpl_f7a6),
        shared_destroy: Some(SharedPayload_5138::internal_Destroy_SharedPayloadBase_ptr_a07d0),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Local_SharedArrayBuffer_GetVTable_103d_kVTable: rt::Const<
    MatcherBase_Local_SharedArrayBuffer_VTable,
> = rt::Const::new(MatcherBase_Local_SharedArrayBuffer_VTable {
    match_and_explain: Some(MatcherBase_Local_SharedArrayBuffer::MatchAndExplainImpl_2ac4),
    describe: Some(MatcherBase_Local_SharedArrayBuffer::DescribeImpl_654a),
    get_describer: Some(MatcherBase_Local_SharedArrayBuffer::GetDescriberImpl_03fa),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_tuple_Node_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_tuple_Node_ptr_ref_VTable> = rt::Const::new(MatcherBase_tuple_Node_ptr_ref_VTable { match_and_explain: Some(MatcherBase_tuple_Node_ptr_ref::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref), describe: Some(MatcherBase_tuple_Node_ptr_ref::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref), get_describer: Some(MatcherBase_tuple_Node_ptr_ref::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_FieldAccess_GetVTable_aef3_kVTable: rt::Const<MatcherBase_VTable<FieldAccess, FieldAccess>> =
    rt::Const::new(MatcherBase_VTable::<FieldAccess, FieldAccess> {
        match_and_explain: Some(MatcherBase::<FieldAccess, FieldAccess>::MatchAndExplainImpl_c73f),
        describe: Some(MatcherBase::<FieldAccess, FieldAccess>::DescribeImpl_a668),
        get_describer: Some(MatcherBase::<FieldAccess, FieldAccess>::GetDescriberImpl_60aa),
        shared_destroy: Some(SharedPayload::<EqMatcher<FieldAccess>>::internal_Destroy_SharedPayloadBase_ptr_2d310),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_tuple_Node_ptr_Node_ptr_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>> = rt::Const::new(MatcherBase_VTable::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr> { match_and_explain: Some(MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref), describe: Some(MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref), get_describer: Some(MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_Node_ptr_Node_ptr_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_f64_GetVTable_ValuePolicy_EqMatcher_f64_1_kVTable: rt::Const<MatcherBase_VTable<f64, f64>> =
    rt::Const::new(MatcherBase_VTable::<f64, f64> {
        match_and_explain: Some(MatcherBase::<f64, f64>::MatchAndExplainImpl_ValuePolicy_EqMatcher_f64_1_plain),
        describe: Some(MatcherBase::<f64, f64>::DescribeImpl_ValuePolicy_EqMatcher_f64_1),
        get_describer: Some(MatcherBase::<f64, f64>::GetDescriberImpl_ValuePolicy_EqMatcher_f64_1),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_f64_GetVTable_eae6_kVTable: rt::Const<MatcherBase_VTable<f64, f64>> =
    rt::Const::new(MatcherBase_VTable::<f64, f64> {
        match_and_explain: Some(MatcherBase::<f64, f64>::MatchAndExplainImpl_2f24),
        describe: Some(MatcherBase::<f64, f64>::DescribeImpl_004b),
        get_describer: Some(MatcherBase::<f64, f64>::GetDescriberImpl_8d1f),
        shared_destroy: Some(SharedPayload_3406::internal_Destroy_SharedPayloadBase_ptr_2e868),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_f64_GetVTable_7894_kVTable: rt::Const<MatcherBase_VTable<f64, f64>> =
    rt::Const::new(MatcherBase_VTable::<f64, f64> {
        match_and_explain: Some(MatcherBase::<f64, f64>::MatchAndExplainImpl_ef32_plain),
        describe: Some(MatcherBase::<f64, f64>::DescribeImpl_f9b5),
        get_describer: Some(MatcherBase::<f64, f64>::GetDescriberImpl_031a),
        shared_destroy: Some(SharedPayload_32e9::internal_Destroy_SharedPayloadBase_ptr_19e49),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TryAbortResult_ref_GetVTable_a4aa_kVTable: rt::Const<MatcherBase_VTable<*const i32, i32>> =
    rt::Const::new(MatcherBase_VTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::MatchAndExplainImpl_c36a_plain),
        describe: Some(MatcherBase::<*const i32, i32>::DescribeImpl_b824),
        get_describer: Some(MatcherBase::<*const i32, i32>::GetDescriberImpl_ec9a),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TryAbortResult_ref_GetVTable_200d_kVTable: rt::Const<MatcherBase_VTable<*const i32, i32>> =
    rt::Const::new(MatcherBase_VTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::MatchAndExplainImpl_e68c),
        describe: Some(MatcherBase::<*const i32, i32>::DescribeImpl_1c06),
        get_describer: Some(MatcherBase::<*const i32, i32>::GetDescriberImpl_d0b8),
        shared_destroy: Some(SharedPayload_3718::internal_Destroy_SharedPayloadBase_ptr_8dca9),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_StoreRepresentation_GetVTable_974c_kVTable: rt::Const<
    MatcherBase_VTable<StoreRepresentation, StoreRepresentation>,
> = rt::Const::new(MatcherBase_VTable::<StoreRepresentation, StoreRepresentation> {
    match_and_explain: Some(MatcherBase::<StoreRepresentation, StoreRepresentation>::MatchAndExplainImpl_22ac_plain),
    describe: Some(MatcherBase::<StoreRepresentation, StoreRepresentation>::DescribeImpl_128b),
    get_describer: Some(MatcherBase::<StoreRepresentation, StoreRepresentation>::GetDescriberImpl_efd1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Vector_const_i32_ref_GetVTable_c4e8_kVTable: rt::Const<MatcherBase_Vector_const_i32_ref_VTable> =
    rt::Const::new(MatcherBase_Vector_const_i32_ref_VTable {
        match_and_explain: Some(MatcherBase_Vector_const_i32_ref::MatchAndExplainImpl_522c),
        describe: Some(MatcherBase_Vector_const_i32_ref::DescribeImpl_6dcd),
        get_describer: Some(MatcherBase_Vector_const_i32_ref::GetDescriberImpl_59c3),
        shared_destroy: Some(SharedPayload::<unique_ptr_ce25>::internal_Destroy_SharedPayloadBase_ptr_d17dd),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TNode_Object_ref_GetVTable_167f_kVTable: rt::Const<MatcherBase_TNode_Object_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_Object_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_Object_ref::MatchAndExplainImpl_20fb),
        describe: Some(MatcherBase_TNode_Object_ref::DescribeImpl_1b13),
        get_describer: Some(MatcherBase_TNode_Object_ref::GetDescriberImpl_7d7e),
        shared_destroy: Some(SharedPayload::<unique_ptr_2fe9>::internal_Destroy_SharedPayloadBase_ptr_f367c),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Status_ref_GetVTable_3048_kVTable: rt::Const<MatcherBase_VTable<*const Status, Status>> =
    rt::Const::new(MatcherBase_VTable::<*const Status, Status> {
        match_and_explain: Some(MatcherBase::<*const Status, Status>::MatchAndExplainImpl_ace8),
        describe: Some(MatcherBase::<*const Status, Status>::DescribeImpl_2147),
        get_describer: Some(MatcherBase::<*const Status, Status>::GetDescriberImpl_5c0a),
        shared_destroy: Some(SharedPayload_c27c::internal_Destroy_SharedPayloadBase_ptr_cb6fc),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TNode_Context_ref_GetVTable_5784_kVTable: rt::Const<MatcherBase_TNode_Context_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_Context_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_Context_ref::MatchAndExplainImpl_0a4c),
        describe: Some(MatcherBase_TNode_Context_ref::DescribeImpl_26b4),
        get_describer: Some(MatcherBase_TNode_Context_ref::GetDescriberImpl_88e9),
        shared_destroy: Some(SharedPayload::<unique_ptr_1407>::internal_Destroy_SharedPayloadBase_ptr_24b08),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Isolate_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*mut Isolate, *mut Isolate>> = rt::Const::new(MatcherBase_VTable::<*mut Isolate, *mut Isolate> { match_and_explain: Some(MatcherBase::<*mut Isolate, *mut Isolate>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref), describe: Some(MatcherBase::<*mut Isolate, *mut Isolate>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref), get_describer: Some(MatcherBase::<*mut Isolate, *mut Isolate>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Isolate_ptr_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_Isolate_ptr_GetVTable_dd6d_kVTable: rt::Const<MatcherBase_VTable<*mut Isolate, *mut Isolate>> =
    rt::Const::new(MatcherBase_VTable::<*mut Isolate, *mut Isolate> {
        match_and_explain: Some(MatcherBase::<*mut Isolate, *mut Isolate>::MatchAndExplainImpl_350a_plain),
        describe: Some(MatcherBase::<*mut Isolate, *mut Isolate>::DescribeImpl_acb6),
        get_describer: Some(MatcherBase::<*mut Isolate, *mut Isolate>::GetDescriberImpl_f4dc),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TNode_Int32T_ref_GetVTable_3f20_kVTable: rt::Const<MatcherBase_TNode_Int32T_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_Int32T_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_Int32T_ref::MatchAndExplainImpl_b429),
        describe: Some(MatcherBase_TNode_Int32T_ref::DescribeImpl_7a36),
        get_describer: Some(MatcherBase_TNode_Int32T_ref::GetDescriberImpl_d09a),
        shared_destroy: Some(SharedPayload::<unique_ptr_f767>::internal_Destroy_SharedPayloadBase_ptr_ec066),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_i8_ptr_ref_GetVTable_7830_kVTable: rt::Const<MatcherBase_VTable<*const *mut i8, *mut i8>> =
    rt::Const::new(MatcherBase_VTable::<*const *mut i8, *mut i8> {
        match_and_explain: Some(MatcherBase::<*const *mut i8, *mut i8>::MatchAndExplainImpl_ad1b),
        describe: Some(MatcherBase::<*const *mut i8, *mut i8>::DescribeImpl_8610),
        get_describer: Some(MatcherBase::<*const *mut i8, *mut i8>::GetDescriberImpl_1ed9),
        shared_destroy: Some(SharedPayload_1eda::internal_Destroy_SharedPayloadBase_ptr_f6fa8),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_tuple_usize_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<
    MatcherBase_tuple_usize_ref_VTable,
> = rt::Const::new(MatcherBase_tuple_usize_ref_VTable {
    match_and_explain: Some(
        MatcherBase_tuple_usize_ref::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref,
    ),
    describe: Some(
        MatcherBase_tuple_usize_ref::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref,
    ),
    get_describer: Some(
        MatcherBase_tuple_usize_ref::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_usize_ref_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_vector_string_ref_GetVTable_c303_kVTable: rt::Const<
    MatcherBase_VTable<*const vector_string, vector_string>,
> = rt::Const::new(MatcherBase_VTable::<*const vector_string, vector_string> {
    match_and_explain: Some(MatcherBase::<*const vector_string, vector_string>::MatchAndExplainImpl_b8cc),
    describe: Some(MatcherBase::<*const vector_string, vector_string>::DescribeImpl_6f60),
    get_describer: Some(MatcherBase::<*const vector_string, vector_string>::GetDescriberImpl_5455),
    shared_destroy: Some(SharedPayload_668e::internal_Destroy_SharedPayloadBase_ptr_31b11),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_span_i32_ref_GetVTable_64c9_kVTable: rt::Const<MatcherBase_span_i32_ref_VTable> = rt::Const::new(MatcherBase_span_i32_ref_VTable { match_and_explain: Some(MatcherBase_span_i32_ref::MatchAndExplainImpl_7081), describe: Some(MatcherBase_span_i32_ref::DescribeImpl_e777), get_describer: Some(MatcherBase_span_i32_ref::GetDescriberImpl_6e77), shared_destroy: Some(SharedPayload::<__Cr_unique_ptr_b9cf3<MatcherInterface_span_i32_ref>>::internal_Destroy_SharedPayloadBase_ptr_af3a0), _of: std::marker::PhantomData });

pub static MatcherBase_vector_i32_ref_GetVTable_dac5_kVTable: rt::Const<
    MatcherBase_VTable<*const vector_i32, vector_i32>,
> = rt::Const::new(MatcherBase_VTable::<*const vector_i32, vector_i32> {
    match_and_explain: Some(MatcherBase::<*const vector_i32, vector_i32>::MatchAndExplainImpl_fe3f),
    describe: Some(MatcherBase::<*const vector_i32, vector_i32>::DescribeImpl_c779),
    get_describer: Some(MatcherBase::<*const vector_i32, vector_i32>::GetDescriberImpl_eb01),
    shared_destroy: Some(SharedPayload_0b6d::internal_Destroy_SharedPayloadBase_ptr_f82df),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_dd2b_GetVTable_ff8d_kVTable: rt::Const<MatcherBase_dd2b_VTable> =
    rt::Const::new(MatcherBase_dd2b_VTable {
        match_and_explain: Some(MatcherBase_dd2b::MatchAndExplainImpl_4620_plain),
        describe: Some(MatcherBase_dd2b::DescribeImpl_6380),
        get_describer: Some(MatcherBase_dd2b::GetDescriberImpl_c494),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Vector_i32_ref_GetVTable_3d9d_kVTable: rt::Const<MatcherBase_Vector_i32_ref_VTable> =
    rt::Const::new(MatcherBase_Vector_i32_ref_VTable {
        match_and_explain: Some(MatcherBase_Vector_i32_ref::MatchAndExplainImpl_0e6b),
        describe: Some(MatcherBase_Vector_i32_ref::DescribeImpl_74ce),
        get_describer: Some(MatcherBase_Vector_i32_ref::GetDescriberImpl_62b1),
        shared_destroy: Some(SharedPayload::<unique_ptr_6717>::internal_Destroy_SharedPayloadBase_ptr_fb9a7),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_SourceLocation_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const SourceLocation, SourceLocation>> = rt::Const::new(MatcherBase_VTable::<*const SourceLocation, SourceLocation> { match_and_explain: Some(MatcherBase::<*const SourceLocation, SourceLocation>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref), describe: Some(MatcherBase::<*const SourceLocation, SourceLocation>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref), get_describer: Some(MatcherBase::<*const SourceLocation, SourceLocation>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_SourceLocation_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_unordered_set_string_ref_GetVTable_75af_kVTable: rt::Const<
    MatcherBase_VTable<*const unordered_set_string, unordered_set_string>,
> = rt::Const::new(MatcherBase_VTable::<*const unordered_set_string, unordered_set_string> {
    match_and_explain: Some(MatcherBase::<*const unordered_set_string, unordered_set_string>::MatchAndExplainImpl_7473),
    describe: Some(MatcherBase::<*const unordered_set_string, unordered_set_string>::DescribeImpl_4a85),
    get_describer: Some(MatcherBase::<*const unordered_set_string, unordered_set_string>::GetDescriberImpl_e849),
    shared_destroy: Some(SharedPayload_d78c::internal_Destroy_SharedPayloadBase_ptr_8c1dd),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_BitMask_usize_8_3_ref_GetVTable_435e_kVTable: rt::Const<
    MatcherBase_VTable<*const BitMask_usize_8_3, BitMask_usize_8_3>,
> = rt::Const::new(MatcherBase_VTable::<*const BitMask_usize_8_3, BitMask_usize_8_3> {
    match_and_explain: Some(MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::MatchAndExplainImpl_4dd5),
    describe: Some(MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::DescribeImpl_522b),
    get_describer: Some(MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::GetDescriberImpl_b2d1),
    shared_destroy: Some(SharedPayload_1889::internal_Destroy_SharedPayloadBase_ptr_ea2a4),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Node_ptr_GetVTable_4bb0_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_e823_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_dfd6),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_5aea),
        shared_destroy: Some(SharedPayload_c22c::internal_Destroy_SharedPayloadBase_ptr_dd27a),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_d07e_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_28ab_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_5d5a),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_30c0),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_bb91_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_1d72_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_f6c8),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_661a),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<
    MatcherBase_VTable<*mut Node, *mut Node>,
> = rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
    match_and_explain: Some(
        MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref,
    ),
    describe: Some(
        MatcherBase::<*mut Node, *mut Node>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref,
    ),
    get_describer: Some(
        MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Node_ptr_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Node_ptr_GetVTable_735d_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_1723_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_c32d),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_aaf0),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_454d_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_2530_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_b7a0),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_88a6),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_kVTable: rt::Const<
    MatcherBase_VTable<*mut Node, *mut Node>,
> = rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
    match_and_explain: Some(
        MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_ValuePolicy_EqMatcher_Node_ptr_1_plain,
    ),
    describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_ValuePolicy_EqMatcher_Node_ptr_1),
    get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_ValuePolicy_EqMatcher_Node_ptr_1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_Node_ptr_GetVTable_0c0b_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_3823),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_5097),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_4b9f),
        shared_destroy: Some(SharedPayload_c653::internal_Destroy_SharedPayloadBase_ptr_43673),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_8625_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_6151_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_1c29),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_ed5c),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_db9b_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_a8cc_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_4637),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_e3a1),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_GetVTable_c966_kVTable: rt::Const<MatcherBase_VTable<*mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*mut Node, *mut Node>::MatchAndExplainImpl_07d7_plain),
        describe: Some(MatcherBase::<*mut Node, *mut Node>::DescribeImpl_37e1),
        get_describer: Some(MatcherBase::<*mut Node, *mut Node>::GetDescriberImpl_1953),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TNode_UintPtrT_ref_GetVTable_faea_kVTable: rt::Const<MatcherBase_TNode_UintPtrT_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_UintPtrT_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_UintPtrT_ref::MatchAndExplainImpl_daeb),
        describe: Some(MatcherBase_TNode_UintPtrT_ref::DescribeImpl_9865),
        get_describer: Some(MatcherBase_TNode_UintPtrT_ref::GetDescriberImpl_be6a),
        shared_destroy: Some(SharedPayload::<unique_ptr_3617>::internal_Destroy_SharedPayloadBase_ptr_24724),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_usize_GetVTable_ValuePolicy_EqMatcher_usize_1_kVTable: rt::Const<
    MatcherBase_VTable<usize, usize>,
> = rt::Const::new(MatcherBase_VTable::<usize, usize> {
    match_and_explain: Some(MatcherBase::<usize, usize>::MatchAndExplainImpl_ValuePolicy_EqMatcher_usize_1_plain),
    describe: Some(MatcherBase::<usize, usize>::DescribeImpl_ValuePolicy_EqMatcher_usize_1),
    get_describer: Some(MatcherBase::<usize, usize>::GetDescriberImpl_ValuePolicy_EqMatcher_usize_1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_u32_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable: rt::Const<MatcherBase_VTable<u32, u32>> =
    rt::Const::new(MatcherBase_VTable::<u32, u32> {
        match_and_explain: Some(MatcherBase::<u32, u32>::MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain),
        describe: Some(MatcherBase::<u32, u32>::DescribeImpl_ValuePolicy_EqMatcher_u32_1),
        get_describer: Some(MatcherBase::<u32, u32>::GetDescriberImpl_ValuePolicy_EqMatcher_u32_1),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Local_Object_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<
    MatcherBase_Local_Object_VTable,
> = rt::Const::new(MatcherBase_Local_Object_VTable {
    match_and_explain: Some(
        MatcherBase_Local_Object::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref,
    ),
    describe: Some(MatcherBase_Local_Object::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref),
    get_describer: Some(
        MatcherBase_Local_Object::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_Local_Object_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_i32_ref_GetVTable_ValuePolicy_EqMatcher_i32_1_kVTable: rt::Const<
    MatcherBase_VTable<*const i32, i32>,
> = rt::Const::new(MatcherBase_VTable::<*const i32, i32> {
    match_and_explain: Some(
        MatcherBase::<*const i32, i32>::MatchAndExplainImpl_ValuePolicy_EqMatcher_i32_1_plain_MatcherBase_i32_ref_ref,
    ),
    describe: Some(MatcherBase::<*const i32, i32>::DescribeImpl_ValuePolicy_EqMatcher_i32_1_MatcherBase_i32_ref_ref),
    get_describer: Some(
        MatcherBase::<*const i32, i32>::GetDescriberImpl_ValuePolicy_EqMatcher_i32_1_MatcherBase_i32_ref_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_i32_ref_GetVTable_305a_kVTable: rt::Const<MatcherBase_VTable<*const i32, i32>> =
    rt::Const::new(MatcherBase_VTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::MatchAndExplainImpl_436a),
        describe: Some(MatcherBase::<*const i32, i32>::DescribeImpl_740e),
        get_describer: Some(MatcherBase::<*const i32, i32>::GetDescriberImpl_b288),
        shared_destroy: Some(SharedPayload_3718::internal_Destroy_SharedPayloadBase_ptr_37e60),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_d8e1_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>> = rt::Const::new(MatcherBase_VTable::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object> { match_and_explain: Some(MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref), describe: Some(MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref), get_describer: Some(MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_d8e1_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_MachineRepresentation_GetVTable_486a_kVTable: rt::Const<MatcherBase_VTable<u8, u8>> =
    rt::Const::new(MatcherBase_VTable::<u8, u8> {
        match_and_explain: Some(MatcherBase::<u8, u8>::MatchAndExplainImpl_921c_plain),
        describe: Some(MatcherBase::<u8, u8>::DescribeImpl_87b9),
        get_describer: Some(MatcherBase::<u8, u8>::GetDescriberImpl_c365),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_81dc_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>> = rt::Const::new(MatcherBase_VTable::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724> { match_and_explain: Some(MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_81dc_ref), describe: Some(MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::DescribeImpl_ValuePolicy_AnythingMatcher_1), get_describer: Some(MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_Uses_ref_GetVTable_40b4_kVTable: rt::Const<MatcherBase_VTable<*const Node_Uses, Node_Uses>> =
    rt::Const::new(MatcherBase_VTable::<*const Node_Uses, Node_Uses> {
        match_and_explain: Some(MatcherBase::<*const Node_Uses, Node_Uses>::MatchAndExplainImpl_0786),
        describe: Some(MatcherBase::<*const Node_Uses, Node_Uses>::DescribeImpl_08c7),
        get_describer: Some(MatcherBase::<*const Node_Uses, Node_Uses>::GetDescriberImpl_ce0d),
        shared_destroy: Some(SharedPayload_8aaf::internal_Destroy_SharedPayloadBase_ptr_36a87),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_usize_ref_GetVTable_ValuePolicy_EqMatcher_u32_1_kVTable: rt::Const<MatcherBase_VTable<*const usize, usize>> = rt::Const::new(MatcherBase_VTable::<*const usize, usize> { match_and_explain: Some(MatcherBase::<*const usize, usize>::MatchAndExplainImpl_ValuePolicy_EqMatcher_u32_1_plain_MatcherBase_usize_ref_ref), describe: Some(MatcherBase::<*const usize, usize>::DescribeImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_usize_ref_ref), get_describer: Some(MatcherBase::<*const usize, usize>::GetDescriberImpl_ValuePolicy_EqMatcher_u32_1_MatcherBase_usize_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_string_ref_GetVTable_5e53_kVTable: rt::Const<MatcherBase_VTable<*const string, string>> =
    rt::Const::new(MatcherBase_VTable::<*const string, string> {
        match_and_explain: Some(MatcherBase::<*const string, string>::MatchAndExplainImpl_489d),
        describe: Some(MatcherBase::<*const string, string>::DescribeImpl_0e54),
        get_describer: Some(MatcherBase::<*const string, string>::GetDescriberImpl_545c),
        shared_destroy: Some(SharedPayload_140d::internal_Destroy_SharedPayloadBase_ptr_d4976),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_string_ref_GetVTable_f7cf_kVTable: rt::Const<MatcherBase_VTable<*const string, string>> =
    rt::Const::new(MatcherBase_VTable::<*const string, string> {
        match_and_explain: Some(MatcherBase::<*const string, string>::MatchAndExplainImpl_5468),
        describe: Some(MatcherBase::<*const string, string>::DescribeImpl_26ff),
        get_describer: Some(MatcherBase::<*const string, string>::GetDescriberImpl_bc70),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_ref_GetVTable_4b40_kVTable: rt::Const<MatcherBase_VTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::MatchAndExplainImpl_7014_plain),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::DescribeImpl_138b),
        get_describer: Some(MatcherBase::<*const *mut Node, *mut Node>::GetDescriberImpl_3813),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_ref_GetVTable_ca26_kVTable: rt::Const<MatcherBase_VTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBase_VTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::MatchAndExplainImpl_41b7),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::DescribeImpl_7f56),
        get_describer: Some(MatcherBase::<*const *mut Node, *mut Node>::GetDescriberImpl_4eeb),
        shared_destroy: Some(SharedPayload_c653::internal_Destroy_SharedPayloadBase_ptr_43673),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Node_ptr_ref_GetVTable_ValuePolicy_EqMatcher_Node_ptr_1_kVTable: rt::Const<MatcherBase_VTable<*const *mut Node, *mut Node>> = rt::Const::new(MatcherBase_VTable::<*const *mut Node, *mut Node> { match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::MatchAndExplainImpl_ValuePolicy_EqMatcher_Node_ptr_1_plain_MatcherBase_Node_ptr_ref_ref), describe: Some(MatcherBase::<*const *mut Node, *mut Node>::DescribeImpl_ValuePolicy_EqMatcher_Node_ptr_1_MatcherBase_Node_ptr_ref_ref), get_describer: Some(MatcherBase::<*const *mut Node, *mut Node>::GetDescriberImpl_ValuePolicy_EqMatcher_Node_ptr_1_MatcherBase_Node_ptr_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_BitMask_u32_16_ref_GetVTable_1108_kVTable: rt::Const<
    MatcherBase_VTable<*const BitMask_u32_16, BitMask_u32_16>,
> = rt::Const::new(MatcherBase_VTable::<*const BitMask_u32_16, BitMask_u32_16> {
    match_and_explain: Some(MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::MatchAndExplainImpl_a1ae),
    describe: Some(MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::DescribeImpl_4fed),
    get_describer: Some(MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::GetDescriberImpl_7ffd),
    shared_destroy: Some(SharedPayload_bd61::internal_Destroy_SharedPayloadBase_ptr_3b1a2),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_unique_ptr_Task_ref_GetVTable_a609_kVTable: rt::Const<
    MatcherBase_VTable<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
> = rt::Const::new(MatcherBase_VTable::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    match_and_explain: Some(
        MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::MatchAndExplainImpl_a2ef,
    ),
    describe: Some(MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::DescribeImpl_0677),
    get_describer: Some(
        MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::GetDescriberImpl_9914,
    ),
    shared_destroy: Some(SharedPayload_551a::internal_Destroy_SharedPayloadBase_ptr_5c1a2),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_tuple_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const __Cr_tuple_ae173, __Cr_tuple_ae173>> = rt::Const::new(MatcherBase_VTable::<*const __Cr_tuple_ae173, __Cr_tuple_ae173> { match_and_explain: Some(MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_plain), describe: Some(MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_ref_ref), get_describer: Some(MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_u16_ref_GetVTable_ValuePolicy_EqMatcher_u16_1_kVTable: rt::Const<
    MatcherBase_VTable<*const u16, u16>,
> = rt::Const::new(MatcherBase_VTable::<*const u16, u16> {
    match_and_explain: Some(MatcherBase::<*const u16, u16>::MatchAndExplainImpl_ValuePolicy_EqMatcher_u16_1_plain),
    describe: Some(MatcherBase::<*const u16, u16>::DescribeImpl_ValuePolicy_EqMatcher_u16_1),
    get_describer: Some(MatcherBase::<*const u16, u16>::GetDescriberImpl_ValuePolicy_EqMatcher_u16_1),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_TNode_Smi_ref_GetVTable_d4f0_kVTable: rt::Const<MatcherBase_TNode_Smi_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_Smi_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_Smi_ref::MatchAndExplainImpl_b548),
        describe: Some(MatcherBase_TNode_Smi_ref::DescribeImpl_350a),
        get_describer: Some(MatcherBase_TNode_Smi_ref::GetDescriberImpl_4058),
        shared_destroy: Some(SharedPayload::<unique_ptr_6735>::internal_Destroy_SharedPayloadBase_ptr_86a8a),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_ExternalReference_GetVTable_28de_kVTable: rt::Const<
    MatcherBase_VTable<ExternalReference, ExternalReference>,
> = rt::Const::new(MatcherBase_VTable::<ExternalReference, ExternalReference> {
    match_and_explain: Some(MatcherBase::<ExternalReference, ExternalReference>::MatchAndExplainImpl_2c20_plain),
    describe: Some(MatcherBase::<ExternalReference, ExternalReference>::DescribeImpl_32bc),
    get_describer: Some(MatcherBase::<ExternalReference, ExternalReference>::GetDescriberImpl_3aa6),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_map_UseCounterFeature_i32_ref_GetVTable_b6cb_kVTable: rt::Const<
    MatcherBase_VTable<*const map_u32_i32, map_u32_i32>,
> = rt::Const::new(MatcherBase_VTable::<*const map_u32_i32, map_u32_i32> {
    match_and_explain: Some(MatcherBase::<*const map_u32_i32, map_u32_i32>::MatchAndExplainImpl_fc07),
    describe: Some(MatcherBase::<*const map_u32_i32, map_u32_i32>::DescribeImpl_b80b),
    get_describer: Some(MatcherBase::<*const map_u32_i32, map_u32_i32>::GetDescriberImpl_3039),
    shared_destroy: Some(SharedPayload_044f::internal_Destroy_SharedPayloadBase_ptr_28029),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_f32_GetVTable_ValuePolicy_EqMatcher_f32_1_kVTable: rt::Const<MatcherBase_VTable<f32, f32>> =
    rt::Const::new(MatcherBase_VTable::<f32, f32> {
        match_and_explain: Some(MatcherBase::<f32, f32>::MatchAndExplainImpl_ValuePolicy_EqMatcher_f32_1_plain),
        describe: Some(MatcherBase::<f32, f32>::DescribeImpl_ValuePolicy_EqMatcher_f32_1),
        get_describer: Some(MatcherBase::<f32, f32>::GetDescriberImpl_ValuePolicy_EqMatcher_f32_1),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_f32_GetVTable_2ab8_kVTable: rt::Const<MatcherBase_VTable<f32, f32>> =
    rt::Const::new(MatcherBase_VTable::<f32, f32> {
        match_and_explain: Some(MatcherBase::<f32, f32>::MatchAndExplainImpl_aed1),
        describe: Some(MatcherBase::<f32, f32>::DescribeImpl_23c8),
        get_describer: Some(MatcherBase::<f32, f32>::GetDescriberImpl_fb2c),
        shared_destroy: Some(SharedPayload_afc0::internal_Destroy_SharedPayloadBase_ptr_2f351),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_Inputs_ref_GetVTable_86bd_kVTable: rt::Const<
    MatcherBase_VTable<*const Node_Inputs, Node_Inputs>,
> = rt::Const::new(MatcherBase_VTable::<*const Node_Inputs, Node_Inputs> {
    match_and_explain: Some(MatcherBase::<*const Node_Inputs, Node_Inputs>::MatchAndExplainImpl_7a22),
    describe: Some(MatcherBase::<*const Node_Inputs, Node_Inputs>::DescribeImpl_fe3c),
    get_describer: Some(MatcherBase::<*const Node_Inputs, Node_Inputs>::GetDescriberImpl_980a),
    shared_destroy: Some(SharedPayload_60af::internal_Destroy_SharedPayloadBase_ptr_d4e49),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_const_CallDescriptor_ptr_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const CallDescriptor, *const CallDescriptor>> = rt::Const::new(MatcherBase_VTable::<*const CallDescriptor, *const CallDescriptor> { match_and_explain: Some(MatcherBase::<*const CallDescriptor, *const CallDescriptor>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref), describe: Some(MatcherBase::<*const CallDescriptor, *const CallDescriptor>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref), get_describer: Some(MatcherBase::<*const CallDescriptor, *const CallDescriptor>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_const_CallDescriptor_ptr_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_c2c4_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_VTable<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>> = rt::Const::new(MatcherBase_VTable::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82> { match_and_explain: Some(MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref), describe: Some(MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref), get_describer: Some(MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_c2c4_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_tuple_GCConfig_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<MatcherBase_tuple_GCConfig_ref_VTable> = rt::Const::new(MatcherBase_tuple_GCConfig_ref_VTable { match_and_explain: Some(MatcherBase_tuple_GCConfig_ref::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref), describe: Some(MatcherBase_tuple_GCConfig_ref::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref), get_describer: Some(MatcherBase_tuple_GCConfig_ref::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_GCConfig_ref_ref), shared_destroy: None, _of: std::marker::PhantomData });

pub static MatcherBase_i32_GetVTable_ValuePolicy_EqMatcher_i32_1_kVTable: rt::Const<MatcherBase_VTable<i32, i32>> =
    rt::Const::new(MatcherBase_VTable::<i32, i32> {
        match_and_explain: Some(MatcherBase::<i32, i32>::MatchAndExplainImpl_ValuePolicy_EqMatcher_i32_1_plain),
        describe: Some(MatcherBase::<i32, i32>::DescribeImpl_ValuePolicy_EqMatcher_i32_1),
        get_describer: Some(MatcherBase::<i32, i32>::GetDescriberImpl_ValuePolicy_EqMatcher_i32_1),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_TNode_IntPtrT_ref_GetVTable_e646_kVTable: rt::Const<MatcherBase_TNode_IntPtrT_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_IntPtrT_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_IntPtrT_ref::MatchAndExplainImpl_a853),
        describe: Some(MatcherBase_TNode_IntPtrT_ref::DescribeImpl_2fbe),
        get_describer: Some(MatcherBase_TNode_IntPtrT_ref::GetDescriberImpl_23d8),
        shared_destroy: Some(SharedPayload::<unique_ptr_9360>::internal_Destroy_SharedPayloadBase_ptr_c6aa0),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_f64_ref_GetVTable_9daf_kVTable: rt::Const<MatcherBase_VTable<*const f64, f64>> =
    rt::Const::new(MatcherBase_VTable::<*const f64, f64> {
        match_and_explain: Some(MatcherBase::<*const f64, f64>::MatchAndExplainImpl_b5a4),
        describe: Some(MatcherBase::<*const f64, f64>::DescribeImpl_7613),
        get_describer: Some(MatcherBase::<*const f64, f64>::GetDescriberImpl_15f3),
        shared_destroy: Some(SharedPayload_3406::internal_Destroy_SharedPayloadBase_ptr_2e868),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_f64_ref_GetVTable_ValuePolicy_EqMatcher_f64_1_kVTable: rt::Const<
    MatcherBase_VTable<*const f64, f64>,
> = rt::Const::new(MatcherBase_VTable::<*const f64, f64> {
    match_and_explain: Some(
        MatcherBase::<*const f64, f64>::MatchAndExplainImpl_ValuePolicy_EqMatcher_f64_1_plain_MatcherBase_f64_ref_ref,
    ),
    describe: Some(MatcherBase::<*const f64, f64>::DescribeImpl_ValuePolicy_EqMatcher_f64_1_MatcherBase_f64_ref_ref),
    get_describer: Some(
        MatcherBase::<*const f64, f64>::GetDescriberImpl_ValuePolicy_EqMatcher_f64_1_MatcherBase_f64_ref_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_TNode_Uint32T_ref_GetVTable_fb7c_kVTable: rt::Const<MatcherBase_TNode_Uint32T_ref_VTable> =
    rt::Const::new(MatcherBase_TNode_Uint32T_ref_VTable {
        match_and_explain: Some(MatcherBase_TNode_Uint32T_ref::MatchAndExplainImpl_c174),
        describe: Some(MatcherBase_TNode_Uint32T_ref::DescribeImpl_de74),
        get_describer: Some(MatcherBase_TNode_Uint32T_ref::GetDescriberImpl_22b4),
        shared_destroy: Some(SharedPayload::<unique_ptr_13c8>::internal_Destroy_SharedPayloadBase_ptr_b2ab7),
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_NumberOperationHint_GetVTable_5c42_kVTable: rt::Const<MatcherBase_VTable<u8, u8>> =
    rt::Const::new(MatcherBase_VTable::<u8, u8> {
        match_and_explain: Some(MatcherBase::<u8, u8>::MatchAndExplainImpl_a06e_plain),
        describe: Some(MatcherBase::<u8, u8>::DescribeImpl_a8db),
        get_describer: Some(MatcherBase::<u8, u8>::GetDescriberImpl_e164),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static MatcherBase_tuple_f64_ref_GetVTable_ValuePolicy_AnythingMatcher_1_kVTable: rt::Const<
    MatcherBase_tuple_f64_ref_VTable,
> = rt::Const::new(MatcherBase_tuple_f64_ref_VTable {
    match_and_explain: Some(
        MatcherBase_tuple_f64_ref::MatchAndExplainImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref,
    ),
    describe: Some(MatcherBase_tuple_f64_ref::DescribeImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref),
    get_describer: Some(
        MatcherBase_tuple_f64_ref::GetDescriberImpl_ValuePolicy_AnythingMatcher_1_MatcherBase_tuple_f64_ref_ref,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static MatcherBase_span_const_i32_ref_GetVTable_08cc_kVTable: rt::Const<MatcherBase_span_const_i32_ref_VTable> = rt::Const::new(MatcherBase_span_const_i32_ref_VTable { match_and_explain: Some(MatcherBase_span_const_i32_ref::MatchAndExplainImpl_4f5f), describe: Some(MatcherBase_span_const_i32_ref::DescribeImpl_04f4), get_describer: Some(MatcherBase_span_const_i32_ref::GetDescriberImpl_2da8), shared_destroy: Some(SharedPayload::<__Cr_unique_ptr_b9cf3<MatcherInterface_span_const_i32_ref>>::internal_Destroy_SharedPayloadBase_ptr_33d69), _of: std::marker::PhantomData });

pub static MatcherBase_vector_u8_ref_GetVTable_32f2_kVTable: rt::Const<
    MatcherBase_VTable<*const vector_JsType, vector_JsType>,
> = rt::Const::new(MatcherBase_VTable::<*const vector_JsType, vector_JsType> {
    match_and_explain: Some(MatcherBase::<*const vector_JsType, vector_JsType>::MatchAndExplainImpl_4b47),
    describe: Some(MatcherBase::<*const vector_JsType, vector_JsType>::DescribeImpl_1d31),
    get_describer: Some(MatcherBase::<*const vector_JsType, vector_JsType>::GetDescriberImpl_6e3d),
    shared_destroy: Some(SharedPayload_2378::internal_Destroy_SharedPayloadBase_ptr_7c7e3),
    _of: std::marker::PhantomData,
});

impl MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_string_ref(m: *mut MatcherBase<*const string, string>, arg: *const EqMatcher<string>) {
        let p_1 =
            rt::operator_new(size_of::<SharedPayload<EqMatcher<string>>>()) as *mut SharedPayload<EqMatcher<string>>;
        SharedPayload::<EqMatcher<string>>::internal_ctor_EqMatcher_string_ref_83400(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

impl MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0 {
    #[inline]
    pub unsafe fn Init_EqMatcher_FieldAccess(
        m: *mut MatcherBase<FieldAccess, FieldAccess>,
        arg: *mut EqMatcher<FieldAccess>,
    ) {
        *(*m).buffer_.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<FieldAccess>>>())
                as *mut SharedPayload<EqMatcher<FieldAccess>>,
            SharedPayload::<EqMatcher<FieldAccess>>::new_EqMatcher_FieldAccess_ref(arg),
        ) as *mut SharedPayloadBase;
    }
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
impl rt::Destroy for Matcher<*const *mut i8, *mut i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut i8, *mut i8>) {
        Matcher::<*const *mut i8, *mut i8>::testing_dtor_210fe(this)
    }
}

pub static Matcher_i8_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_i8_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_i8_ptr_ref_vtable {
            destroy: Matcher::<*const *mut i8, *mut i8>::testing_dtor_210fe,
            delete: |p0| unsafe {
                Matcher::<*const *mut i8, *mut i8>::testing_dtor_210fe(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::internal_DescribeTo_ostream_ptr_const_ae6e7(
                    p0 as *const MatcherBase<*const *mut i8, *mut i8>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::internal_DescribeNegationTo_ostream_ptr_const_f8a64(
                    p0 as *const MatcherBase<*const *mut i8, *mut i8>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const *mut i8, *mut i8> {
    #[inline]
    pub unsafe fn testing_dtor_210fe(this: *mut Self) {
        MatcherBase::<*const *mut i8, *mut i8>::internal_dtor_dd318(this as *mut MatcherBase<*const *mut i8, *mut i8>);
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn ctor_MatcherInterface_i8_ptr_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const *mut i8>,
    ) {
        MatcherBase::<*const *mut i8, *mut i8>::ctor_i8_ptr_ref(
            this as *mut MatcherBase<*const *mut i8, *mut i8>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_i8_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const EmbedderStackState, EmbedderStackState>) {
        Matcher::<*const EmbedderStackState, EmbedderStackState>::testing_dtor_22e45(this)
    }
}

pub static Matcher_EmbedderStackState_ref_VTABLE: rt::Const<(rt::VTable<Matcher_EmbedderStackState_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_EmbedderStackState_ref_vtable {
            destroy: Matcher::<*const EmbedderStackState, EmbedderStackState>::testing_dtor_22e45,
            delete: |p0| unsafe {
                Matcher::<*const EmbedderStackState, EmbedderStackState>::testing_dtor_22e45(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_de347(
                    p0 as *const MatcherBase<*const i32, i32>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_182af(
                    p0 as *const MatcherBase<*const i32, i32>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline]
    pub unsafe fn new_Matcher_EmbedderStackState_ref_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_MatcherBase_EmbedderStackState_ref_ref(
                p1 as *const MatcherBase<*const i32, i32>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_22e45(this: *mut Self) {
        MatcherBase::<*const i32, i32>::internal_dtor_3094a(this as *mut MatcherBase<*const i32, i32>);
    }

    /// NOLINT
    #[inline]
    pub unsafe fn ctor_90d3(this: *mut Self, m: *mut EqMatcher<i32>) {
        MatcherBase::<*const i32, i32>::ctor_4a1f(this as *mut MatcherBase<*const i32, i32>, m);
        (*this).base.base.vptr = &raw const Matcher_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_CALL(foo, Bar(5)) instead of EXPECT_CALL(foo, Bar(Eq(5))) sometimes
    /// NOLINT
    /// Constructs a Matcher<T> from a 'value' of type T. The constructed
    /// matcher matches any value that's equal to 'value'.
    pub unsafe fn ctor_EmbedderStackState_ref(this: *mut Self, value: EmbedderStackState) {
        *(this as *mut MatcherBase<*const i32, i32>) = MatcherBase::<*const i32, i32>::internal_new_e1117();
        (*this).base.base.vptr = &raw const Matcher_EmbedderStackState_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<i32>);
            rt::temp!(t_1, Self);
            Self::ctor_90d3(t_1.p(), {
                t_2 = Eq::<EmbedderStackState>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const f64, f64>) { Matcher::<*const f64, f64>::testing_dtor_d3a49(this) }
}

pub static Matcher_f64_ref_VTABLE: rt::Const<(rt::VTable<Matcher_f64_ref_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_f64_ref_vtable {
        destroy: Matcher::<*const f64, f64>::testing_dtor_d3a49,
        delete: |p0| unsafe {
            Matcher::<*const f64, f64>::testing_dtor_d3a49(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const f64, f64>::internal_DescribeTo_ostream_ptr_const_d5e98(
                p0 as *const MatcherBase<*const f64, f64>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const f64, f64>::internal_DescribeNegationTo_ostream_ptr_const_72d31(
                p0 as *const MatcherBase<*const f64, f64>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const f64, f64> {
    #[inline]
    pub unsafe fn testing_dtor_d3a49(this: *mut Self) {
        MatcherBase::<*const f64, f64>::internal_dtor_31979(this as *mut MatcherBase<*const f64, f64>);
    }

    #[inline]
    pub unsafe fn testing_ctor_MatcherInterface_f64_ref_ptr_f3dc0(
        this: *mut Self,
        impl_: *const MatcherInterface<*const f64>,
    ) {
        MatcherBase::<*const f64, f64>::internal_ctor_f64_ref_MatcherInterface_f64_ref_ptr_269_52cff(
            this as *mut MatcherBase<*const f64, f64>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_f64_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_475_d8d1c(this: *mut Self, m: *mut EqMatcher<f64>) {
        MatcherBase::<*const f64, f64>::internal_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_276_e9623(
            this as *mut MatcherBase<*const f64, f64>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_f64_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_f64_ref(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<*const f64, f64>) = MatcherBase::<*const f64, f64>::internal_new_55286();
        (*this).base.base.vptr = &raw const Matcher_f64_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<f64>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_475_d8d1c(t_1.p(), {
                t_2 = Eq::<f64>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_i32_ref {
    pub base: MatcherBase<*const i32, i32>,
}

impl rt::Destroy for Matcher_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_i32_ref) { Matcher_i32_ref::dtor(this) }
}

pub static Matcher_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_vtable<*const i32, Matcher_i32_ref>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vtable::<*const i32, Matcher_i32_ref> {
            destroy: Matcher_i32_ref::dtor,
            delete: |p0| unsafe {
                Matcher_i32_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_f1b5c(
                    p0 as *const MatcherBase<*const i32, i32>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_16acd(
                    p0 as *const MatcherBase<*const i32, i32>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_i32_ref {
    #[inline]
    pub unsafe fn testing_new_Matcher_i32_ref_ref_4d3db(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::internal_new_MatcherBase_i32_ref_ref_43531(
                p1 as *const MatcherBase<*const i32, i32>,
            ),
        };
        this.base.base.vptr = &raw const Matcher_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_i32_ref_ref_29131(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::internal_new_MatcherBase_i32_ref_ref_ca20e(
                p1 as *mut MatcherBase<*const i32, i32>,
            ),
        };
        this.base.base.vptr = &raw const Matcher_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<*const i32, i32>::op_assign(
            this as *mut MatcherBase<*const i32, i32>,
            p1 as *mut MatcherBase<*const i32, i32>,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<*const i32, i32>::internal_dtor_2d0fa(this as *mut MatcherBase<*const i32, i32>);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_i32_ref_ptr(this: *mut Self, impl_: *const MatcherInterface<*const i32>) {
        MatcherBase::<*const i32, i32>::ctor_i32_ref(this as *mut MatcherBase<*const i32, i32>, impl_);
        (*this).base.base.vptr = &raw const Matcher_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_i32_void(this: *mut Self, m: *mut EqMatcher<i32>) {
        MatcherBase::<*const i32, i32>::internal_ctor_EqMatcher_i32_void_EqMatcher_i32_ref_276_523fa(
            this as *mut MatcherBase<*const i32, i32>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<*const i32, i32>) = MatcherBase::<*const i32, i32>::internal_new_0e782();
        (*this).base.base.vptr = &raw const Matcher_i32_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<i32>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_i32_void(t_1.p(), {
                t_2 = Eq::<i32>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*const map_u32_i32, map_u32_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const map_u32_i32, map_u32_i32>) {
        Matcher::<*const map_u32_i32, map_u32_i32>::testing_dtor_23447(this)
    }
}

pub static Matcher_map_UseCounterFeature_i32_ref_VTABLE: rt::Const<(
    rt::VTable<Matcher_map_UseCounterFeature_i32_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_map_UseCounterFeature_i32_ref_vtable {
        destroy: Matcher::<*const map_u32_i32, map_u32_i32>::testing_dtor_23447,
        delete: |p0| unsafe {
            Matcher::<*const map_u32_i32, map_u32_i32>::testing_dtor_23447(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_DescribeTo_ostream_ptr_const_28e67(
                p0 as *const MatcherBase<*const map_u32_i32, map_u32_i32>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_DescribeNegationTo_ostream_ptr_const_346bd(
                p0 as *const MatcherBase<*const map_u32_i32, map_u32_i32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const map_u32_i32, map_u32_i32> {
    #[inline]
    pub unsafe fn testing_dtor_23447(this: *mut Self) {
        MatcherBase::<*const map_u32_i32, map_u32_i32>::internal_dtor_c2557(
            this as *mut MatcherBase<*const map_u32_i32, map_u32_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_map_UseCounterFeature_i32_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const map_u32_i32>,
    ) {
        MatcherBase::<*const map_u32_i32, map_u32_i32>::ctor_map_UseCounterFeature_i32_ref(
            this as *mut MatcherBase<*const map_u32_i32, map_u32_i32>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_map_UseCounterFeature_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_f37d {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_f37d) { Matcher_f37d::testing_dtor_b1ba0(this) }
}

pub static Matcher_f37d_VTABLE: rt::Const<(rt::VTable<Matcher_f37d_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_f37d_vtable {
        destroy: Matcher_f37d::testing_dtor_b1ba0,
        delete: |p0| unsafe {
            Matcher_f37d::testing_dtor_b1ba0(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase_dd2b::internal_DescribeTo_ostream_ptr_const_5fda6(p0 as *const MatcherBase_dd2b, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase_dd2b::internal_DescribeNegationTo_ostream_ptr_const_ec1fd(p0 as *const MatcherBase_dd2b, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher_f37d {
    #[inline]
    pub unsafe fn new_Matcher_f37d_ref(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase_dd2b::new_MatcherBase_dd2b_ref(p1 as *mut MatcherBase_dd2b),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_f37d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_b1ba0(this: *mut Self) {
        MatcherBase_dd2b::internal_dtor_7b15f(this as *mut MatcherBase_dd2b);
    }

    #[inline]
    pub unsafe fn ctor_2ac0(this: *mut Self, m: *mut EqMatcher_pair_const_UseCounterFeature_i32) {
        MatcherBase_dd2b::ctor_4dae(this as *mut MatcherBase_dd2b, m);
        (*this).base.base.vptr = &raw const Matcher_f37d_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_pair_const_UseCounterFeature_i32_ref(this: *mut Self, value: pair<u32, i32>) {
        *(this as *mut MatcherBase_dd2b) = MatcherBase_dd2b::internal_new_a5613();
        (*this).base.base.vptr = &raw const Matcher_f37d_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher_pair_const_UseCounterFeature_i32);
            rt::temp!(t_1, Self);
            Self::ctor_2ac0(t_1.p(), {
                t_2 = Eq::<pair<u32, i32>>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_span_const_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_span_const_i32_ref) { Matcher_span_const_i32_ref::testing_dtor_205bd(this) }
}

pub static Matcher_span_const_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_span_const_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_span_const_i32_ref_vtable {
            destroy: Matcher_span_const_i32_ref::testing_dtor_205bd,
            delete: |p0| unsafe {
                Matcher_span_const_i32_ref::testing_dtor_205bd(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_span_const_i32_ref::internal_DescribeTo_ostream_ptr_const_aa0d2(
                    p0 as *const MatcherBase_span_const_i32_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_span_const_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_4258d(
                    p0 as *const MatcherBase_span_const_i32_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_span_const_i32_ref {
    #[inline]
    pub unsafe fn testing_dtor_205bd(this: *mut Self) {
        MatcherBase_span_const_i32_ref::internal_dtor_1604d(this as *mut MatcherBase_span_const_i32_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_span_const_i32_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface_span_const_i32_ref,
    ) {
        MatcherBase_span_const_i32_ref::ctor_span_const_i32_ref(this as *mut MatcherBase_span_const_i32_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_span_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_span_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_span_i32_ref) { Matcher_span_i32_ref::testing_dtor_eb854(this) }
}

pub static Matcher_span_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_span_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_span_i32_ref_vtable {
            destroy: Matcher_span_i32_ref::testing_dtor_eb854,
            delete: |p0| unsafe {
                Matcher_span_i32_ref::testing_dtor_eb854(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_span_i32_ref::internal_DescribeTo_ostream_ptr_const_b0c5f(
                    p0 as *const MatcherBase_span_i32_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_span_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_93435(
                    p0 as *const MatcherBase_span_i32_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_span_i32_ref {
    #[inline]
    pub unsafe fn testing_dtor_eb854(this: *mut Self) {
        MatcherBase_span_i32_ref::internal_dtor_82114(this as *mut MatcherBase_span_i32_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_span_i32_ref_ptr(this: *mut Self, impl_: *const MatcherInterface_span_i32_ref) {
        MatcherBase_span_i32_ref::ctor_span_i32_ref(this as *mut MatcherBase_span_i32_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_span_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_ref_vtable>,)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_ref_vtable {
            destroy: Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9,
            delete: |p0| unsafe {
                Matcher::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::testing_dtor_7cfb9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeTo_ostream_ptr_const_585a3(
                    p0 as *const MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_DescribeNegationTo_ostream_ptr_const_cc30d(p0 as *const MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Matcher<*const __Cr_tuple_ae173, __Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn testing_dtor_7cfb9(this: *mut Self) {
        MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_dtor_7f7f0(
            this as *mut MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_08a46(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const __Cr_tuple_ae173, __Cr_tuple_ae173>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_44998(this as *mut MatcherBase<*const __Cr_tuple_ae173, __Cr_tuple_ae173>, m);
        (*this).base.base.vptr = &raw const Matcher_tuple_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher_tuple_EmbedderStackState_ref {
    #[inline]
    pub unsafe fn testing_dtor_47881(this: *mut Self) {
        MatcherBase_tuple_EmbedderStackState_ref::internal_dtor_dddd5(
            this as *mut MatcherBase_tuple_EmbedderStackState_ref,
        );
    }
}

pub static Matcher_tuple_GCConfig_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_GCConfig_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_GCConfig_ref_vtable {
            destroy: Matcher_tuple_GCConfig_ref::testing_dtor_30331,
            delete: |p0| unsafe {
                Matcher_tuple_GCConfig_ref::testing_dtor_30331(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_tuple_GCConfig_ref::internal_DescribeTo_ostream_ptr_const_dc25b(
                    p0 as *const MatcherBase_tuple_GCConfig_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_tuple_GCConfig_ref::internal_DescribeNegationTo_ostream_ptr_const_7ceb4(
                    p0 as *const MatcherBase_tuple_GCConfig_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_tuple_GCConfig_ref {
    #[inline]
    pub unsafe fn testing_dtor_30331(this: *mut Self) {
        MatcherBase_tuple_GCConfig_ref::internal_dtor_15675(this as *mut MatcherBase_tuple_GCConfig_ref);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_c2640(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_tuple_GCConfig_ref::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_c9e94(
            this as *mut MatcherBase_tuple_GCConfig_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_tuple_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_f64_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_f64_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_f64_ref_vtable {
            destroy: Matcher_tuple_f64_ref::testing_dtor_304d1,
            delete: |p0| unsafe {
                Matcher_tuple_f64_ref::testing_dtor_304d1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_tuple_f64_ref::internal_DescribeTo_ostream_ptr_const_29c8a(
                    p0 as *const MatcherBase_tuple_f64_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_tuple_f64_ref::internal_DescribeNegationTo_ostream_ptr_const_778ab(
                    p0 as *const MatcherBase_tuple_f64_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_tuple_f64_ref {
    #[inline]
    pub unsafe fn testing_dtor_304d1(this: *mut Self) {
        MatcherBase_tuple_f64_ref::internal_dtor_e7498(this as *mut MatcherBase_tuple_f64_ref);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_457f2(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_tuple_f64_ref::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_388ed(
            this as *mut MatcherBase_tuple_f64_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_tuple_f64_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const tuple_122e, tuple_122e> {
    #[inline]
    pub unsafe fn testing_dtor_2b372(this: *mut Self) {
        MatcherBase::<*const tuple_122e, tuple_122e>::internal_dtor_41829(
            this as *mut MatcherBase<*const tuple_122e, tuple_122e>,
        );
    }
}

pub static Matcher_d043_VTABLE: rt::Const<(rt::VTable<Matcher_d043_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_d043_vtable {
        destroy: Matcher::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::testing_dtor_3e10f,
        delete: |p0| unsafe {
            Matcher::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::testing_dtor_3e10f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeTo_ostream_ptr_const_bcc0f(p0 as *const MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_DescribeNegationTo_ostream_ptr_const_0e8e7(p0 as *const MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724> {
    #[inline]
    pub unsafe fn testing_dtor_3e10f(this: *mut Self) {
        MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_dtor_fea09(
            this as *mut MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_7d703(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_988b8(this as *mut MatcherBase<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>, m);
        (*this).base.base.vptr = &raw const Matcher_d043_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d> {
    #[inline]
    pub unsafe fn testing_dtor_fb8cc(this: *mut Self) {
        MatcherBase::<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>::internal_dtor_37ac7(
            this as *mut MatcherBase<*const tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_cb6d>,
        );
    }
}

pub static Matcher_tuple_usize_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_usize_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_usize_ref_vtable {
            destroy: Matcher_tuple_usize_ref::testing_dtor_4dbf1,
            delete: |p0| unsafe {
                Matcher_tuple_usize_ref::testing_dtor_4dbf1(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_tuple_usize_ref::internal_DescribeTo_ostream_ptr_const_18a97(
                    p0 as *const MatcherBase_tuple_usize_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_tuple_usize_ref::internal_DescribeNegationTo_ostream_ptr_const_86877(
                    p0 as *const MatcherBase_tuple_usize_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_tuple_usize_ref {
    #[inline]
    pub unsafe fn testing_dtor_4dbf1(this: *mut Self) {
        MatcherBase_tuple_usize_ref::internal_dtor_77d1c(this as *mut MatcherBase_tuple_usize_ref);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_36f54(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_tuple_usize_ref::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_30a46(
            this as *mut MatcherBase_tuple_usize_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_tuple_usize_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_Isolate_ptr_u32_ref_VTABLE: rt::Const<
    (rt::VTable<Matcher_tuple_Isolate_ptr_u32_ref_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_tuple_Isolate_ptr_u32_ref_vtable {
        destroy: Matcher::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::testing_dtor_e10b4,
        delete: |p0| unsafe {
            Matcher::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::testing_dtor_e10b4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeTo_ostream_ptr_const_f5465(p0 as *const MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_DescribeNegationTo_ostream_ptr_const_0f919(p0 as *const MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32> {
    #[inline]
    pub unsafe fn testing_dtor_e10b4(this: *mut Self) {
        MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_dtor_c9237(
            this as *mut MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_30be6(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_004ec(this as *mut MatcherBase<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>, m);
        (*this).base.base.vptr = &raw const Matcher_tuple_Isolate_ptr_u32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_aa53_VTABLE: rt::Const<(rt::VTable<Matcher_aa53_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_aa53_vtable {
        destroy: Matcher::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::testing_dtor_7babf,
        delete: |p0| unsafe {
            Matcher::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::testing_dtor_7babf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeTo_ostream_ptr_const_9bfc8(p0 as *const MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_DescribeNegationTo_ostream_ptr_const_9a3dd(p0 as *const MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object> {
    #[inline]
    pub unsafe fn testing_dtor_7babf(this: *mut Self) {
        MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_dtor_4b3a4(
            this as *mut MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_2cc46(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_921a4(this as *mut MatcherBase<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>, m);
        (*this).base.base.vptr = &raw const Matcher_aa53_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_5065_VTABLE: rt::Const<(rt::VTable<Matcher_5065_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_5065_vtable {
        destroy: Matcher::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::testing_dtor_703be,
        delete: |p0| unsafe {
            Matcher::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::testing_dtor_703be(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeTo_ostream_ptr_const_bba47(p0 as *const MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_DescribeNegationTo_ostream_ptr_const_0d7b0(p0 as *const MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82> {
    #[inline]
    pub unsafe fn testing_dtor_703be(this: *mut Self) {
        MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_dtor_a61bc(
            this as *mut MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_5d6b7(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_80a9d(this as *mut MatcherBase<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>, m);
        (*this).base.base.vptr = &raw const Matcher_5065_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_Isolate_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_Isolate_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_Isolate_ptr_ref_vtable {
            destroy: Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf,
            delete: |p0| unsafe {
                Matcher_tuple_Isolate_ptr_ref::testing_dtor_15daf(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeTo_ostream_ptr_const_a5e11(
                    p0 as *const MatcherBase_tuple_Isolate_ptr_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_tuple_Isolate_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_fe205(
                    p0 as *const MatcherBase_tuple_Isolate_ptr_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_tuple_Isolate_ptr_ref {
    #[inline]
    pub unsafe fn testing_dtor_15daf(this: *mut Self) {
        MatcherBase_tuple_Isolate_ptr_ref::internal_dtor_484b2(this as *mut MatcherBase_tuple_Isolate_ptr_ref);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_1cae1(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_tuple_Isolate_ptr_ref::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_99f4c(
            this as *mut MatcherBase_tuple_Isolate_ptr_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_tuple_Isolate_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn> {
    #[inline]
    pub unsafe fn testing_dtor_22cb9(this: *mut Self) {
        MatcherBase::<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>::internal_dtor_0d7bf(
            this as *mut MatcherBase<*const tuple_FunctionRef_fn, tuple_FunctionRef_fn>,
        );
    }
}

impl Matcher<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32> {
    #[inline]
    pub unsafe fn testing_dtor_3c9e3(this: *mut Self) {
        MatcherBase::<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>::internal_dtor_559f6(
            this as *mut MatcherBase<*const tuple_Node_ptr_Node_ptr_u32, tuple_Node_ptr_Node_ptr_u32>,
        );
    }
}

pub static Matcher_ce2f_VTABLE: rt::Const<(rt::VTable<Matcher_ce2f_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_ce2f_vtable {
        destroy: Matcher::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::testing_dtor_69564,
        delete: |p0| unsafe {
            Matcher::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::testing_dtor_69564(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeTo_ostream_ptr_const_13f85(
                p0 as *const MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_DescribeNegationTo_ostream_ptr_const_fb32e(p0 as *const MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a> {
    #[inline]
    pub unsafe fn testing_dtor_69564(this: *mut Self) {
        MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_dtor_937aa(
            this as *mut MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_7c6fd(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_6ee6f(this as *mut MatcherBase<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>, m);
        (*this).base.base.vptr = &raw const Matcher_ce2f_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_Node_ptr_Node_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<Matcher_tuple_Node_ptr_Node_ptr_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_tuple_Node_ptr_Node_ptr_ref_vtable {
        destroy: Matcher::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::testing_dtor_2fe73,
        delete: |p0| unsafe {
            Matcher::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::testing_dtor_2fe73(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeTo_ostream_ptr_const_7d3e3(p0 as *const MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_DescribeNegationTo_ostream_ptr_const_879a6(p0 as *const MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr> {
    #[inline]
    pub unsafe fn testing_dtor_2fe73(this: *mut Self) {
        MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_dtor_a0bad(
            this as *mut MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_3e647(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_b29b2(this as *mut MatcherBase<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>, m);
        (*this).base.base.vptr = &raw const Matcher_tuple_Node_ptr_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static Matcher_tuple_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_tuple_Node_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_tuple_Node_ptr_ref_vtable {
            destroy: Matcher_tuple_Node_ptr_ref::testing_dtor_861ee,
            delete: |p0| unsafe {
                Matcher_tuple_Node_ptr_ref::testing_dtor_861ee(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_tuple_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_b16c7(
                    p0 as *const MatcherBase_tuple_Node_ptr_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_tuple_Node_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_00860(
                    p0 as *const MatcherBase_tuple_Node_ptr_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_tuple_Node_ptr_ref {
    #[inline]
    pub unsafe fn testing_dtor_861ee(this: *mut Self) {
        MatcherBase_tuple_Node_ptr_ref::internal_dtor_ee1d1(this as *mut MatcherBase_tuple_Node_ptr_ref);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_4e81b(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_tuple_Node_ptr_ref::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_0085d(
            this as *mut MatcherBase_tuple_Node_ptr_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_tuple_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>) {
        Matcher::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bf422(this)
    }
}

pub static Matcher_unique_ptr_Task_ref_VTABLE: rt::Const<(rt::VTable<Matcher_unique_ptr_Task_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_unique_ptr_Task_ref_vtable {
            destroy: Matcher::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bf422,
            delete: |p0| unsafe {
                Matcher::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bf422(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeTo_ostream_ptr_const_bbb84(p0 as *const MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeNegationTo_ostream_ptr_const_e5236(p0 as *const MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn testing_dtor_bf422(this: *mut Self) {
        MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_6b01b(
            this as *mut MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_unique_ptr_Task_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>,
    ) {
        MatcherBase::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::ctor_unique_ptr_Task_ref(
            this as *mut MatcherBase<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_unique_ptr_Task_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const unordered_set_string, unordered_set_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const unordered_set_string, unordered_set_string>) {
        Matcher::<*const unordered_set_string, unordered_set_string>::testing_dtor_882a6(this)
    }
}

pub static Matcher_unordered_set_string_ref_VTABLE: rt::Const<(rt::VTable<Matcher_unordered_set_string_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_unordered_set_string_ref_vtable {
            destroy: Matcher::<*const unordered_set_string, unordered_set_string>::testing_dtor_882a6,
            delete: |p0| unsafe {
                Matcher::<*const unordered_set_string, unordered_set_string>::testing_dtor_882a6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_DescribeTo_ostream_ptr_const_2cf3b(p0 as *const MatcherBase<*const unordered_set_string, unordered_set_string>, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_DescribeNegationTo_ostream_ptr_const_e118c(p0 as *const MatcherBase<*const unordered_set_string, unordered_set_string>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const unordered_set_string, unordered_set_string> {
    #[inline]
    pub unsafe fn testing_dtor_882a6(this: *mut Self) {
        MatcherBase::<*const unordered_set_string, unordered_set_string>::internal_dtor_6e764(
            this as *mut MatcherBase<*const unordered_set_string, unordered_set_string>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_unordered_set_string_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const unordered_set_string>,
    ) {
        MatcherBase::<*const unordered_set_string, unordered_set_string>::ctor_unordered_set_string_ref(
            this as *mut MatcherBase<*const unordered_set_string, unordered_set_string>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_unordered_set_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const vector_i32, vector_i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const vector_i32, vector_i32>) {
        Matcher::<*const vector_i32, vector_i32>::testing_dtor_b6d79(this)
    }
}

pub static Matcher_vector_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_vector_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vector_i32_ref_vtable {
            destroy: Matcher::<*const vector_i32, vector_i32>::testing_dtor_b6d79,
            delete: |p0| unsafe {
                Matcher::<*const vector_i32, vector_i32>::testing_dtor_b6d79(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_i32, vector_i32>::internal_DescribeTo_ostream_ptr_const_a61f3(
                    p0 as *const MatcherBase<*const vector_i32, vector_i32>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_i32, vector_i32>::internal_DescribeNegationTo_ostream_ptr_const_8c59d(
                    p0 as *const MatcherBase<*const vector_i32, vector_i32>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const vector_i32, vector_i32> {
    #[inline]
    pub unsafe fn testing_dtor_b6d79(this: *mut Self) {
        MatcherBase::<*const vector_i32, vector_i32>::internal_dtor_9ac8d(
            this as *mut MatcherBase<*const vector_i32, vector_i32>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_vector_i32_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector_i32>,
    ) {
        MatcherBase::<*const vector_i32, vector_i32>::ctor_vector_i32_ref(
            this as *mut MatcherBase<*const vector_i32, vector_i32>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const vector_string, vector_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const vector_string, vector_string>) {
        Matcher::<*const vector_string, vector_string>::testing_dtor_4a14a(this)
    }
}

pub static Matcher_vector_string_ref_VTABLE: rt::Const<(rt::VTable<Matcher_vector_string_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vector_string_ref_vtable {
            destroy: Matcher::<*const vector_string, vector_string>::testing_dtor_4a14a,
            delete: |p0| unsafe {
                Matcher::<*const vector_string, vector_string>::testing_dtor_4a14a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_string, vector_string>::internal_DescribeTo_ostream_ptr_const_f9c16(
                    p0 as *const MatcherBase<*const vector_string, vector_string>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_string, vector_string>::internal_DescribeNegationTo_ostream_ptr_const_afc2c(
                    p0 as *const MatcherBase<*const vector_string, vector_string>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const vector_string, vector_string> {
    #[inline]
    pub unsafe fn testing_dtor_4a14a(this: *mut Self) {
        MatcherBase::<*const vector_string, vector_string>::internal_dtor_ed8cb(
            this as *mut MatcherBase<*const vector_string, vector_string>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_vector_string_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector_string>,
    ) {
        MatcherBase::<*const vector_string, vector_string>::ctor_vector_string_ref(
            this as *mut MatcherBase<*const vector_string, vector_string>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_vector_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const vector_JsType, vector_JsType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const vector_JsType, vector_JsType>) {
        Matcher::<*const vector_JsType, vector_JsType>::testing_dtor_ffd0c(this)
    }
}

pub static Matcher_vector_u8_ref_VTABLE: rt::Const<(rt::VTable<Matcher_vector_u8_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vector_u8_ref_vtable {
            destroy: Matcher::<*const vector_JsType, vector_JsType>::testing_dtor_ffd0c,
            delete: |p0| unsafe {
                Matcher::<*const vector_JsType, vector_JsType>::testing_dtor_ffd0c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_JsType, vector_JsType>::internal_DescribeTo_ostream_ptr_const_4db96(
                    p0 as *const MatcherBase<*const vector_JsType, vector_JsType>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_JsType, vector_JsType>::internal_DescribeNegationTo_ostream_ptr_const_d08b1(
                    p0 as *const MatcherBase<*const vector_JsType, vector_JsType>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const vector_JsType, vector_JsType> {
    #[inline]
    pub unsafe fn testing_dtor_ffd0c(this: *mut Self) {
        MatcherBase::<*const vector_JsType, vector_JsType>::internal_dtor_ffb28(
            this as *mut MatcherBase<*const vector_JsType, vector_JsType>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_vector_u8_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector_JsType>,
    ) {
        MatcherBase::<*const vector_JsType, vector_JsType>::ctor_vector_u8_ref(
            this as *mut MatcherBase<*const vector_JsType, vector_JsType>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_vector_u8_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const vector_u16, vector_u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const vector_u16, vector_u16>) {
        Matcher::<*const vector_u16, vector_u16>::testing_dtor_ea23f(this)
    }
}

pub static Matcher_vector_u16_ref_VTABLE: rt::Const<(rt::VTable<Matcher_vector_u16_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vector_u16_ref_vtable {
            destroy: Matcher::<*const vector_u16, vector_u16>::testing_dtor_ea23f,
            delete: |p0| unsafe {
                Matcher::<*const vector_u16, vector_u16>::testing_dtor_ea23f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_u16, vector_u16>::internal_DescribeTo_ostream_ptr_const_e9a7b(
                    p0 as *const MatcherBase<*const vector_u16, vector_u16>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const vector_u16, vector_u16>::internal_DescribeNegationTo_ostream_ptr_const_abd9a(
                    p0 as *const MatcherBase<*const vector_u16, vector_u16>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const vector_u16, vector_u16> {
    #[inline]
    pub unsafe fn testing_dtor_ea23f(this: *mut Self) {
        MatcherBase::<*const vector_u16, vector_u16>::internal_dtor_3f6b3(
            this as *mut MatcherBase<*const vector_u16, vector_u16>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_vector_u16_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector_u16>,
    ) {
        MatcherBase::<*const vector_u16, vector_u16>::ctor_vector_u16_ref(
            this as *mut MatcherBase<*const vector_u16, vector_u16>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_vector_u16_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u8, u8>) { Matcher::<*const u8, u8>::testing_dtor_fc836(this) }
}

pub static Matcher_u8_ref_VTABLE: rt::Const<(rt::VTable<Matcher_u8_ref_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_u8_ref_vtable {
        destroy: Matcher::<*const u8, u8>::testing_dtor_fc836,
        delete: |p0| unsafe {
            Matcher::<*const u8, u8>::testing_dtor_fc836(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const u8, u8>::internal_DescribeTo_ostream_ptr_const_74dfe(
                p0 as *const MatcherBase<*const u8, u8>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_8ac3c(
                p0 as *const MatcherBase<*const u8, u8>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const u8, u8> {
    #[inline]
    pub unsafe fn testing_new_Matcher_u8_ref_ref_934ed(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::internal_new_MatcherBase_u8_ref_ref_b2137(
                p1 as *const MatcherBase<*const u8, u8>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_u8_ref_ref_72801(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::internal_new_MatcherBase_u8_ref_ref_11e6d(
                p1 as *mut MatcherBase<*const u8, u8>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_fc836(this: *mut Self) {
        MatcherBase::<*const u8, u8>::internal_dtor_63b46(this as *mut MatcherBase<*const u8, u8>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u8_void(this: *mut Self, m: *mut EqMatcher<u8>) {
        MatcherBase::<*const u8, u8>::ctor_EqMatcher_u8_void(this as *mut MatcherBase<*const u8, u8>, m);
        (*this).base.base.vptr = &raw const Matcher_u8_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_u8_ref(this: *mut Self, value: u8) {
        *(this as *mut MatcherBase<*const u8, u8>) = MatcherBase::<*const u8, u8>::internal_new_f337c();
        (*this).base.base.vptr = &raw const Matcher_u8_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u8>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_u8_void(t_1.p(), {
                t_2 = Eq::<u8>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*const u32, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u32, u32>) { Matcher::<*const u32, u32>::testing_dtor_e3d93(this) }
}

pub static Matcher_u32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_u32_ref_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_u32_ref_vtable {
        destroy: Matcher::<*const u32, u32>::testing_dtor_e3d93,
        delete: |p0| unsafe {
            Matcher::<*const u32, u32>::testing_dtor_e3d93(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const u32, u32>::internal_DescribeTo_ostream_ptr_const_88ca2(
                p0 as *const MatcherBase<*const u32, u32>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const u32, u32>::internal_DescribeNegationTo_ostream_ptr_const_82a71(
                p0 as *const MatcherBase<*const u32, u32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const u32, u32> {
    #[inline]
    pub unsafe fn testing_new_Matcher_u32_ref_ref_46563(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::internal_new_MatcherBase_u32_ref_ref_eca73(
                p1 as *const MatcherBase<*const u32, u32>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_u32_ref_ref_fc181(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::internal_new_MatcherBase_u32_ref_ref_fa2b1(
                p1 as *mut MatcherBase<*const u32, u32>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_e3d93(this: *mut Self) {
        MatcherBase::<*const u32, u32>::internal_dtor_c3bb9(this as *mut MatcherBase<*const u32, u32>);
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_475_dc9cb(this: *mut Self, m: *mut EqMatcher<u32>) {
        MatcherBase::<*const u32, u32>::internal_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_276_50575(
            this as *mut MatcherBase<*const u32, u32>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_u32_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_u32_ref(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<*const u32, u32>) = MatcherBase::<*const u32, u32>::internal_new_686f9();
        (*this).base.base.vptr = &raw const Matcher_u32_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u32>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_475_dc9cb(t_1.p(), {
                t_2 = Eq::<u32>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_u32_array_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_u32_array_ref) { Matcher_u32_array_ref::testing_dtor_6d1d2(this) }
}

pub static Matcher_u32_array_ref_VTABLE: rt::Const<(rt::VTable<Matcher_u32_array_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_u32_array_ref_vtable {
            destroy: Matcher_u32_array_ref::testing_dtor_6d1d2,
            delete: |p0| unsafe {
                Matcher_u32_array_ref::testing_dtor_6d1d2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_u32_array_ref::internal_DescribeTo_ostream_ptr_const_163dc(
                    p0 as *const MatcherBase_u32_array_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_u32_array_ref::internal_DescribeNegationTo_ostream_ptr_const_cab9f(
                    p0 as *const MatcherBase_u32_array_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_u32_array_ref {
    #[inline]
    pub unsafe fn testing_dtor_6d1d2(this: *mut Self) {
        MatcherBase_u32_array_ref::internal_dtor_43103(this as *mut MatcherBase_u32_array_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_u32_array_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const [u32; 4]>,
    ) {
        MatcherBase_u32_array_ref::ctor_u32_array_ref(this as *mut MatcherBase_u32_array_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_u32_array_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const usize, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const usize, usize>) {
        Matcher::<*const usize, usize>::testing_dtor_38d3d(this)
    }
}

pub static Matcher_usize_ref_VTABLE: rt::Const<(rt::VTable<Matcher_usize_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_usize_ref_vtable {
            destroy: Matcher::<*const usize, usize>::testing_dtor_38d3d,
            delete: |p0| unsafe {
                Matcher::<*const usize, usize>::testing_dtor_38d3d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const usize, usize>::internal_DescribeTo_ostream_ptr_const_e60c7(
                    p0 as *const MatcherBase<*const usize, usize>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const usize, usize>::internal_DescribeNegationTo_ostream_ptr_const_60107(
                    p0 as *const MatcherBase<*const usize, usize>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const usize, usize> {
    #[inline]
    pub unsafe fn testing_dtor_38d3d(this: *mut Self) {
        MatcherBase::<*const usize, usize>::internal_dtor_7378e(this as *mut MatcherBase<*const usize, usize>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u32_ref_void(this: *mut Self, m: *const EqMatcher<u32>) {
        MatcherBase::<*const usize, usize>::ctor_EqMatcher_u32_ref_void(
            this as *mut MatcherBase<*const usize, usize>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_usize_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const u16, u16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u16, u16>) { Matcher::<*const u16, u16>::testing_dtor_14548(this) }
}

pub static Matcher_u16_ref_VTABLE: rt::Const<(rt::VTable<Matcher_u16_ref_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_u16_ref_vtable {
        destroy: Matcher::<*const u16, u16>::testing_dtor_14548,
        delete: |p0| unsafe {
            Matcher::<*const u16, u16>::testing_dtor_14548(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const u16, u16>::internal_DescribeTo_ostream_ptr_const_f18c9(
                p0 as *const MatcherBase<*const u16, u16>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const u16, u16>::internal_DescribeNegationTo_ostream_ptr_const_8c04e(
                p0 as *const MatcherBase<*const u16, u16>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const u16, u16> {
    #[inline]
    pub unsafe fn new_Matcher_u16_ref_ref(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u16, u16>::new_MatcherBase_u16_ref_ref(p1 as *mut MatcherBase<*const u16, u16>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_14548(this: *mut Self) {
        MatcherBase::<*const u16, u16>::internal_dtor_fced3(this as *mut MatcherBase<*const u16, u16>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_u16_void(this: *mut Self, m: *mut EqMatcher<u16>) {
        MatcherBase::<*const u16, u16>::ctor_EqMatcher_u16_void(this as *mut MatcherBase<*const u16, u16>, m);
        (*this).base.base.vptr = &raw const Matcher_u16_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_u16_ref(this: *mut Self, value: u16) {
        *(this as *mut MatcherBase<*const u16, u16>) = MatcherBase::<*const u16, u16>::internal_new_8fe6f();
        (*this).base.base.vptr = &raw const Matcher_u16_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u16>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_u16_void(t_1.p(), {
                t_2 = Eq::<u16>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_Local_Value_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Local_Value_ref) { Matcher_Local_Value_ref::testing_dtor_80ef2(this) }
}

pub static Matcher_Local_Value_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Local_Value_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Local_Value_ref_vtable {
            destroy: Matcher_Local_Value_ref::testing_dtor_80ef2,
            delete: |p0| unsafe {
                Matcher_Local_Value_ref::testing_dtor_80ef2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Local_Value_ref::internal_DescribeTo_ostream_ptr_const_a74fd(
                    p0 as *const MatcherBase_Local_Value_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Local_Value_ref::internal_DescribeNegationTo_ostream_ptr_const_34566(
                    p0 as *const MatcherBase_Local_Value_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Local_Value_ref {
    #[inline]
    pub unsafe fn testing_dtor_80ef2(this: *mut Self) {
        MatcherBase_Local_Value_ref::internal_dtor_b48d2(this as *mut MatcherBase_Local_Value_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Local_Value_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const Local<Value>>,
    ) {
        MatcherBase_Local_Value_ref::ctor_Local_Value_ref(this as *mut MatcherBase_Local_Value_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_Local_Value_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const SourceLocation, SourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const SourceLocation, SourceLocation>) {
        Matcher::<*const SourceLocation, SourceLocation>::testing_dtor_1bd60(this)
    }
}

pub static Matcher_SourceLocation_ref_VTABLE: rt::Const<(rt::VTable<Matcher_SourceLocation_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_SourceLocation_ref_vtable {
            destroy: Matcher::<*const SourceLocation, SourceLocation>::testing_dtor_1bd60,
            delete: |p0| unsafe {
                Matcher::<*const SourceLocation, SourceLocation>::testing_dtor_1bd60(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const SourceLocation, SourceLocation>::internal_DescribeTo_ostream_ptr_const_0d24f(
                    p0 as *const MatcherBase<*const SourceLocation, SourceLocation>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const SourceLocation, SourceLocation>::internal_DescribeNegationTo_ostream_ptr_const_392c9(p0 as *const MatcherBase<*const SourceLocation, SourceLocation>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const SourceLocation, SourceLocation> {
    #[inline]
    pub unsafe fn testing_new_Matcher_SourceLocation_ref_ref_6c9ca(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBase::<*const SourceLocation, SourceLocation>::internal_new_MatcherBase_SourceLocation_ref_ref_76d40(p1 as *const MatcherBase<*const SourceLocation, SourceLocation>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_SourceLocation_ref_ref_cf48f(p1: *mut Self) -> Self {
        let mut this = Self { base: MatcherBase::<*const SourceLocation, SourceLocation>::internal_new_MatcherBase_SourceLocation_ref_ref_85ad1(p1 as *mut MatcherBase<*const SourceLocation, SourceLocation>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_1bd60(this: *mut Self) {
        MatcherBase::<*const SourceLocation, SourceLocation>::internal_dtor_04c4e(
            this as *mut MatcherBase<*const SourceLocation, SourceLocation>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_25612(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const SourceLocation, SourceLocation>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_58456(this as *mut MatcherBase<*const SourceLocation, SourceLocation>, m);
        (*this).base.base.vptr = &raw const Matcher_SourceLocation_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_Vector_const_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Vector_const_i32_ref) {
        Matcher_Vector_const_i32_ref::testing_dtor_da4bb(this)
    }
}

pub static Matcher_Vector_const_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Vector_const_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Vector_const_i32_ref_vtable {
            destroy: Matcher_Vector_const_i32_ref::testing_dtor_da4bb,
            delete: |p0| unsafe {
                Matcher_Vector_const_i32_ref::testing_dtor_da4bb(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Vector_const_i32_ref::internal_DescribeTo_ostream_ptr_const_27275(
                    p0 as *const MatcherBase_Vector_const_i32_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Vector_const_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_b8e97(
                    p0 as *const MatcherBase_Vector_const_i32_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Vector_const_i32_ref {
    #[inline]
    pub unsafe fn testing_dtor_da4bb(this: *mut Self) {
        MatcherBase_Vector_const_i32_ref::internal_dtor_b4ba6(this as *mut MatcherBase_Vector_const_i32_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Vector_const_i32_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const base_Vector_d161b<i32>>,
    ) {
        MatcherBase_Vector_const_i32_ref::ctor_Vector_const_i32_ref(
            this as *mut MatcherBase_Vector_const_i32_ref,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_Vector_const_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_Vector_i32_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Vector_i32_ref) { Matcher_Vector_i32_ref::testing_dtor_13c4f(this) }
}

pub static Matcher_Vector_i32_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Vector_i32_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Vector_i32_ref_vtable {
            destroy: Matcher_Vector_i32_ref::testing_dtor_13c4f,
            delete: |p0| unsafe {
                Matcher_Vector_i32_ref::testing_dtor_13c4f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Vector_i32_ref::internal_DescribeTo_ostream_ptr_const_9ed82(
                    p0 as *const MatcherBase_Vector_i32_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Vector_i32_ref::internal_DescribeNegationTo_ostream_ptr_const_f6a25(
                    p0 as *const MatcherBase_Vector_i32_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Vector_i32_ref {
    #[inline]
    pub unsafe fn testing_dtor_13c4f(this: *mut Self) {
        MatcherBase_Vector_i32_ref::internal_dtor_1f5f3(this as *mut MatcherBase_Vector_i32_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Vector_i32_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const base_Vector_02473<i32>>,
    ) {
        MatcherBase_Vector_i32_ref::ctor_Vector_i32_ref(this as *mut MatcherBase_Vector_i32_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_Vector_i32_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_Context_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_Context_ref) { Matcher_TNode_Context_ref::testing_dtor_53eab(this) }
}

pub static Matcher_TNode_Context_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_Context_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_Context_ref_vtable {
            destroy: Matcher_TNode_Context_ref::testing_dtor_53eab,
            delete: |p0| unsafe {
                Matcher_TNode_Context_ref::testing_dtor_53eab(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_Context_ref::internal_DescribeTo_ostream_ptr_const_32b97(
                    p0 as *const MatcherBase_TNode_Context_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_Context_ref::internal_DescribeNegationTo_ostream_ptr_const_3a9f5(
                    p0 as *const MatcherBase_TNode_Context_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_Context_ref {
    #[inline]
    pub unsafe fn testing_dtor_53eab(this: *mut Self) {
        MatcherBase_TNode_Context_ref::internal_dtor_82387(this as *mut MatcherBase_TNode_Context_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_Context_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<Context>>,
    ) {
        MatcherBase_TNode_Context_ref::ctor_TNode_Context_ref(this as *mut MatcherBase_TNode_Context_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_Context_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_Int32T_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_Int32T_ref) { Matcher_TNode_Int32T_ref::testing_dtor_63b14(this) }
}

pub static Matcher_TNode_Int32T_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_Int32T_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_Int32T_ref_vtable {
            destroy: Matcher_TNode_Int32T_ref::testing_dtor_63b14,
            delete: |p0| unsafe {
                Matcher_TNode_Int32T_ref::testing_dtor_63b14(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_Int32T_ref::internal_DescribeTo_ostream_ptr_const_be43c(
                    p0 as *const MatcherBase_TNode_Int32T_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_Int32T_ref::internal_DescribeNegationTo_ostream_ptr_const_520ed(
                    p0 as *const MatcherBase_TNode_Int32T_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_Int32T_ref {
    #[inline]
    pub unsafe fn testing_dtor_63b14(this: *mut Self) {
        MatcherBase_TNode_Int32T_ref::internal_dtor_87df2(this as *mut MatcherBase_TNode_Int32T_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_Int32T_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<Int32T>>,
    ) {
        MatcherBase_TNode_Int32T_ref::ctor_TNode_Int32T_ref(this as *mut MatcherBase_TNode_Int32T_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_Int32T_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_IntPtrT_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_IntPtrT_ref) { Matcher_TNode_IntPtrT_ref::testing_dtor_6c68b(this) }
}

pub static Matcher_TNode_IntPtrT_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_IntPtrT_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_IntPtrT_ref_vtable {
            destroy: Matcher_TNode_IntPtrT_ref::testing_dtor_6c68b,
            delete: |p0| unsafe {
                Matcher_TNode_IntPtrT_ref::testing_dtor_6c68b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_IntPtrT_ref::internal_DescribeTo_ostream_ptr_const_e8ce2(
                    p0 as *const MatcherBase_TNode_IntPtrT_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_IntPtrT_ref::internal_DescribeNegationTo_ostream_ptr_const_71ff7(
                    p0 as *const MatcherBase_TNode_IntPtrT_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_IntPtrT_ref {
    #[inline]
    pub unsafe fn testing_dtor_6c68b(this: *mut Self) {
        MatcherBase_TNode_IntPtrT_ref::internal_dtor_e73d5(this as *mut MatcherBase_TNode_IntPtrT_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_IntPtrT_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<IntPtrT>>,
    ) {
        MatcherBase_TNode_IntPtrT_ref::ctor_TNode_IntPtrT_ref(this as *mut MatcherBase_TNode_IntPtrT_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_IntPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_Object_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_Object_ref) { Matcher_TNode_Object_ref::testing_dtor_87eb9(this) }
}

pub static Matcher_TNode_Object_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_Object_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_Object_ref_vtable {
            destroy: Matcher_TNode_Object_ref::testing_dtor_87eb9,
            delete: |p0| unsafe {
                Matcher_TNode_Object_ref::testing_dtor_87eb9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_Object_ref::internal_DescribeTo_ostream_ptr_const_7145e(
                    p0 as *const MatcherBase_TNode_Object_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_Object_ref::internal_DescribeNegationTo_ostream_ptr_const_b0059(
                    p0 as *const MatcherBase_TNode_Object_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_Object_ref {
    #[inline]
    pub unsafe fn testing_dtor_87eb9(this: *mut Self) {
        MatcherBase_TNode_Object_ref::internal_dtor_df420(this as *mut MatcherBase_TNode_Object_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_Object_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<Object>>,
    ) {
        MatcherBase_TNode_Object_ref::ctor_TNode_Object_ref(this as *mut MatcherBase_TNode_Object_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_Object_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_Smi_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_Smi_ref) { Matcher_TNode_Smi_ref::testing_dtor_ff467(this) }
}

pub static Matcher_TNode_Smi_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_Smi_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_Smi_ref_vtable {
            destroy: Matcher_TNode_Smi_ref::testing_dtor_ff467,
            delete: |p0| unsafe {
                Matcher_TNode_Smi_ref::testing_dtor_ff467(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_Smi_ref::internal_DescribeTo_ostream_ptr_const_3c2f1(
                    p0 as *const MatcherBase_TNode_Smi_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_Smi_ref::internal_DescribeNegationTo_ostream_ptr_const_c754e(
                    p0 as *const MatcherBase_TNode_Smi_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_Smi_ref {
    #[inline]
    pub unsafe fn testing_dtor_ff467(this: *mut Self) {
        MatcherBase_TNode_Smi_ref::internal_dtor_97bfe(this as *mut MatcherBase_TNode_Smi_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_Smi_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<Smi>>,
    ) {
        MatcherBase_TNode_Smi_ref::ctor_TNode_Smi_ref(this as *mut MatcherBase_TNode_Smi_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_Smi_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_Uint32T_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_Uint32T_ref) { Matcher_TNode_Uint32T_ref::testing_dtor_e9def(this) }
}

pub static Matcher_TNode_Uint32T_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_Uint32T_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_Uint32T_ref_vtable {
            destroy: Matcher_TNode_Uint32T_ref::testing_dtor_e9def,
            delete: |p0| unsafe {
                Matcher_TNode_Uint32T_ref::testing_dtor_e9def(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_Uint32T_ref::internal_DescribeTo_ostream_ptr_const_f8642(
                    p0 as *const MatcherBase_TNode_Uint32T_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_Uint32T_ref::internal_DescribeNegationTo_ostream_ptr_const_57b38(
                    p0 as *const MatcherBase_TNode_Uint32T_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_Uint32T_ref {
    #[inline]
    pub unsafe fn testing_dtor_e9def(this: *mut Self) {
        MatcherBase_TNode_Uint32T_ref::internal_dtor_1d527(this as *mut MatcherBase_TNode_Uint32T_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_Uint32T_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<Uint32T>>,
    ) {
        MatcherBase_TNode_Uint32T_ref::ctor_TNode_Uint32T_ref(this as *mut MatcherBase_TNode_Uint32T_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_Uint32T_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_TNode_UintPtrT_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TNode_UintPtrT_ref) { Matcher_TNode_UintPtrT_ref::testing_dtor_d8803(this) }
}

pub static Matcher_TNode_UintPtrT_ref_VTABLE: rt::Const<(rt::VTable<Matcher_TNode_UintPtrT_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_TNode_UintPtrT_ref_vtable {
            destroy: Matcher_TNode_UintPtrT_ref::testing_dtor_d8803,
            delete: |p0| unsafe {
                Matcher_TNode_UintPtrT_ref::testing_dtor_d8803(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_TNode_UintPtrT_ref::internal_DescribeTo_ostream_ptr_const_94b7d(
                    p0 as *const MatcherBase_TNode_UintPtrT_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_TNode_UintPtrT_ref::internal_DescribeNegationTo_ostream_ptr_const_60580(
                    p0 as *const MatcherBase_TNode_UintPtrT_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_TNode_UintPtrT_ref {
    #[inline]
    pub unsafe fn testing_dtor_d8803(this: *mut Self) {
        MatcherBase_TNode_UintPtrT_ref::internal_dtor_36ea3(this as *mut MatcherBase_TNode_UintPtrT_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_TNode_UintPtrT_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TNode<UintPtrT>>,
    ) {
        MatcherBase_TNode_UintPtrT_ref::ctor_TNode_UintPtrT_ref(this as *mut MatcherBase_TNode_UintPtrT_ref, impl_);
        (*this).base.base.vptr = &raw const Matcher_TNode_UintPtrT_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_TryAbortResult_ref {
    pub base: MatcherBase<*const i32, i32>,
}

impl rt::Destroy for Matcher_TryAbortResult_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_TryAbortResult_ref) { Matcher_TryAbortResult_ref::dtor(this) }
}

pub static Matcher_TryAbortResult_ref_VTABLE: rt::Const<(
    rt::VTable<Matcher_vtable<*const TryAbortResult, Matcher_TryAbortResult_ref>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_vtable::<*const TryAbortResult, Matcher_TryAbortResult_ref> {
        destroy: Matcher_TryAbortResult_ref::dtor,
        delete: |p0| unsafe {
            Matcher_TryAbortResult_ref::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const i32, i32>::internal_DescribeTo_ostream_ptr_const_ed0df(
                p0 as *const MatcherBase<*const i32, i32>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_0d5a4(
                p0 as *const MatcherBase<*const i32, i32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher_TryAbortResult_ref {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_MatcherBase_TryAbortResult_ref_ref(
                p1 as *mut MatcherBase<*const i32, i32>,
            ),
        };
        this.base.base.vptr = &raw const Matcher_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<*const i32, i32>::internal_dtor_00fe2(this as *mut MatcherBase<*const i32, i32>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, impl_: *const MatcherInterface<*const i32>) {
        MatcherBase::<*const i32, i32>::ctor_TryAbortResult_ref(this as *mut MatcherBase<*const i32, i32>, impl_);
        (*this).base.base.vptr = &raw const Matcher_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_c7ca(this: *mut Self, m: *const EqMatcher<i32>) {
        MatcherBase::<*const i32, i32>::ctor_c1d9(this as *mut MatcherBase<*const i32, i32>, m);
        (*this).base.base.vptr = &raw const Matcher_TryAbortResult_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_ZoneVector_BasicBlock_ptr_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_ZoneVector_BasicBlock_ptr_ref) {
        Matcher_ZoneVector_BasicBlock_ptr_ref::testing_dtor_2acfe(this)
    }
}

pub static Matcher_ZoneVector_BasicBlock_ptr_ref_VTABLE: rt::Const<(
    rt::VTable<Matcher_ZoneVector_BasicBlock_ptr_ref_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_ZoneVector_BasicBlock_ptr_ref_vtable {
        destroy: Matcher_ZoneVector_BasicBlock_ptr_ref::testing_dtor_2acfe,
        delete: |p0| unsafe {
            Matcher_ZoneVector_BasicBlock_ptr_ref::testing_dtor_2acfe(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_DescribeTo_ostream_ptr_const_9ea70(
                p0 as *const MatcherBase_ZoneVector_BasicBlock_ptr_ref,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_9d7d9(
                p0 as *const MatcherBase_ZoneVector_BasicBlock_ptr_ref,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher_ZoneVector_BasicBlock_ptr_ref {
    #[inline]
    pub unsafe fn testing_dtor_2acfe(this: *mut Self) {
        MatcherBase_ZoneVector_BasicBlock_ptr_ref::internal_dtor_6492c(
            this as *mut MatcherBase_ZoneVector_BasicBlock_ptr_ref,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_ZoneVector_BasicBlock_ptr_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>,
    ) {
        MatcherBase_ZoneVector_BasicBlock_ptr_ref::ctor_ZoneVector_BasicBlock_ptr_ref(
            this as *mut MatcherBase_ZoneVector_BasicBlock_ptr_ref,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_ZoneVector_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_ZoneVector_Node_ptr_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_ZoneVector_Node_ptr_ref) {
        Matcher_ZoneVector_Node_ptr_ref::testing_dtor_b0e02(this)
    }
}

pub static Matcher_ZoneVector_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_ZoneVector_Node_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_ZoneVector_Node_ptr_ref_vtable {
            destroy: Matcher_ZoneVector_Node_ptr_ref::testing_dtor_b0e02,
            delete: |p0| unsafe {
                Matcher_ZoneVector_Node_ptr_ref::testing_dtor_b0e02(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_ZoneVector_Node_ptr_ref::internal_DescribeTo_ostream_ptr_const_47377(
                    p0 as *const MatcherBase_ZoneVector_Node_ptr_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_ZoneVector_Node_ptr_ref::internal_DescribeNegationTo_ostream_ptr_const_aec7d(
                    p0 as *const MatcherBase_ZoneVector_Node_ptr_ref,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_ZoneVector_Node_ptr_ref {
    #[inline]
    pub unsafe fn testing_dtor_b0e02(this: *mut Self) {
        MatcherBase_ZoneVector_Node_ptr_ref::internal_dtor_9da69(this as *mut MatcherBase_ZoneVector_Node_ptr_ref);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_ZoneVector_Node_ptr_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const ZoneVector<*mut Node>>,
    ) {
        MatcherBase_ZoneVector_Node_ptr_ref::ctor_ZoneVector_Node_ptr_ref(
            this as *mut MatcherBase_ZoneVector_Node_ptr_ref,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_ZoneVector_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const BasicBlock, BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BasicBlock, BasicBlock>) {
        Matcher::<*const BasicBlock, BasicBlock>::testing_dtor_781ca(this)
    }
}

pub static Matcher_BasicBlock_ref_VTABLE: rt::Const<(rt::VTable<Matcher_BasicBlock_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_BasicBlock_ref_vtable {
            destroy: Matcher::<*const BasicBlock, BasicBlock>::testing_dtor_781ca,
            delete: |p0| unsafe {
                Matcher::<*const BasicBlock, BasicBlock>::testing_dtor_781ca(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::internal_DescribeTo_ostream_ptr_const_2d697(
                    p0 as *const MatcherBase<*const BasicBlock, BasicBlock>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::internal_DescribeNegationTo_ostream_ptr_const_53586(
                    p0 as *const MatcherBase<*const BasicBlock, BasicBlock>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const BasicBlock, BasicBlock> {
    #[inline]
    pub unsafe fn testing_dtor_781ca(this: *mut Self) {
        MatcherBase::<*const BasicBlock, BasicBlock>::internal_dtor_82c27(
            this as *mut MatcherBase<*const BasicBlock, BasicBlock>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_BasicBlock_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const BasicBlock>,
    ) {
        MatcherBase::<*const BasicBlock, BasicBlock>::ctor_BasicBlock_ref(
            this as *mut MatcherBase<*const BasicBlock, BasicBlock>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_BasicBlock_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const CallDescriptor, *const CallDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const CallDescriptor, *const CallDescriptor>) {
        Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_dtor_88c4d(this)
    }
}

pub static Matcher_const_CallDescriptor_ptr_VTABLE: rt::Const<(rt::VTable<Matcher_const_CallDescriptor_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_const_CallDescriptor_ptr_vtable {
            destroy: Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_dtor_88c4d,
            delete: |p0| unsafe {
                Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_dtor_88c4d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_DescribeTo_ostream_ptr_const_a1041(
                    p0 as *const MatcherBase<*const CallDescriptor, *const CallDescriptor>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_DescribeNegationTo_ostream_ptr_const_da5ad(p0 as *const MatcherBase<*const CallDescriptor, *const CallDescriptor>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const CallDescriptor, *const CallDescriptor> {
    #[inline]
    pub unsafe fn new_Matcher_const_CallDescriptor_ptr_ref(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBase::<*const CallDescriptor, *const CallDescriptor>::new_MatcherBase_const_CallDescriptor_ptr_ref(p1 as *const MatcherBase<*const CallDescriptor, *const CallDescriptor>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_88c4d(this: *mut Self) {
        MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_dtor_c913a(
            this as *mut MatcherBase<*const CallDescriptor, *const CallDescriptor>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_863a0(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*const CallDescriptor, *const CallDescriptor>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_f0ab4(this as *mut MatcherBase<*const CallDescriptor, *const CallDescriptor>, m);
        (*this).base.base.vptr = &raw const Matcher_const_CallDescriptor_ptr_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const Node_Inputs, Node_Inputs> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Node_Inputs, Node_Inputs>) {
        Matcher::<*const Node_Inputs, Node_Inputs>::testing_dtor_0ccf5(this)
    }
}

pub static Matcher_Inputs_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Inputs_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Inputs_ref_vtable {
            destroy: Matcher::<*const Node_Inputs, Node_Inputs>::testing_dtor_0ccf5,
            delete: |p0| unsafe {
                Matcher::<*const Node_Inputs, Node_Inputs>::testing_dtor_0ccf5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_DescribeTo_ostream_ptr_const_fbe88(
                    p0 as *const MatcherBase<*const Node_Inputs, Node_Inputs>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_DescribeNegationTo_ostream_ptr_const_998b1(
                    p0 as *const MatcherBase<*const Node_Inputs, Node_Inputs>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const Node_Inputs, Node_Inputs> {
    #[inline]
    pub unsafe fn testing_dtor_0ccf5(this: *mut Self) {
        MatcherBase::<*const Node_Inputs, Node_Inputs>::internal_dtor_643c6(
            this as *mut MatcherBase<*const Node_Inputs, Node_Inputs>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Inputs_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const Node_Inputs>,
    ) {
        MatcherBase::<*const Node_Inputs, Node_Inputs>::ctor_Inputs_ref(
            this as *mut MatcherBase<*const Node_Inputs, Node_Inputs>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_Inputs_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const Node_Uses, Node_Uses> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Node_Uses, Node_Uses>) {
        Matcher::<*const Node_Uses, Node_Uses>::testing_dtor_67181(this)
    }
}

pub static Matcher_Uses_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Uses_ref_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_Uses_ref_vtable {
        destroy: Matcher::<*const Node_Uses, Node_Uses>::testing_dtor_67181,
        delete: |p0| unsafe {
            Matcher::<*const Node_Uses, Node_Uses>::testing_dtor_67181(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*const Node_Uses, Node_Uses>::internal_DescribeTo_ostream_ptr_const_2795d(
                p0 as *const MatcherBase<*const Node_Uses, Node_Uses>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*const Node_Uses, Node_Uses>::internal_DescribeNegationTo_ostream_ptr_const_550b8(
                p0 as *const MatcherBase<*const Node_Uses, Node_Uses>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*const Node_Uses, Node_Uses> {
    #[inline]
    pub unsafe fn testing_dtor_67181(this: *mut Self) {
        MatcherBase::<*const Node_Uses, Node_Uses>::internal_dtor_efa7e(
            this as *mut MatcherBase<*const Node_Uses, Node_Uses>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Uses_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const Node_Uses>,
    ) {
        MatcherBase::<*const Node_Uses, Node_Uses>::ctor_Uses_ref(
            this as *mut MatcherBase<*const Node_Uses, Node_Uses>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_Uses_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const BitMask_u32_16, BitMask_u32_16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BitMask_u32_16, BitMask_u32_16>) {
        Matcher::<*const BitMask_u32_16, BitMask_u32_16>::testing_dtor_4bbc3(this)
    }
}

pub static Matcher_BitMask_u32_16_ref_VTABLE: rt::Const<(rt::VTable<Matcher_BitMask_u32_16_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_BitMask_u32_16_ref_vtable {
            destroy: Matcher::<*const BitMask_u32_16, BitMask_u32_16>::testing_dtor_4bbc3,
            delete: |p0| unsafe {
                Matcher::<*const BitMask_u32_16, BitMask_u32_16>::testing_dtor_4bbc3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_DescribeTo_ostream_ptr_const_fd60a(
                    p0 as *const MatcherBase<*const BitMask_u32_16, BitMask_u32_16>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_DescribeNegationTo_ostream_ptr_const_df23f(p0 as *const MatcherBase<*const BitMask_u32_16, BitMask_u32_16>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const BitMask_u32_16, BitMask_u32_16> {
    #[inline]
    pub unsafe fn testing_dtor_4bbc3(this: *mut Self) {
        MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::internal_dtor_cc040(
            this as *mut MatcherBase<*const BitMask_u32_16, BitMask_u32_16>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_BitMask_u32_16_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const BitMask_u32_16>,
    ) {
        MatcherBase::<*const BitMask_u32_16, BitMask_u32_16>::ctor_BitMask_u32_16_ref(
            this as *mut MatcherBase<*const BitMask_u32_16, BitMask_u32_16>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_BitMask_u32_16_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const BitMask_usize_8_3, BitMask_usize_8_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BitMask_usize_8_3, BitMask_usize_8_3>) {
        Matcher::<*const BitMask_usize_8_3, BitMask_usize_8_3>::testing_dtor_a7b6c(this)
    }
}

pub static Matcher_BitMask_usize_8_3_ref_VTABLE: rt::Const<(rt::VTable<Matcher_BitMask_usize_8_3_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_BitMask_usize_8_3_ref_vtable {
            destroy: Matcher::<*const BitMask_usize_8_3, BitMask_usize_8_3>::testing_dtor_a7b6c,
            delete: |p0| unsafe {
                Matcher::<*const BitMask_usize_8_3, BitMask_usize_8_3>::testing_dtor_a7b6c(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_DescribeTo_ostream_ptr_const_237f5(
                    p0 as *const MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_DescribeNegationTo_ostream_ptr_const_7b1ac(p0 as *const MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const BitMask_usize_8_3, BitMask_usize_8_3> {
    #[inline]
    pub unsafe fn testing_dtor_a7b6c(this: *mut Self) {
        MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::internal_dtor_0b3cd(
            this as *mut MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>,
        );
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_BitMask_usize_8_3_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const BitMask_usize_8_3>,
    ) {
        MatcherBase::<*const BitMask_usize_8_3, BitMask_usize_8_3>::ctor_BitMask_usize_8_3_ref(
            this as *mut MatcherBase<*const BitMask_usize_8_3, BitMask_usize_8_3>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_BitMask_usize_8_3_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<*const Status, Status> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Status, Status>) {
        Matcher::<*const Status, Status>::testing_dtor_741e7(this)
    }
}

pub static Matcher_Status_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Status_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Status_ref_vtable {
            destroy: Matcher::<*const Status, Status>::testing_dtor_741e7,
            delete: |p0| unsafe {
                Matcher::<*const Status, Status>::testing_dtor_741e7(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const Status, Status>::internal_DescribeTo_ostream_ptr_const_9a5d5(
                    p0 as *const MatcherBase<*const Status, Status>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const Status, Status>::internal_DescribeNegationTo_ostream_ptr_const_db2fd(
                    p0 as *const MatcherBase<*const Status, Status>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const Status, Status> {
    #[inline]
    pub unsafe fn testing_dtor_741e7(this: *mut Self) {
        MatcherBase::<*const Status, Status>::internal_dtor_66541(this as *mut MatcherBase<*const Status, Status>);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_Status_ref_ptr(this: *mut Self, impl_: *const MatcherInterface<*const Status>) {
        MatcherBase::<*const Status, Status>::ctor_Status_ref(this as *mut MatcherBase<*const Status, Status>, impl_);
        (*this).base.base.vptr = &raw const Matcher_Status_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<EmbedderStackState, EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<EmbedderStackState, EmbedderStackState>) {
        Matcher::<EmbedderStackState, EmbedderStackState>::testing_dtor_0dd08(this)
    }
}

pub static Matcher_EmbedderStackState_VTABLE: rt::Const<(rt::VTable<Matcher_EmbedderStackState_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_EmbedderStackState_vtable {
            destroy: Matcher::<EmbedderStackState, EmbedderStackState>::testing_dtor_0dd08,
            delete: |p0| unsafe {
                Matcher::<EmbedderStackState, EmbedderStackState>::testing_dtor_0dd08(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_c46a2(
                    p0 as *const MatcherBase<i32, i32>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_617ab(
                    p0 as *const MatcherBase<i32, i32>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<EmbedderStackState, EmbedderStackState> {
    #[inline]
    pub unsafe fn new_Matcher_EmbedderStackState_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<i32, i32>::new_MatcherBase_EmbedderStackState_ref(p1 as *const MatcherBase<i32, i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_EmbedderStackState_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_0dd08(this: *mut Self) {
        MatcherBase::<i32, i32>::internal_dtor_2a840(this as *mut MatcherBase<i32, i32>);
    }
}

impl rt::Destroy for Matcher<GCConfig, GCConfig> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<GCConfig, GCConfig>) {
        Matcher::<GCConfig, GCConfig>::testing_dtor_d15ac(this)
    }
}

pub static Matcher_GCConfig_VTABLE: rt::Const<(rt::VTable<Matcher_GCConfig_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_GCConfig_vtable {
        destroy: Matcher::<GCConfig, GCConfig>::testing_dtor_d15ac,
        delete: |p0| unsafe {
            Matcher::<GCConfig, GCConfig>::testing_dtor_d15ac(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<GCConfig, GCConfig>::internal_DescribeTo_ostream_ptr_const_8c4ed(
                p0 as *const MatcherBase<GCConfig, GCConfig>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<GCConfig, GCConfig>::internal_DescribeNegationTo_ostream_ptr_const_9591a(
                p0 as *const MatcherBase<GCConfig, GCConfig>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<GCConfig, GCConfig> {
    #[inline]
    pub unsafe fn testing_new_Matcher_GCConfig_ref_d6235(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<GCConfig, GCConfig>::internal_new_MatcherBase_GCConfig_ref_fc3b7(
                p1 as *const MatcherBase<GCConfig, GCConfig>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_GCConfig_ref_a1e3f(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<GCConfig, GCConfig>::internal_new_MatcherBase_GCConfig_ref_45af2(
                p1 as *mut MatcherBase<GCConfig, GCConfig>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_GCConfig_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_d15ac(this: *mut Self) {
        MatcherBase::<GCConfig, GCConfig>::internal_dtor_842ce(this as *mut MatcherBase<GCConfig, GCConfig>);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_GCConfig_ref_ptr(
        this: *mut Self,
        impl_: *const MatcherInterface<*const GCConfig>,
    ) {
        MatcherBase::<GCConfig, GCConfig>::ctor_GCConfig_ref(this as *mut MatcherBase<GCConfig, GCConfig>, impl_);
        (*this).base.base.vptr = &raw const Matcher_GCConfig_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_dbceb(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<GCConfig, GCConfig>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_693e5(
            this as *mut MatcherBase<GCConfig, GCConfig>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_GCConfig_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<f64, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<f64, f64>) { Matcher::<f64, f64>::testing_dtor_bd852(this) }
}

pub static Matcher_f64_VTABLE: rt::Const<(rt::VTable<Matcher_f64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_f64_vtable {
        destroy: Matcher::<f64, f64>::testing_dtor_bd852,
        delete: |p0| unsafe {
            Matcher::<f64, f64>::testing_dtor_bd852(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<f64, f64>::internal_DescribeTo_ostream_ptr_const_e98bfb8c1ac2199f(
                p0 as *const MatcherBase<f64, f64>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<f64, f64>::internal_DescribeNegationTo_ostream_ptr_const_c2ee5(
                p0 as *const MatcherBase<f64, f64>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<f64, f64> {
    #[inline]
    pub unsafe fn testing_new_Matcher_f64_ref_5f21a(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<f64, f64>::internal_new_MatcherBase_f64_ref_4abb4(p1 as *const MatcherBase<f64, f64>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_f64_ref_bbf56(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<f64, f64>::internal_new_MatcherBase_f64_ref_84386(p1 as *mut MatcherBase<f64, f64>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_bd852(this: *mut Self) {
        MatcherBase::<f64, f64>::internal_dtor_8dfd0(this as *mut MatcherBase<f64, f64>);
    }

    #[inline]
    pub unsafe fn testing_ctor_MatcherInterface_f64_ref_ptr_0f0d6(
        this: *mut Self,
        impl_: *const MatcherInterface<*const f64>,
    ) {
        MatcherBase::<f64, f64>::internal_ctor_f64_ref_MatcherInterface_f64_ref_ptr_269_89a03(
            this as *mut MatcherBase<f64, f64>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_f64_MatcherInterface_f64_ptr_void_ptr_469(
        this: *mut Self,
        impl_: *const MatcherInterface<f64>,
        p2: *mut rt::c_void,
    ) {
        MatcherBase::<f64, f64>::ctor_f64(this as *mut MatcherBase<f64, f64>, impl_);
        (*this).base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_475_3ace8(this: *mut Self, m: *mut EqMatcher<f64>) {
        MatcherBase::<f64, f64>::internal_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_276_e2dd6(
            this as *mut MatcherBase<f64, f64>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_f64(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<f64, f64>) = MatcherBase::<f64, f64>::internal_new_1b263();
        (*this).base.base.vptr = &raw const Matcher_f64_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<f64>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_f64_void_EqMatcher_f64_ref_475_3ace8(t_1.p(), {
                t_2 = Eq::<f64>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<f32, f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<f32, f32>) { Matcher::<f32, f32>::testing_dtor_2ee0a(this) }
}

pub static Matcher_f32_VTABLE: rt::Const<(rt::VTable<Matcher_f32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_f32_vtable {
        destroy: Matcher::<f32, f32>::testing_dtor_2ee0a,
        delete: |p0| unsafe {
            Matcher::<f32, f32>::testing_dtor_2ee0a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<f32, f32>::internal_DescribeTo_ostream_ptr_const_8b0ff(p0 as *const MatcherBase<f32, f32>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<f32, f32>::internal_DescribeNegationTo_ostream_ptr_const_1657e(
                p0 as *const MatcherBase<f32, f32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<f32, f32> {
    #[inline]
    pub unsafe fn new_Matcher_f32_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<f32, f32>::new_MatcherBase_f32_ref(p1 as *const MatcherBase<f32, f32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_f32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_2ee0a(this: *mut Self) {
        MatcherBase::<f32, f32>::internal_dtor_5580e(this as *mut MatcherBase<f32, f32>);
    }

    #[inline]
    pub unsafe fn ctor_MatcherInterface_f32_ref_ptr(this: *mut Self, impl_: *const MatcherInterface<*const f32>) {
        MatcherBase::<f32, f32>::ctor_f32_ref(this as *mut MatcherBase<f32, f32>, impl_);
        (*this).base.base.vptr = &raw const Matcher_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_f32_void(this: *mut Self, m: *mut EqMatcher<f32>) {
        MatcherBase::<f32, f32>::ctor_EqMatcher_f32_void(this as *mut MatcherBase<f32, f32>, m);
        (*this).base.base.vptr = &raw const Matcher_f32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor(this: *mut Self, value: f32) {
        *(this as *mut MatcherBase<f32, f32>) = MatcherBase::<f32, f32>::internal_new_9a6a0();
        (*this).base.base.vptr = &raw const Matcher_f32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<f32>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_f32_void(t_1.p(), {
                t_2 = Eq::<f32>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_i32 {
    pub base: MatcherBase<i32, i32>,
}

impl rt::Destroy for Matcher_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_i32) { Matcher_i32::dtor(this) }
}

pub static Matcher_i32_VTABLE: rt::Const<(rt::VTable<Matcher_vtable<i32, Matcher_i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_vtable::<i32, Matcher_i32> {
            destroy: Matcher_i32::dtor,
            delete: |p0| unsafe {
                Matcher_i32::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<i32, i32>::internal_DescribeTo_ostream_ptr_const_a6d1b(
                    p0 as *const MatcherBase<i32, i32>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<i32, i32>::internal_DescribeNegationTo_ostream_ptr_const_709b3(
                    p0 as *const MatcherBase<i32, i32>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_i32 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        let mut this =
            Self { base: MatcherBase::<i32, i32>::new_MatcherBase_i32_ref(p1 as *const MatcherBase<i32, i32>) };
        this.base.base.vptr = &raw const Matcher_i32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<i32, i32>::op_assign(this as *mut MatcherBase<i32, i32>, p1 as *mut MatcherBase<i32, i32>);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<i32, i32>::internal_dtor_c1061(this as *mut MatcherBase<i32, i32>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_i32_void(this: *mut Self, m: *mut EqMatcher<i32>) {
        MatcherBase::<i32, i32>::internal_ctor_EqMatcher_i32_void_EqMatcher_i32_ref_276_add06(
            this as *mut MatcherBase<i32, i32>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_i32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<i32, i32>) = MatcherBase::<i32, i32>::internal_new_c1614();
        (*this).base.base.vptr = &raw const Matcher_i32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<i32>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_i32_void(t_1.p(), {
                t_2 = Eq::<i32>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<isize, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<isize, isize>) { Matcher::<isize, isize>::testing_dtor_bbd55(this) }
}

pub static Matcher_isize_VTABLE: rt::Const<(rt::VTable<Matcher_isize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_isize_vtable {
        destroy: Matcher::<isize, isize>::testing_dtor_bbd55,
        delete: |p0| unsafe {
            Matcher::<isize, isize>::testing_dtor_bbd55(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<isize, isize>::internal_DescribeTo_ostream_ptr_const_90c97(
                p0 as *const MatcherBase<isize, isize>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<isize, isize>::internal_DescribeNegationTo_ostream_ptr_const_5080e(
                p0 as *const MatcherBase<isize, isize>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<isize, isize> {
    #[inline]
    pub unsafe fn new_Matcher_isize_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<isize, isize>::new_MatcherBase_isize_ref(p1 as *const MatcherBase<isize, isize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_isize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_bbd55(this: *mut Self) {
        MatcherBase::<isize, isize>::internal_dtor_11663(this as *mut MatcherBase<isize, isize>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_isize_void(this: *mut Self, m: *mut EqMatcher<isize>) {
        MatcherBase::<isize, isize>::ctor_EqMatcher_isize_void(this as *mut MatcherBase<isize, isize>, m);
        (*this).base.base.vptr = &raw const Matcher_isize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_isize(this: *mut Self, value: isize) {
        *(this as *mut MatcherBase<isize, isize>) = MatcherBase::<isize, isize>::internal_new_e9766();
        (*this).base.base.vptr = &raw const Matcher_isize_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<isize>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_isize_void(t_1.p(), {
                t_2 = Eq::<isize>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask>) {
        Matcher::<unique_ptr_IdleTask, unique_ptr_IdleTask>::testing_dtor_37a18(this)
    }
}

pub static Matcher_unique_ptr_IdleTask_VTABLE: rt::Const<(rt::VTable<Matcher_unique_ptr_IdleTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_unique_ptr_IdleTask_vtable {
            destroy: Matcher::<unique_ptr_IdleTask, unique_ptr_IdleTask>::testing_dtor_37a18,
            delete: |p0| unsafe {
                Matcher::<unique_ptr_IdleTask, unique_ptr_IdleTask>::testing_dtor_37a18(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_DescribeTo_ostream_ptr_const_83221(
                    p0 as *const MatcherBase<unique_ptr_IdleTask, unique_ptr_IdleTask>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_DescribeNegationTo_ostream_ptr_const_e2c10(p0 as *const MatcherBase<unique_ptr_IdleTask, unique_ptr_IdleTask>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask> {
    #[inline]
    pub unsafe fn new_Matcher_unique_ptr_IdleTask_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::new_MatcherBase_unique_ptr_IdleTask_ref(
                p1 as *const MatcherBase<unique_ptr_IdleTask, unique_ptr_IdleTask>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_unique_ptr_IdleTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_37a18(this: *mut Self) {
        MatcherBase::<unique_ptr_IdleTask, unique_ptr_IdleTask>::internal_dtor_869e1(
            this as *mut MatcherBase<unique_ptr_IdleTask, unique_ptr_IdleTask>,
        );
    }
}

impl rt::Destroy for Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>) {
        Matcher::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bffb8(this)
    }
}

pub static Matcher_unique_ptr_Task_VTABLE: rt::Const<(rt::VTable<Matcher_unique_ptr_Task_vtable>,)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_unique_ptr_Task_vtable {
            destroy: Matcher::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bffb8,
            delete: |p0| unsafe {
                Matcher::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::testing_dtor_bffb8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeTo_ostream_ptr_const_e020f(p0 as *const MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_DescribeNegationTo_ostream_ptr_const_f5307(p0 as *const MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn testing_new_Matcher_unique_ptr_Task_ref_5db39(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_new_MatcherBase_unique_ptr_Task_ref_534c5(p1 as *const MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_unique_ptr_Task_ref_befec(p1: *mut Self) -> Self {
        let mut this = Self { base: MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_new_MatcherBase_unique_ptr_Task_ref_b5d40(p1 as *mut MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_bffb8(this: *mut Self) {
        MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_dtor_bbd9b(
            this as *mut MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_f05c0(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_b85a7(this as *mut MatcherBase<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>, m);
        (*this).base.base.vptr = &raw const Matcher_unique_ptr_Task_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher<u32, u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<u32, u32>) { Matcher::<u32, u32>::testing_dtor_004e8(this) }
}

pub static Matcher_u32_VTABLE: rt::Const<(rt::VTable<Matcher_u32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_u32_vtable {
        destroy: Matcher::<u32, u32>::testing_dtor_004e8,
        delete: |p0| unsafe {
            Matcher::<u32, u32>::testing_dtor_004e8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<u32, u32>::internal_DescribeTo_ostream_ptr_const_0badd(p0 as *const MatcherBase<u32, u32>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<u32, u32>::internal_DescribeNegationTo_ostream_ptr_const_65c30(
                p0 as *const MatcherBase<u32, u32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<u32, u32> {
    #[inline]
    pub unsafe fn testing_new_Matcher_u32_ref_06193(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<u32, u32>::internal_new_MatcherBase_u32_ref_857cb(p1 as *const MatcherBase<u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_u32_ref_3ed24(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<u32, u32>::internal_new_MatcherBase_u32_ref_2f798(p1 as *mut MatcherBase<u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_u32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_004e8(this: *mut Self) {
        MatcherBase::<u32, u32>::internal_dtor_2a259(this as *mut MatcherBase<u32, u32>);
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_475_75f04(this: *mut Self, m: *mut EqMatcher<u32>) {
        MatcherBase::<u32, u32>::internal_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_276_1f559(
            this as *mut MatcherBase<u32, u32>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_u32_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_u32(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<u32, u32>) = MatcherBase::<u32, u32>::internal_new_e0ea1();
        (*this).base.base.vptr = &raw const Matcher_u32_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u32>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_u32_void_EqMatcher_u32_ref_475_75f04(t_1.p(), {
                t_2 = Eq::<u32>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<usize, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<usize, usize>) { Matcher::<usize, usize>::testing_dtor_aa797(this) }
}

pub static Matcher_usize_VTABLE: rt::Const<(rt::VTable<Matcher_usize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_usize_vtable {
        destroy: Matcher::<usize, usize>::testing_dtor_aa797,
        delete: |p0| unsafe {
            Matcher::<usize, usize>::testing_dtor_aa797(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<usize, usize>::internal_DescribeTo_ostream_ptr_const_74edb(
                p0 as *const MatcherBase<usize, usize>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<usize, usize>::internal_DescribeNegationTo_ostream_ptr_const_9af45(
                p0 as *const MatcherBase<usize, usize>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<usize, usize> {
    #[inline]
    pub unsafe fn testing_new_Matcher_usize_ref_a379f(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<usize, usize>::internal_new_MatcherBase_usize_ref_70d88(
                p1 as *const MatcherBase<usize, usize>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_usize_ref_5ad28(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<usize, usize>::internal_new_MatcherBase_usize_ref_b35d0(
                p1 as *mut MatcherBase<usize, usize>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_usize_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_aa797(this: *mut Self) {
        MatcherBase::<usize, usize>::internal_dtor_d87bc(this as *mut MatcherBase<usize, usize>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_usize_void(this: *mut Self, m: *mut EqMatcher<usize>) {
        MatcherBase::<usize, usize>::ctor_EqMatcher_usize_void(this as *mut MatcherBase<usize, usize>, m);
        (*this).base.base.vptr = &raw const Matcher_usize_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_usize(this: *mut Self, value: usize) {
        *(this as *mut MatcherBase<usize, usize>) = MatcherBase::<usize, usize>::internal_new_9ba2f();
        (*this).base.base.vptr = &raw const Matcher_usize_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<usize>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_usize_void(t_1.p(), {
                t_2 = Eq::<usize>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*mut Isolate, *mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*mut Isolate, *mut Isolate>) {
        Matcher::<*mut Isolate, *mut Isolate>::testing_dtor_b1757(this)
    }
}

pub static Matcher_Isolate_ptr_VTABLE: rt::Const<(rt::VTable<Matcher_Isolate_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Isolate_ptr_vtable {
            destroy: Matcher::<*mut Isolate, *mut Isolate>::testing_dtor_b1757,
            delete: |p0| unsafe {
                Matcher::<*mut Isolate, *mut Isolate>::testing_dtor_b1757(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*mut Isolate, *mut Isolate>::internal_DescribeTo_ostream_ptr_const_fdbe1(
                    p0 as *const MatcherBase<*mut Isolate, *mut Isolate>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*mut Isolate, *mut Isolate>::internal_DescribeNegationTo_ostream_ptr_const_5257a(
                    p0 as *const MatcherBase<*mut Isolate, *mut Isolate>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*mut Isolate, *mut Isolate> {
    #[inline]
    pub unsafe fn testing_new_Matcher_Isolate_ptr_ref_95d1f(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*mut Isolate, *mut Isolate>::internal_new_MatcherBase_Isolate_ptr_ref_ce9f3(
                p1 as *const MatcherBase<*mut Isolate, *mut Isolate>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Isolate_ptr_ref_481d7(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*mut Isolate, *mut Isolate>::internal_new_MatcherBase_Isolate_ptr_ref_372cf(
                p1 as *mut MatcherBase<*mut Isolate, *mut Isolate>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_b1757(this: *mut Self) {
        MatcherBase::<*mut Isolate, *mut Isolate>::internal_dtor_f893f(
            this as *mut MatcherBase<*mut Isolate, *mut Isolate>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_4891a(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*mut Isolate, *mut Isolate>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_18c94(
            this as *mut MatcherBase<*mut Isolate, *mut Isolate>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_Isolate_ptr_void(this: *mut Self, m: *mut EqMatcher<*mut Isolate>) {
        MatcherBase::<*mut Isolate, *mut Isolate>::ctor_EqMatcher_Isolate_ptr_void(
            this as *mut MatcherBase<*mut Isolate, *mut Isolate>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, value: *mut Isolate) {
        *(this as *mut MatcherBase<*mut Isolate, *mut Isolate>) =
            MatcherBase::<*mut Isolate, *mut Isolate>::internal_new_4834f();
        (*this).base.base.vptr = &raw const Matcher_Isolate_ptr_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut Isolate>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_Isolate_ptr_void(t_1.p(), {
                t_2 = Eq::<*mut Isolate>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_Local_Object {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Local_Object) { Matcher_Local_Object::testing_dtor_899b5(this) }
}

pub static Matcher_Local_Object_VTABLE: rt::Const<(rt::VTable<Matcher_Local_Object_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Local_Object_vtable {
            destroy: Matcher_Local_Object::testing_dtor_899b5,
            delete: |p0| unsafe {
                Matcher_Local_Object::testing_dtor_899b5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Local_Object::internal_DescribeTo_ostream_ptr_const_3357f(
                    p0 as *const MatcherBase_Local_Object,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Local_Object::internal_DescribeNegationTo_ostream_ptr_const_43067(
                    p0 as *const MatcherBase_Local_Object,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Local_Object {
    #[inline]
    pub unsafe fn testing_new_Matcher_Local_Object_ref_c426d(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase_Local_Object::internal_new_MatcherBase_Local_Object_ref_5616f(
                p1 as *const MatcherBase_Local_Object,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Local_Object_ref_ce27f(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase_Local_Object::internal_new_MatcherBase_Local_Object_ref_9c9f0(
                p1 as *mut MatcherBase_Local_Object,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Local_Object_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_899b5(this: *mut Self) {
        MatcherBase_Local_Object::internal_dtor_2b280(this as *mut MatcherBase_Local_Object);
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_a0a01(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase_Local_Object::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_bd2ea(
            this as *mut MatcherBase_Local_Object,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Local_Object_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl rt::Destroy for Matcher_Local_SharedArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Local_SharedArrayBuffer) {
        Matcher_Local_SharedArrayBuffer::testing_dtor_0aa1b(this)
    }
}

pub static Matcher_Local_SharedArrayBuffer_VTABLE: rt::Const<(rt::VTable<Matcher_Local_SharedArrayBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Local_SharedArrayBuffer_vtable {
            destroy: Matcher_Local_SharedArrayBuffer::testing_dtor_0aa1b,
            delete: |p0| unsafe {
                Matcher_Local_SharedArrayBuffer::testing_dtor_0aa1b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Local_SharedArrayBuffer::internal_DescribeTo_ostream_ptr_const_f21e0(
                    p0 as *const MatcherBase_Local_SharedArrayBuffer,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Local_SharedArrayBuffer::internal_DescribeNegationTo_ostream_ptr_const_5e0ce(
                    p0 as *const MatcherBase_Local_SharedArrayBuffer,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Local_SharedArrayBuffer {
    #[inline]
    pub unsafe fn testing_new_Matcher_Local_SharedArrayBuffer_ref_dd89d(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase_Local_SharedArrayBuffer::internal_new_MatcherBase_Local_SharedArrayBuffer_ref_24463(
                p1 as *const MatcherBase_Local_SharedArrayBuffer,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Local_SharedArrayBuffer_ref_903a4(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase_Local_SharedArrayBuffer::internal_new_MatcherBase_Local_SharedArrayBuffer_ref_09791(
                p1 as *mut MatcherBase_Local_SharedArrayBuffer,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_0aa1b(this: *mut Self) {
        MatcherBase_Local_SharedArrayBuffer::internal_dtor_98089(this as *mut MatcherBase_Local_SharedArrayBuffer);
    }

    #[inline]
    pub unsafe fn ctor_12c4(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        MatcherBase_Local_SharedArrayBuffer::ctor_a453(this as *mut MatcherBase_Local_SharedArrayBuffer, m);
        (*this).base.base.vptr = &raw const Matcher_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_Local_SharedArrayBuffer(this: *mut Self, value: Local<SharedArrayBuffer>) {
        *(this as *mut MatcherBase_Local_SharedArrayBuffer) = MatcherBase_Local_SharedArrayBuffer::internal_new_f0625();
        (*this).base.base.vptr = &raw const Matcher_Local_SharedArrayBuffer_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<Local<SharedArrayBuffer>>);
            rt::temp!(t_1, Self);
            Self::ctor_12c4(t_1.p(), {
                t_2 = Eq::<Local<SharedArrayBuffer>>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_FunctionRef_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_FunctionRef_fn) { Matcher_FunctionRef_fn::testing_dtor_d731a(this) }
}

pub static Matcher_FunctionRef_fn_VTABLE: rt::Const<(rt::VTable<Matcher_FunctionRef_fn_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_FunctionRef_fn_vtable {
            destroy: Matcher_FunctionRef_fn::testing_dtor_d731a,
            delete: |p0| unsafe {
                Matcher_FunctionRef_fn::testing_dtor_d731a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_FunctionRef_fn::internal_DescribeTo_ostream_ptr_const_5fd3c(
                    p0 as *const MatcherBase_FunctionRef_fn,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_FunctionRef_fn::internal_DescribeNegationTo_ostream_ptr_const_32cc5(
                    p0 as *const MatcherBase_FunctionRef_fn,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_FunctionRef_fn {
    #[inline]
    pub unsafe fn new_Matcher_FunctionRef_fn_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase_FunctionRef_fn::new_MatcherBase_FunctionRef_fn_ref(
                p1 as *const MatcherBase_FunctionRef_fn,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_FunctionRef_fn_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_d731a(this: *mut Self) {
        MatcherBase_FunctionRef_fn::internal_dtor_70868(this as *mut MatcherBase_FunctionRef_fn);
    }
}

impl rt::Destroy for Matcher<ExternalReference, ExternalReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<ExternalReference, ExternalReference>) {
        Matcher::<ExternalReference, ExternalReference>::testing_dtor_44f87(this)
    }
}

pub static Matcher_ExternalReference_VTABLE: rt::Const<(rt::VTable<Matcher_ExternalReference_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_ExternalReference_vtable {
            destroy: Matcher::<ExternalReference, ExternalReference>::testing_dtor_44f87,
            delete: |p0| unsafe {
                Matcher::<ExternalReference, ExternalReference>::testing_dtor_44f87(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<ExternalReference, ExternalReference>::internal_DescribeTo_ostream_ptr_const_66107(
                    p0 as *const MatcherBase<ExternalReference, ExternalReference>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<ExternalReference, ExternalReference>::internal_DescribeNegationTo_ostream_ptr_const_47b5b(
                    p0 as *const MatcherBase<ExternalReference, ExternalReference>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<ExternalReference, ExternalReference> {
    #[inline]
    pub unsafe fn new_Matcher_ExternalReference_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<ExternalReference, ExternalReference>::new_MatcherBase_ExternalReference_ref(
                p1 as *const MatcherBase<ExternalReference, ExternalReference>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_44f87(this: *mut Self) {
        MatcherBase::<ExternalReference, ExternalReference>::internal_dtor_a7c24(
            this as *mut MatcherBase<ExternalReference, ExternalReference>,
        );
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_ExternalReference_void(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        MatcherBase::<ExternalReference, ExternalReference>::ctor_EqMatcher_ExternalReference_void(
            this as *mut MatcherBase<ExternalReference, ExternalReference>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_ExternalReference(this: *mut Self, value: ExternalReference) {
        *(this as *mut MatcherBase<ExternalReference, ExternalReference>) =
            MatcherBase::<ExternalReference, ExternalReference>::internal_new_f3768();
        (*this).base.base.vptr = &raw const Matcher_ExternalReference_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<ExternalReference>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_ExternalReference_void(t_1.p(), {
                t_2 = Eq::<ExternalReference>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher_Handle_HeapObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_Handle_HeapObject) { Matcher_Handle_HeapObject::testing_dtor_91d19(this) }
}

pub static Matcher_Handle_HeapObject_VTABLE: rt::Const<(rt::VTable<Matcher_Handle_HeapObject_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Handle_HeapObject_vtable {
            destroy: Matcher_Handle_HeapObject::testing_dtor_91d19,
            delete: |p0| unsafe {
                Matcher_Handle_HeapObject::testing_dtor_91d19(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_Handle_HeapObject::internal_DescribeTo_ostream_ptr_const_145cd(
                    p0 as *const MatcherBase_Handle_HeapObject,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_Handle_HeapObject::internal_DescribeNegationTo_ostream_ptr_const_f590a(
                    p0 as *const MatcherBase_Handle_HeapObject,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher_Handle_HeapObject {
    #[inline]
    pub unsafe fn new_Matcher_Handle_HeapObject_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase_Handle_HeapObject::new_MatcherBase_Handle_HeapObject_ref(
                p1 as *const MatcherBase_Handle_HeapObject,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_91d19(this: *mut Self) {
        MatcherBase_Handle_HeapObject::internal_dtor_0c0a2(this as *mut MatcherBase_Handle_HeapObject);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_Handle_HeapObject_void(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        MatcherBase_Handle_HeapObject::ctor_EqMatcher_Handle_HeapObject_void(
            this as *mut MatcherBase_Handle_HeapObject,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_Handle_HeapObject(this: *mut Self, value: Handle<HeapObject>) {
        *(this as *mut MatcherBase_Handle_HeapObject) = MatcherBase_Handle_HeapObject::internal_new_3847d();
        (*this).base.base.vptr = &raw const Matcher_Handle_HeapObject_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<Handle<HeapObject>>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_Handle_HeapObject_void(t_1.p(), {
                t_2 = Eq::<Handle<HeapObject>>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<MachineRepresentation, MachineRepresentation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<MachineRepresentation, MachineRepresentation>) {
        Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(this)
    }
}

pub static Matcher_MachineRepresentation_VTABLE: rt::Const<(rt::VTable<Matcher_MachineRepresentation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_MachineRepresentation_vtable {
            destroy: Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842,
            delete: |p0| unsafe {
                Matcher::<MachineRepresentation, MachineRepresentation>::testing_dtor_f0842(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_08f95(p0 as *const MatcherBase<u8, u8>, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_3dae3(
                    p0 as *const MatcherBase<u8, u8>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<MachineRepresentation, MachineRepresentation> {
    #[inline]
    pub unsafe fn new_Matcher_MachineRepresentation_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<u8, u8>::new_MatcherBase_MachineRepresentation_ref(p1 as *const MatcherBase<u8, u8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_f0842(this: *mut Self) {
        MatcherBase::<u8, u8>::internal_dtor_2f768(this as *mut MatcherBase<u8, u8>);
    }

    #[inline]
    pub unsafe fn ctor_f6f7(this: *mut Self, m: *mut EqMatcher<u8>) {
        MatcherBase::<u8, u8>::ctor_5758(this as *mut MatcherBase<u8, u8>, m);
        (*this).base.base.vptr = &raw const Matcher_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_MachineRepresentation(this: *mut Self, value: MachineRepresentation) {
        *(this as *mut MatcherBase<u8, u8>) = MatcherBase::<u8, u8>::internal_new_55310();
        (*this).base.base.vptr = &raw const Matcher_MachineRepresentation_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u8>);
            rt::temp!(t_1, Self);
            Self::ctor_f6f7(t_1.p(), {
                t_2 = Eq::<MachineRepresentation>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<MachineType, MachineType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<MachineType, MachineType>) {
        Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(this)
    }
}

pub static Matcher_MachineType_VTABLE: rt::Const<(rt::VTable<Matcher_MachineType_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_MachineType_vtable {
            destroy: Matcher::<MachineType, MachineType>::testing_dtor_9f0ac,
            delete: |p0| unsafe {
                Matcher::<MachineType, MachineType>::testing_dtor_9f0ac(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<MachineType, MachineType>::internal_DescribeTo_ostream_ptr_const_87c54(
                    p0 as *const MatcherBase<MachineType, MachineType>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<MachineType, MachineType>::internal_DescribeNegationTo_ostream_ptr_const_45f3f(
                    p0 as *const MatcherBase<MachineType, MachineType>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<MachineType, MachineType> {
    #[inline]
    pub unsafe fn new_Matcher_MachineType_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<MachineType, MachineType>::new_MatcherBase_MachineType_ref(
                p1 as *const MatcherBase<MachineType, MachineType>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_MachineType_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_9f0ac(this: *mut Self) {
        MatcherBase::<MachineType, MachineType>::internal_dtor_fee01(
            this as *mut MatcherBase<MachineType, MachineType>,
        );
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_MachineType_void(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        MatcherBase::<MachineType, MachineType>::ctor_EqMatcher_MachineType_void(
            this as *mut MatcherBase<MachineType, MachineType>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_MachineType_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_MachineType(this: *mut Self, value: MachineType) {
        *(this as *mut MatcherBase<MachineType, MachineType>) =
            MatcherBase::<MachineType, MachineType>::internal_new_0cbb2();
        (*this).base.base.vptr = &raw const Matcher_MachineType_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<MachineType>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_MachineType_void(t_1.p(), {
                t_2 = Eq::<MachineType>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut BasicBlock, *mut BasicBlock>) {
        Matcher::<*const *mut BasicBlock, *mut BasicBlock>::testing_dtor_f4ec4(this)
    }
}

pub static Matcher_BasicBlock_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_BasicBlock_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_BasicBlock_ptr_ref_vtable {
            destroy: Matcher::<*const *mut BasicBlock, *mut BasicBlock>::testing_dtor_f4ec4,
            delete: |p0| unsafe {
                Matcher::<*const *mut BasicBlock, *mut BasicBlock>::testing_dtor_f4ec4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_DescribeTo_ostream_ptr_const_692a4(
                    p0 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_DescribeNegationTo_ostream_ptr_const_2d63a(p0 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline]
    pub unsafe fn testing_new_Matcher_BasicBlock_ptr_ref_ref_89d87(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_new_MatcherBase_BasicBlock_ptr_ref_ref_ffeba(p1 as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_BasicBlock_ptr_ref_ref_fcf76(p1: *mut Self) -> Self {
        let mut this = Self { base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_new_MatcherBase_BasicBlock_ptr_ref_ref_98827(p1 as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_f4ec4(this: *mut Self) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_dtor_6faee(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
        );
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_BasicBlock_ptr_void(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::ctor_EqMatcher_BasicBlock_ptr_void(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_BasicBlock_ptr_ref(this: *mut Self, value: *mut BasicBlock) {
        *(this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>) =
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::internal_new_38a23();
        (*this).base.base.vptr = &raw const Matcher_BasicBlock_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut BasicBlock>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_BasicBlock_ptr_void(t_1.p(), {
                t_2 = Eq::<*mut BasicBlock>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

pub static Matcher_ContextAccess_VTABLE: rt::Const<(rt::VTable<Matcher_ContextAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_ContextAccess_vtable {
            destroy: Matcher::<ContextAccess, ContextAccess>::testing_dtor_5b1d6,
            delete: |p0| unsafe {
                Matcher::<ContextAccess, ContextAccess>::testing_dtor_5b1d6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<ContextAccess, ContextAccess>::internal_DescribeTo_ostream_ptr_const_2f6b9(
                    p0 as *const MatcherBase<ContextAccess, ContextAccess>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<ContextAccess, ContextAccess>::internal_DescribeNegationTo_ostream_ptr_const_c0f34(
                    p0 as *const MatcherBase<ContextAccess, ContextAccess>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<ContextAccess, ContextAccess> {
    #[inline]
    pub unsafe fn new_Matcher_ContextAccess_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<ContextAccess, ContextAccess>::new_MatcherBase_ContextAccess_ref(
                p1 as *const MatcherBase<ContextAccess, ContextAccess>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_ContextAccess_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5b1d6(this: *mut Self) {
        MatcherBase::<ContextAccess, ContextAccess>::internal_dtor_caa37(
            this as *mut MatcherBase<ContextAccess, ContextAccess>,
        );
    }
}

pub static Matcher_ElementAccess_VTABLE: rt::Const<(rt::VTable<Matcher_ElementAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_ElementAccess_vtable {
            destroy: Matcher::<ElementAccess, ElementAccess>::testing_dtor_0c022,
            delete: |p0| unsafe {
                Matcher::<ElementAccess, ElementAccess>::testing_dtor_0c022(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeTo_ostream_ptr_const_3a6d5(
                    p0 as *const MatcherBase<ElementAccess, ElementAccess>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<ElementAccess, ElementAccess>::internal_DescribeNegationTo_ostream_ptr_const_eaec4(
                    p0 as *const MatcherBase<ElementAccess, ElementAccess>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<ElementAccess, ElementAccess> {
    #[inline]
    pub unsafe fn new_Matcher_ElementAccess_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<ElementAccess, ElementAccess>::new_MatcherBase_ElementAccess_ref(
                p1 as *const MatcherBase<ElementAccess, ElementAccess>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_ElementAccess_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_0c022(this: *mut Self) {
        MatcherBase::<ElementAccess, ElementAccess>::internal_dtor_99c2d(
            this as *mut MatcherBase<ElementAccess, ElementAccess>,
        );
    }
}

impl rt::Destroy for Matcher<FieldAccess, FieldAccess> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<FieldAccess, FieldAccess>) {
        Matcher::<FieldAccess, FieldAccess>::testing_dtor_5acd9(this)
    }
}

pub static Matcher_FieldAccess_VTABLE: rt::Const<(rt::VTable<Matcher_FieldAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_FieldAccess_vtable {
            destroy: Matcher::<FieldAccess, FieldAccess>::testing_dtor_5acd9,
            delete: |p0| unsafe {
                Matcher::<FieldAccess, FieldAccess>::testing_dtor_5acd9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeTo_ostream_ptr_const_50a98(
                    p0 as *const MatcherBase<FieldAccess, FieldAccess>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<FieldAccess, FieldAccess>::internal_DescribeNegationTo_ostream_ptr_const_b2e96(
                    p0 as *const MatcherBase<FieldAccess, FieldAccess>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<FieldAccess, FieldAccess> {
    #[inline]
    pub unsafe fn new_Matcher_FieldAccess_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<FieldAccess, FieldAccess>::new_MatcherBase_FieldAccess_ref(
                p1 as *const MatcherBase<FieldAccess, FieldAccess>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5acd9(this: *mut Self) {
        MatcherBase::<FieldAccess, FieldAccess>::internal_dtor_661a6(
            this as *mut MatcherBase<FieldAccess, FieldAccess>,
        );
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_FieldAccess_void(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        MatcherBase::<FieldAccess, FieldAccess>::ctor_EqMatcher_FieldAccess_void(
            this as *mut MatcherBase<FieldAccess, FieldAccess>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_FieldAccess(this: *mut Self, value: FieldAccess) {
        *(this as *mut MatcherBase<FieldAccess, FieldAccess>) =
            MatcherBase::<FieldAccess, FieldAccess>::internal_new_e6baa();
        (*this).base.base.vptr = &raw const Matcher_FieldAccess_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<FieldAccess>);
            rt::temp!(t_1, Self);
            Self::ctor_EqMatcher_FieldAccess_void(t_1.p(), {
                t_2 = Eq_FieldAccess(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

pub static Matcher_IfValueParameters_VTABLE: rt::Const<(rt::VTable<Matcher_IfValueParameters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_IfValueParameters_vtable {
            destroy: Matcher::<IfValueParameters, IfValueParameters>::testing_dtor_8e66d,
            delete: |p0| unsafe {
                Matcher::<IfValueParameters, IfValueParameters>::testing_dtor_8e66d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<IfValueParameters, IfValueParameters>::internal_DescribeTo_ostream_ptr_const_478ca(
                    p0 as *const MatcherBase<IfValueParameters, IfValueParameters>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<IfValueParameters, IfValueParameters>::internal_DescribeNegationTo_ostream_ptr_const_b668e(
                    p0 as *const MatcherBase<IfValueParameters, IfValueParameters>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<IfValueParameters, IfValueParameters> {
    #[inline]
    pub unsafe fn new_Matcher_IfValueParameters_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<IfValueParameters, IfValueParameters>::new_MatcherBase_IfValueParameters_ref(
                p1 as *const MatcherBase<IfValueParameters, IfValueParameters>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_IfValueParameters_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_8e66d(this: *mut Self) {
        MatcherBase::<IfValueParameters, IfValueParameters>::internal_dtor_c03bf(
            this as *mut MatcherBase<IfValueParameters, IfValueParameters>,
        );
    }
}

impl rt::Destroy for Matcher<*mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*mut Node, *mut Node>) {
        Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(this)
    }
}

pub static Matcher_Node_ptr_VTABLE: rt::Const<(rt::VTable<Matcher_Node_ptr_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_Node_ptr_vtable {
        destroy: Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e,
        delete: |p0| unsafe {
            Matcher::<*mut Node, *mut Node>::testing_dtor_e5e6e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<*mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_4da4f(
                p0 as *const MatcherBase<*mut Node, *mut Node>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<*mut Node, *mut Node>::internal_DescribeNegationTo_ostream_ptr_const_85b07(
                p0 as *const MatcherBase<*mut Node, *mut Node>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<*mut Node, *mut Node> {
    #[inline]
    pub unsafe fn testing_new_Matcher_Node_ptr_ref_ed5f4(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*mut Node, *mut Node>::internal_new_MatcherBase_Node_ptr_ref_4995e(
                p1 as *const MatcherBase<*mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Node_ptr_ref_171d8(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*mut Node, *mut Node>::internal_new_MatcherBase_Node_ptr_ref_7403a(
                p1 as *mut MatcherBase<*mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_e5e6e(this: *mut Self) {
        MatcherBase::<*mut Node, *mut Node>::internal_dtor_636d0(this as *mut MatcherBase<*mut Node, *mut Node>);
    }

    /// Constructs a null matcher.  Needed for storing Matcher objects in STL
    /// containers.  A default-constructed matcher is not yet initialized.  You
    /// cannot use it until a valid value has been assigned to it.
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: MatcherBase::<*mut Node, *mut Node>::internal_new_baafd(), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_ctor_MatcherInterface_Node_ptr_ref_ptr_cc6a2(
        this: *mut Self,
        impl_: *const MatcherInterface<*const *mut Node>,
    ) {
        MatcherBase::<*mut Node, *mut Node>::internal_ctor_Node_ptr_ref_MatcherInterface_Node_ptr_ref_ptr_269_81a08(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            impl_,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_Node_ptr_MatcherInterface_Node_ptr_ptr_void_ptr_469(
        this: *mut Self,
        impl_: *const MatcherInterface<*mut Node>,
        p2: *mut rt::c_void,
    ) {
        MatcherBase::<*mut Node, *mut Node>::ctor_Node_ptr(this as *mut MatcherBase<*mut Node, *mut Node>, impl_);
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
        this: *mut Self,
        m: *const AnythingMatcher,
    ) {
        MatcherBase::<*mut Node, *mut Node>::internal_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_276_83834(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_475_a602c(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        MatcherBase::<*mut Node, *mut Node>::internal_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_276_8ed27(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Context_void(this: *mut Self, m: *mut EqMatcher<TNode<Context>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Context_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_HeapObject_void(this: *mut Self, m: *mut EqMatcher<TNode<HeapObject>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_HeapObject_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_IntPtrT_void(this: *mut Self, m: *mut EqMatcher<TNode<IntPtrT>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_IntPtrT_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Object_void(this: *mut Self, m: *mut EqMatcher<TNode<Object>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Object_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Uint32T_void(this: *mut Self, m: *mut EqMatcher<TNode<Uint32T>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Uint32T_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_TNode_Word32T_void(this: *mut Self, m: *mut EqMatcher<TNode<Word32T>>) {
        MatcherBase::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Word32T_void(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_475_892ee(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        MatcherBase::<*mut Node, *mut Node>::internal_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_276_b13af(
            this as *mut MatcherBase<*mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_Node_ptr(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*mut Node, *mut Node>) = MatcherBase::<*mut Node, *mut Node>::internal_new_baafd();
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut Node>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_475_892ee(t_1.p(), {
                t_2 = Eq::<*mut Node>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_THAT(foo, nullptr) instead of EXPECT_THAT(foo, IsNull()) for smart
    /// pointer types.
    ///
    /// The second argument is needed to avoid capturing literal '0'.
    pub unsafe fn testing_ctor_mutrtcvoid_mutrtcvoid_void_ptr_925_cb6f8(
        this: *mut Self,
        p1: *mut rt::c_void,
        p2: *mut rt::c_void,
    ) {
        *(this as *mut MatcherBase<*mut Node, *mut Node>) = MatcherBase::<*mut Node, *mut Node>::internal_new_baafd();
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut rt::c_void>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_475_a602c(t_1.p(), {
                t_2 = Eq_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const *mut Node, *mut Node>) {
        Matcher::<*const *mut Node, *mut Node>::testing_dtor_d7273(this)
    }
}

pub static Matcher_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<Matcher_Node_ptr_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_Node_ptr_ref_vtable {
            destroy: Matcher::<*const *mut Node, *mut Node>::testing_dtor_d7273,
            delete: |p0| unsafe {
                Matcher::<*const *mut Node, *mut Node>::testing_dtor_d7273(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::internal_DescribeTo_ostream_ptr_const_86e79(
                    p0 as *const MatcherBase<*const *mut Node, *mut Node>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::internal_DescribeNegationTo_ostream_ptr_const_d3578(
                    p0 as *const MatcherBase<*const *mut Node, *mut Node>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const *mut Node, *mut Node> {
    #[inline]
    pub unsafe fn testing_new_Matcher_Node_ptr_ref_ref_12905(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::internal_new_MatcherBase_Node_ptr_ref_ref_19dbd(
                p1 as *const MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Node_ptr_ref_ref_f0465(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::internal_new_MatcherBase_Node_ptr_ref_ref_40d71(
                p1 as *mut MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_d7273(this: *mut Self) {
        MatcherBase::<*const *mut Node, *mut Node>::internal_dtor_15b14(
            this as *mut MatcherBase<*const *mut Node, *mut Node>,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_MatcherInterface_Node_ptr_ref_ptr_1a095(
        this: *mut Self,
        impl_: *const MatcherInterface<*const *mut Node>,
    ) {
        MatcherBase::<*const *mut Node, *mut Node>::internal_ctor_Node_ptr_ref_MatcherInterface_Node_ptr_ref_ptr_269_e66e3(this as *mut MatcherBase<*const *mut Node, *mut Node>, impl_);
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_475_aad28(
        this: *mut Self,
        m: *mut EqMatcher<*mut rt::c_void>,
    ) {
        MatcherBase::<*const *mut Node, *mut Node>::internal_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_276_2a4c2(this as *mut MatcherBase<*const *mut Node, *mut Node>, m);
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn testing_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_475_31959(
        this: *mut Self,
        m: *mut EqMatcher<*mut Node>,
    ) {
        MatcherBase::<*const *mut Node, *mut Node>::internal_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_276_7bad7(this as *mut MatcherBase<*const *mut Node, *mut Node>, m);
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_Node_ptr_ref(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*const *mut Node, *mut Node>) =
            MatcherBase::<*const *mut Node, *mut Node>::internal_new_da621();
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut Node>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_Node_ptr_void_EqMatcher_Node_ptr_ref_475_31959(t_1.p(), {
                t_2 = Eq::<*mut Node>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }

    pub unsafe fn testing_ctor_mutrtcvoid_mutrtcvoid_void_ptr_925_dd6c8(
        this: *mut Self,
        p1: *mut rt::c_void,
        p2: *mut rt::c_void,
    ) {
        *(this as *mut MatcherBase<*const *mut Node, *mut Node>) =
            MatcherBase::<*const *mut Node, *mut Node>::internal_new_da621();
        (*this).base.base.vptr = &raw const Matcher_Node_ptr_ref_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<*mut rt::c_void>);
            rt::temp!(t_1, Self);
            Self::testing_ctor_EqMatcher_mutrtcvoid_void_EqMatcher_mutrtcvoid_ref_475_aad28(t_1.p(), {
                t_2 = Eq_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_NumberOperationHint {
    pub base: MatcherBase<u8, u8>,
}

impl rt::Destroy for Matcher_NumberOperationHint {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_NumberOperationHint) { Matcher_NumberOperationHint::dtor(this) }
}

pub static Matcher_NumberOperationHint_VTABLE: rt::Const<(
    rt::VTable<Matcher_vtable<NumberOperationHint, Matcher_NumberOperationHint>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_vtable::<NumberOperationHint, Matcher_NumberOperationHint> {
        destroy: Matcher_NumberOperationHint::dtor,
        delete: |p0| unsafe {
            Matcher_NumberOperationHint::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<u8, u8>::internal_DescribeTo_ostream_ptr_const_8d4b5(p0 as *const MatcherBase<u8, u8>, p1)
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<u8, u8>::internal_DescribeNegationTo_ostream_ptr_const_b83c9(
                p0 as *const MatcherBase<u8, u8>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher_NumberOperationHint {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<u8, u8>::new_MatcherBase_NumberOperationHint_ref(p1 as *const MatcherBase<u8, u8>),
        };
        this.base.base.vptr = &raw const Matcher_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<u8, u8>::op_assign(this as *mut MatcherBase<u8, u8>, p1 as *mut MatcherBase<u8, u8>);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<u8, u8>::internal_dtor_96564(this as *mut MatcherBase<u8, u8>);
    }

    #[inline]
    pub unsafe fn ctor_39c4(this: *mut Self, m: *mut EqMatcher<u8>) {
        MatcherBase::<u8, u8>::ctor_aeb9(this as *mut MatcherBase<u8, u8>, m);
        (*this).base.base.vptr = &raw const Matcher_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor(this: *mut Self, value: NumberOperationHint) {
        *(this as *mut MatcherBase<u8, u8>) = MatcherBase::<u8, u8>::internal_new_0b168();
        (*this).base.base.vptr = &raw const Matcher_NumberOperationHint_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<u8>);
            rt::temp!(t_1, Self);
            Self::ctor_39c4(t_1.p(), {
                t_2 = Eq::<NumberOperationHint>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

pub static Matcher_ObjectAccess_VTABLE: rt::Const<(rt::VTable<Matcher_ObjectAccess_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_ObjectAccess_vtable {
            destroy: Matcher::<ObjectAccess, ObjectAccess>::testing_dtor_5d4e3,
            delete: |p0| unsafe {
                Matcher::<ObjectAccess, ObjectAccess>::testing_dtor_5d4e3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<ObjectAccess, ObjectAccess>::internal_DescribeTo_ostream_ptr_const_5eb74(
                    p0 as *const MatcherBase<ObjectAccess, ObjectAccess>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<ObjectAccess, ObjectAccess>::internal_DescribeNegationTo_ostream_ptr_const_2213c(
                    p0 as *const MatcherBase<ObjectAccess, ObjectAccess>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<ObjectAccess, ObjectAccess> {
    #[inline]
    pub unsafe fn new_Matcher_ObjectAccess_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<ObjectAccess, ObjectAccess>::new_MatcherBase_ObjectAccess_ref(
                p1 as *const MatcherBase<ObjectAccess, ObjectAccess>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_ObjectAccess_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_5d4e3(this: *mut Self) {
        MatcherBase::<ObjectAccess, ObjectAccess>::internal_dtor_57c92(
            this as *mut MatcherBase<ObjectAccess, ObjectAccess>,
        );
    }
}

pub static Matcher_StackSlotRepresentation_VTABLE: rt::Const<(rt::VTable<Matcher_StackSlotRepresentation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_StackSlotRepresentation_vtable {
            destroy: Matcher::<StackSlotRepresentation, StackSlotRepresentation>::testing_dtor_483a0,
            delete: |p0| unsafe {
                Matcher::<StackSlotRepresentation, StackSlotRepresentation>::testing_dtor_483a0(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_DescribeTo_ostream_ptr_const_4514c(p0 as *const MatcherBase<StackSlotRepresentation, StackSlotRepresentation>, p1)
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_DescribeNegationTo_ostream_ptr_const_848f1(p0 as *const MatcherBase<StackSlotRepresentation, StackSlotRepresentation>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<StackSlotRepresentation, StackSlotRepresentation> {
    #[inline]
    pub unsafe fn new_Matcher_StackSlotRepresentation_ref(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::new_MatcherBase_StackSlotRepresentation_ref(p1 as *const MatcherBase<StackSlotRepresentation, StackSlotRepresentation>), _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const Matcher_StackSlotRepresentation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_483a0(this: *mut Self) {
        MatcherBase::<StackSlotRepresentation, StackSlotRepresentation>::internal_dtor_52fee(
            this as *mut MatcherBase<StackSlotRepresentation, StackSlotRepresentation>,
        );
    }
}

impl rt::Destroy for Matcher<StoreRepresentation, StoreRepresentation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<StoreRepresentation, StoreRepresentation>) {
        Matcher::<StoreRepresentation, StoreRepresentation>::testing_dtor_9f932(this)
    }
}

pub static Matcher_StoreRepresentation_VTABLE: rt::Const<(rt::VTable<Matcher_StoreRepresentation_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_StoreRepresentation_vtable {
            destroy: Matcher::<StoreRepresentation, StoreRepresentation>::testing_dtor_9f932,
            delete: |p0| unsafe {
                Matcher::<StoreRepresentation, StoreRepresentation>::testing_dtor_9f932(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_DescribeTo_ostream_ptr_const_c0d37(
                    p0 as *const MatcherBase<StoreRepresentation, StoreRepresentation>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_DescribeNegationTo_ostream_ptr_const_0c42e(p0 as *const MatcherBase<StoreRepresentation, StoreRepresentation>, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<StoreRepresentation, StoreRepresentation> {
    #[inline]
    pub unsafe fn new_Matcher_StoreRepresentation_ref(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<StoreRepresentation, StoreRepresentation>::new_MatcherBase_StoreRepresentation_ref(
                p1 as *const MatcherBase<StoreRepresentation, StoreRepresentation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_9f932(this: *mut Self) {
        MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_dtor_70304(
            this as *mut MatcherBase<StoreRepresentation, StoreRepresentation>,
        );
    }

    #[inline]
    pub unsafe fn ctor_848b(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        MatcherBase::<StoreRepresentation, StoreRepresentation>::ctor_856d(
            this as *mut MatcherBase<StoreRepresentation, StoreRepresentation>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_StoreRepresentation(this: *mut Self, value: StoreRepresentation) {
        *(this as *mut MatcherBase<StoreRepresentation, StoreRepresentation>) =
            MatcherBase::<StoreRepresentation, StoreRepresentation>::internal_new_03f78();
        (*this).base.base.vptr = &raw const Matcher_StoreRepresentation_VTABLE.0.0.slots as *const rt::Table;
        {
            let mut t_2 = rt::room!(EqMatcher<StoreRepresentation>);
            rt::temp!(t_1, Self);
            Self::ctor_848b(t_1.p(), {
                t_2 = Eq::<StoreRepresentation>(value);
                &raw mut t_2
            });
            Self::op_assign(this, t_1.live());
        }
    }
}

impl rt::Destroy for Matcher<Status, Status> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<Status, Status>) { Matcher::<Status, Status>::testing_dtor_7adda(this) }
}

pub static Matcher_Status_VTABLE: rt::Const<(rt::VTable<Matcher_Status_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_Status_vtable {
        destroy: Matcher::<Status, Status>::testing_dtor_7adda,
        delete: |p0| unsafe {
            Matcher::<Status, Status>::testing_dtor_7adda(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<Status, Status>::internal_DescribeTo_ostream_ptr_const_2fc9f(
                p0 as *const MatcherBase<Status, Status>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<Status, Status>::internal_DescribeNegationTo_ostream_ptr_const_7403e(
                p0 as *const MatcherBase<Status, Status>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl Matcher<Status, Status> {
    #[inline]
    pub unsafe fn testing_new_Matcher_Status_ref_f886a(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<Status, Status>::internal_new_MatcherBase_Status_ref_75bc9(
                p1 as *const MatcherBase<Status, Status>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Status_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_Status_ref_12767(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<Status, Status>::internal_new_MatcherBase_Status_ref_a012f(
                p1 as *mut MatcherBase<Status, Status>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const Matcher_Status_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_7adda(this: *mut Self) {
        MatcherBase::<Status, Status>::internal_dtor_fa72e(this as *mut MatcherBase<Status, Status>);
    }

    #[inline]
    pub unsafe fn ctor_Status(this: *mut Self, impl_: *const MatcherInterface<Status>, p2: *mut rt::c_void) {
        MatcherBase::<Status, Status>::ctor_Status(this as *mut MatcherBase<Status, Status>, impl_);
        (*this).base.base.vptr = &raw const Matcher_Status_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher_string_ref {
    #[inline]
    pub unsafe fn ctor_EqMatcher_const_i8_ptr_ref_void(this: *mut Self, m: *const EqMatcher<*const i8>) {
        MatcherBase::<*const string, string>::ctor_EqMatcher_const_i8_ptr_ref_void(
            this as *mut MatcherBase<*const string, string>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_ref_void(this: *mut Self, m: *const EqMatcher<string>) {
        MatcherBase::<*const string, string>::ctor_EqMatcher_string_ref_void(
            this as *mut MatcherBase<*const string, string>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

/// The PolymorphicMatcher class template makes it easy to implement a
/// polymorphic matcher (i.e. a matcher that can match values of more
/// than one type, e.g. Eq(n) and NotNull()).
///
/// To define a polymorphic matcher, a user should provide an Impl
/// class that has a DescribeTo() method and a DescribeNegationTo()
/// method, and define a member function (or member function template)
///
///   bool MatchAndExplain(const Value& value,
///                        MatchResultListener* listener) const;
///
/// See the definition of NotNull() for a complete example.
impl rt::Destroy for PolymorphicMatcher<EndsWithMatcher_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<EndsWithMatcher_string>) {
        PolymorphicMatcher::<EndsWithMatcher_string>::testing_dtor_83e80(this)
    }
}

impl PolymorphicMatcher<EndsWithMatcher_string> {
    #[inline]
    pub unsafe fn testing_ctor_PolymorphicMatcher_EndsWithMatcher_string_ref_abcb6(this: *mut Self, p1: *const Self) {
        EndsWithMatcher_string::internal_ctor_EndsWithMatcher_string_ref_219eb(
            &raw mut (*this).impl_,
            &raw const (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_PolymorphicMatcher_EndsWithMatcher_string_ref_490ef(this: *mut Self, p1: *mut Self) {
        EndsWithMatcher_string::internal_ctor_EndsWithMatcher_string_ref_78f27(
            &raw mut (*this).impl_,
            &raw mut (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_dtor_83e80(this: *mut Self) { EndsWithMatcher_string::dtor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, an_impl: *const EndsWithMatcher_string) {
        EndsWithMatcher_string::internal_ctor_EndsWithMatcher_string_ref_219eb(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn testing_to_Matcher_string_ref_string_ref_const_629_91940(
        ret: *mut Matcher_string_ref,
        this: *const Self,
    ) {
        let p_1 =
            rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<EndsWithMatcher_string, *const string>>())
                as *mut PolymorphicMatcher_MonomorphicImpl<EndsWithMatcher_string, *const string>;
        PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::ctor(
            p_1,
            &raw const (*this).impl_,
        );
        Matcher_string_ref::ctor_MatcherInterface_string_ref_ptr(ret, p_1 as *const MatcherInterface<*const string>);
    }
}

impl rt::Destroy for PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>) {
        PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::testing_dtor_f9c14(this)
    }
}

impl PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState> {
    #[inline]
    pub unsafe fn testing_dtor_f9c14(this: *mut Self) {
        FieldMatcher_GCConfig_EmbedderStackState::dtor(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn ctor_FieldMatcher_GCConfig_EmbedderStackState_ref(
        this: *mut Self,
        an_impl: *const FieldMatcher_GCConfig_EmbedderStackState,
    ) {
        FieldMatcher_GCConfig_EmbedderStackState::ctor(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn to_Matcher_GCConfig_GCConfig(ret: *mut Matcher<GCConfig, GCConfig>, this: *const Self) {
        let p_1 = rt::operator_new(size_of::<
            PolymorphicMatcher_MonomorphicImpl<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>,
        >())
            as *mut PolymorphicMatcher_MonomorphicImpl<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>;
        PolymorphicMatcher_MonomorphicImpl::<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>::ctor_FieldMatcher_GCConfig_EmbedderStackState_ref(p_1, &raw const (*this).impl_);
        Matcher::<GCConfig, GCConfig>::ctor_MatcherInterface_GCConfig_ref_ptr(
            ret,
            p_1 as *const MatcherInterface<*const GCConfig>,
        );
    }
}

impl rt::Destroy for PolymorphicMatcher<HasSubstrMatcher_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<HasSubstrMatcher_string>) {
        PolymorphicMatcher::<HasSubstrMatcher_string>::testing_dtor_0388e(this)
    }
}

impl PolymorphicMatcher<HasSubstrMatcher_string> {
    #[inline]
    pub unsafe fn testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_0baa4(this: *mut Self, p1: *const Self) {
        HasSubstrMatcher_string::internal_ctor_HasSubstrMatcher_string_ref_ed7c6(
            &raw mut (*this).impl_,
            &raw const (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_PolymorphicMatcher_HasSubstrMatcher_string_ref_9d523(this: *mut Self, p1: *mut Self) {
        HasSubstrMatcher_string::internal_ctor_HasSubstrMatcher_string_ref_83509(
            &raw mut (*this).impl_,
            &raw mut (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_dtor_0388e(this: *mut Self) { HasSubstrMatcher_string::dtor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn ctor_HasSubstrMatcher_string_ref(this: *mut Self, an_impl: *const HasSubstrMatcher_string) {
        HasSubstrMatcher_string::internal_ctor_HasSubstrMatcher_string_ref_ed7c6(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn testing_to_Matcher_string_ref_string_ref_const_629_4e9ee(
        ret: *mut Matcher_string_ref,
        this: *const Self,
    ) {
        let p_1 =
            rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<HasSubstrMatcher_string, *const string>>())
                as *mut PolymorphicMatcher_MonomorphicImpl<HasSubstrMatcher_string, *const string>;
        PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::ctor_HasSubstrMatcher_string_ref(
            p_1,
            &raw const (*this).impl_,
        );
        Matcher_string_ref::ctor_MatcherInterface_string_ref_ptr(ret, p_1 as *const MatcherInterface<*const string>);
    }
}

impl rt::Destroy for PolymorphicMatcher<MatchesRegexMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<MatchesRegexMatcher>) {
        PolymorphicMatcher::<MatchesRegexMatcher>::testing_dtor_6492f(this)
    }
}

impl PolymorphicMatcher<MatchesRegexMatcher> {
    #[inline]
    pub unsafe fn testing_dtor_6492f(this: *mut Self) { MatchesRegexMatcher::dtor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn new_MatchesRegexMatcher_ref(an_impl: *const MatchesRegexMatcher) -> Self {
        Self { impl_: MatchesRegexMatcher::new(an_impl) }
    }

    #[inline]
    pub unsafe fn testing_to_Matcher_string_ref_string_ref_const_629_4eea3(
        ret: *mut Matcher_string_ref,
        this: *const Self,
    ) {
        Matcher_string_ref::ctor_MatcherInterface_string_ref_ptr(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<MatchesRegexMatcher, *const string>>())
                    as *mut PolymorphicMatcher_MonomorphicImpl<MatchesRegexMatcher, *const string>,
                PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::new_MatchesRegexMatcher_ref(
                    &raw const (*this).impl_,
                ),
            ) as *const MatcherInterface<*const string>,
        );
    }
}

impl rt::Destroy for PolymorphicMatcher<StartsWithMatcher_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<StartsWithMatcher_string>) {
        PolymorphicMatcher::<StartsWithMatcher_string>::testing_dtor_137c1(this)
    }
}

impl PolymorphicMatcher<StartsWithMatcher_string> {
    #[inline]
    pub unsafe fn ctor_PolymorphicMatcher_StartsWithMatcher_string_ref(this: *mut Self, p1: *mut Self) {
        StartsWithMatcher_string::internal_ctor_StartsWithMatcher_string_ref_ea1d0(
            &raw mut (*this).impl_,
            &raw mut (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_dtor_137c1(this: *mut Self) { StartsWithMatcher_string::dtor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn ctor_StartsWithMatcher_string_ref(this: *mut Self, an_impl: *const StartsWithMatcher_string) {
        StartsWithMatcher_string::internal_ctor_StartsWithMatcher_string_ref_bf476(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn testing_to_Matcher_string_ref_string_ref_const_629_0c320(
        ret: *mut Matcher_string_ref,
        this: *const Self,
    ) {
        let p_1 =
            rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<StartsWithMatcher_string, *const string>>())
                as *mut PolymorphicMatcher_MonomorphicImpl<StartsWithMatcher_string, *const string>;
        PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::ctor_StartsWithMatcher_string_ref(p_1, &raw const (*this).impl_);
        Matcher_string_ref::ctor_MatcherInterface_string_ref_ptr(ret, p_1 as *const MatcherInterface<*const string>);
    }
}

impl rt::Destroy for PolymorphicMatcher<StrEqualityMatcher_string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<StrEqualityMatcher_string>) {
        PolymorphicMatcher::<StrEqualityMatcher_string>::testing_dtor_30b50(this)
    }
}

impl PolymorphicMatcher<StrEqualityMatcher_string> {
    #[inline]
    pub unsafe fn ctor_PolymorphicMatcher_StrEqualityMatcher_string_ref(this: *mut Self, p1: *mut Self) {
        StrEqualityMatcher_string::internal_ctor_StrEqualityMatcher_string_ref_efb05(
            &raw mut (*this).impl_,
            &raw mut (*p1).impl_,
        );
    }

    #[inline]
    pub unsafe fn testing_dtor_30b50(this: *mut Self) { StrEqualityMatcher_string::dtor(&raw mut (*this).impl_); }

    #[inline]
    pub unsafe fn ctor_StrEqualityMatcher_string_ref(this: *mut Self, an_impl: *const StrEqualityMatcher_string) {
        StrEqualityMatcher_string::internal_ctor_StrEqualityMatcher_string_ref_0bbdc(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn to_Matcher_i8_ptr_ref_i8_ptr_ref(ret: *mut Matcher<*const *mut i8, *mut i8>, this: *const Self) {
        let p_1 = rt::operator_new(size_of::<
            PolymorphicMatcher_MonomorphicImpl<StrEqualityMatcher_string, *const *mut i8>,
        >()) as *mut PolymorphicMatcher_MonomorphicImpl<StrEqualityMatcher_string, *const *mut i8>;
        PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::ctor_StrEqualityMatcher_string_ref(p_1, &raw const (*this).impl_);
        Matcher::<*const *mut i8, *mut i8>::ctor_MatcherInterface_i8_ptr_ref_ptr(
            ret,
            p_1 as *const MatcherInterface<*const *mut i8>,
        );
    }
}

impl PolymorphicMatcher<IsEmptyMatcher> {
    #[inline]
    pub unsafe fn to_Matcher_unordered_set_string_ref_unordered_set_string_ref(
        ret: *mut Matcher<*const unordered_set_string, unordered_set_string>,
        this: *const Self,
    ) {
        Matcher::<*const unordered_set_string, unordered_set_string>::ctor_MatcherInterface_unordered_set_string_ref_ptr(ret, rt::new_at(rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<IsEmptyMatcher, *const unordered_set_string>>()) as *mut PolymorphicMatcher_MonomorphicImpl<IsEmptyMatcher, *const unordered_set_string>, PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::new_IsEmptyMatcher_ref((*this).impl_)) as *const MatcherInterface<*const unordered_set_string>);
    }
}

impl PolymorphicMatcher<IsNullMatcher> {
    #[inline]
    pub unsafe fn to_Matcher_unique_ptr_Task_ref_unique_ptr_Task_ref(
        ret: *mut Matcher<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
        this: *const Self,
    ) {
        Matcher::<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>::ctor_MatcherInterface_unique_ptr_Task_ref_ptr(ret, rt::new_at(rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>>()) as *mut PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>, PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_new_IsNullMatcher_ref_2f2c1((*this).impl_)) as *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>);
    }

    #[inline]
    pub unsafe fn to_Matcher_Node_ptr_ref_Node_ptr_ref(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        this: *const Self,
    ) {
        Matcher::<*const *mut Node, *mut Node>::testing_ctor_MatcherInterface_Node_ptr_ref_ptr_1a095(ret, rt::new_at(rt::operator_new(size_of::<PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const *mut Node>>()) as *mut PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const *mut Node>, PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::testing_new_IsNullMatcher_ref_a50c6((*this).impl_)) as *const MatcherInterface<*const *mut Node>);
    }
}

pub static PolymorphicMatcher_EndsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<EndsWithMatcher_string, *const string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<EndsWithMatcher_string, *const string> { destroy: PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::testing_dtor_9fe5b, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::testing_dtor_9fe5b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::testing_DescribeTo_ostream_ptr_const_abd79, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::testing_DescribeNegationTo_ostream_ptr_const_7a6db, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<EndsWithMatcher_string, *const string>::testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_32816 } },
));

impl PolymorphicMatcher_MonomorphicImpl<EndsWithMatcher_string, *const string> {
    #[inline]
    pub unsafe fn testing_dtor_9fe5b(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_EndsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        EndsWithMatcher_string::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::testing_dtor_6dda5(this as *mut MatcherInterface<*const string>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, impl_: *const EndsWithMatcher_string) {
        *(this as *mut MatcherInterface<*const string>) = MatcherInterface::<*const string>::testing_new_ba011();
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_EndsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        EndsWithMatcher_string::internal_ctor_EndsWithMatcher_string_ref_219eb(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_abd79(this: *const Self, os: *mut ostream) {
        EndsWithMatcher_string::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_7a6db(this: *const Self, os: *mut ostream) {
        EndsWithMatcher_string::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_32816(
        this: *const Self,
        x: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        EndsWithMatcher_string::MatchAndExplain_string(&raw const (*this).impl_, x, listener)
    }
}

pub static PolymorphicMatcher_a673_MonomorphicImpl_GCConfig_ref_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                PolymorphicMatcher_MonomorphicImpl_vtable::<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig> {
                    destroy: PolymorphicMatcher_MonomorphicImpl::<
                        FieldMatcher_GCConfig_EmbedderStackState,
                        *const GCConfig,
                    >::testing_dtor_d332e,
                    delete: |p0| unsafe {
                        PolymorphicMatcher_MonomorphicImpl::<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig>::testing_dtor_d332e(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    DescribeTo: PolymorphicMatcher_MonomorphicImpl::<
                        FieldMatcher_GCConfig_EmbedderStackState,
                        *const GCConfig,
                    >::testing_DescribeTo_ostream_ptr_const_22c1e,
                    DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<
                        FieldMatcher_GCConfig_EmbedderStackState,
                        *const GCConfig,
                    >::testing_DescribeNegationTo_ostream_ptr_const_706f1,
                    MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<
                        FieldMatcher_GCConfig_EmbedderStackState,
                        *const GCConfig,
                    >::MatchAndExplain_GCConfig_ref,
                },
        },
    ),
);

impl PolymorphicMatcher_MonomorphicImpl<FieldMatcher_GCConfig_EmbedderStackState, *const GCConfig> {
    #[inline]
    pub unsafe fn testing_dtor_d332e(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_a673_MonomorphicImpl_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
        FieldMatcher_GCConfig_EmbedderStackState::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const GCConfig>::testing_dtor_fa1ca(this as *mut MatcherInterface<*const GCConfig>);
    }

    #[inline]
    pub unsafe fn ctor_FieldMatcher_GCConfig_EmbedderStackState_ref(
        this: *mut Self,
        impl_: *const FieldMatcher_GCConfig_EmbedderStackState,
    ) {
        *(this as *mut MatcherInterface<*const GCConfig>) = MatcherInterface::<*const GCConfig>::testing_new_b7f8f();
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_a673_MonomorphicImpl_GCConfig_ref_VTABLE.0.0.slots as *const rt::Table;
        FieldMatcher_GCConfig_EmbedderStackState::ctor(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_22c1e(this: *const Self, os: *mut ostream) {
        FieldMatcher_GCConfig_EmbedderStackState::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_706f1(this: *const Self, os: *mut ostream) {
        FieldMatcher_GCConfig_EmbedderStackState::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn MatchAndExplain_GCConfig_ref(
        this: *const Self,
        x: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        FieldMatcher_GCConfig_EmbedderStackState::MatchAndExplain_GCConfig(&raw const (*this).impl_, x, listener)
    }
}

pub static PolymorphicMatcher_HasSubstrMatcher_string_MonomorphicImpl_string_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<HasSubstrMatcher_string, *const string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<HasSubstrMatcher_string, *const string> { destroy: PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::testing_dtor_0c005, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::testing_dtor_0c005(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::testing_DescribeTo_ostream_ptr_const_ac4fb, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::testing_DescribeNegationTo_ostream_ptr_const_5e4fc, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<HasSubstrMatcher_string, *const string>::testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_29df3 } },
));

impl PolymorphicMatcher_MonomorphicImpl<HasSubstrMatcher_string, *const string> {
    #[inline]
    pub unsafe fn testing_dtor_0c005(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_HasSubstrMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        HasSubstrMatcher_string::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::testing_dtor_6dda5(this as *mut MatcherInterface<*const string>);
    }

    #[inline]
    pub unsafe fn ctor_HasSubstrMatcher_string_ref(this: *mut Self, impl_: *const HasSubstrMatcher_string) {
        *(this as *mut MatcherInterface<*const string>) = MatcherInterface::<*const string>::testing_new_ba011();
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_HasSubstrMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        HasSubstrMatcher_string::internal_ctor_HasSubstrMatcher_string_ref_ed7c6(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_ac4fb(this: *const Self, os: *mut ostream) {
        HasSubstrMatcher_string::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_5e4fc(this: *const Self, os: *mut ostream) {
        HasSubstrMatcher_string::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_29df3(
        this: *const Self,
        x: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        HasSubstrMatcher_string::MatchAndExplain_string(&raw const (*this).impl_, x, listener)
    }
}

pub static PolymorphicMatcher_IsEmptyMatcher_MonomorphicImpl_unordered_set_string_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<IsEmptyMatcher, *const unordered_set_string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<IsEmptyMatcher, *const unordered_set_string> { destroy: PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::testing_dtor_aa36b, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::testing_dtor_aa36b(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::testing_DescribeTo_ostream_ptr_const_725a4, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::testing_DescribeNegationTo_ostream_ptr_const_42a1b, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<IsEmptyMatcher, *const unordered_set_string>::MatchAndExplain_unordered_set_string_ref } },
));

impl PolymorphicMatcher_MonomorphicImpl<IsEmptyMatcher, *const unordered_set_string> {
    #[inline]
    pub unsafe fn testing_dtor_aa36b(this: *mut Self) {
        MatcherInterface::<*const unordered_set_string>::testing_dtor_876f9(
            this as *mut MatcherInterface<*const unordered_set_string>,
        );
    }

    #[inline]
    pub unsafe fn new_IsEmptyMatcher_ref(impl_: IsEmptyMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const unordered_set_string>::testing_new_a9ac7(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr =
            &raw const PolymorphicMatcher_IsEmptyMatcher_MonomorphicImpl_unordered_set_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_725a4(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeTo(os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_42a1b(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeNegationTo(os);
    }

    #[inline]
    pub unsafe fn MatchAndExplain_unordered_set_string_ref(
        this: *const Self,
        x: *const unordered_set_string,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.MatchAndExplain_unordered_set_string(x, listener)
    }
}

pub static PolymorphicMatcher_IsNullMatcher_MonomorphicImpl_unique_ptr_Task_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1> { destroy: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_dtor_4fb37, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_dtor_4fb37(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_DescribeTo_ostream_ptr_const_8ebcf, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::testing_DescribeNegationTo_ostream_ptr_const_dad71, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1>::MatchAndExplain_unique_ptr_Task_ref } },
));

impl PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const __Cr_unique_ptr_Task_abff1> {
    #[inline]
    pub unsafe fn testing_dtor_4fb37(this: *mut Self) {
        MatcherInterface::<*const __Cr_unique_ptr_Task_abff1>::testing_dtor_11e7c(
            this as *mut MatcherInterface<*const __Cr_unique_ptr_Task_abff1>,
        );
    }

    #[inline]
    pub unsafe fn testing_new_IsNullMatcher_ref_2f2c1(impl_: IsNullMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const __Cr_unique_ptr_Task_abff1>::testing_new_bdace(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr =
            &raw const PolymorphicMatcher_IsNullMatcher_MonomorphicImpl_unique_ptr_Task_ref_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_8ebcf(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeTo(os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_dad71(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeNegationTo(os);
    }

    #[inline]
    pub unsafe fn MatchAndExplain_unique_ptr_Task_ref(
        this: *const Self,
        x: *const __Cr_unique_ptr_Task_abff1,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.MatchAndExplain_unique_ptr_Task(*x, listener)
    }
}

pub static PolymorphicMatcher_IsNullMatcher_MonomorphicImpl_Node_ptr_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<IsNullMatcher, *const *mut Node>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<IsNullMatcher, *const *mut Node> { destroy: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::testing_dtor_5ac81, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::testing_dtor_5ac81(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::testing_DescribeTo_ostream_ptr_const_ba123, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::testing_DescribeNegationTo_ostream_ptr_const_92fc4, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<IsNullMatcher, *const *mut Node>::MatchAndExplain_Node_ptr_ref } },
));

impl PolymorphicMatcher_MonomorphicImpl<IsNullMatcher, *const *mut Node> {
    #[inline]
    pub unsafe fn testing_dtor_5ac81(this: *mut Self) {
        MatcherInterface::<*const *mut Node>::testing_dtor_1348d(this as *mut MatcherInterface<*const *mut Node>);
    }

    #[inline]
    pub unsafe fn testing_new_IsNullMatcher_ref_a50c6(impl_: IsNullMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const *mut Node>::testing_new_a03b1(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const PolymorphicMatcher_IsNullMatcher_MonomorphicImpl_Node_ptr_ref_VTABLE.0.0.slots
            as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_ba123(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeTo(os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_92fc4(this: *const Self, os: *mut ostream) {
        (*this).impl_.DescribeNegationTo(os);
    }

    #[inline]
    pub unsafe fn MatchAndExplain_Node_ptr_ref(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.MatchAndExplain_Node_ptr(*x, listener)
    }
}

pub static PolymorphicMatcher_MatchesRegexMatcher_MonomorphicImpl_string_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<MatchesRegexMatcher, *const string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<MatchesRegexMatcher, *const string> { destroy: PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::testing_dtor_7768a, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::testing_dtor_7768a(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::testing_DescribeTo_ostream_ptr_const_6939d, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::testing_DescribeNegationTo_ostream_ptr_const_2d071, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<MatchesRegexMatcher, *const string>::testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_5b152 } },
));

impl PolymorphicMatcher_MonomorphicImpl<MatchesRegexMatcher, *const string> {
    #[inline]
    pub unsafe fn testing_dtor_7768a(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_MatchesRegexMatcher_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        MatchesRegexMatcher::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::testing_dtor_6dda5(this as *mut MatcherInterface<*const string>);
    }

    #[inline]
    pub unsafe fn new_MatchesRegexMatcher_ref(impl_: *const MatchesRegexMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::testing_new_ba011(),
            impl_: MatchesRegexMatcher::new(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr =
            &raw const PolymorphicMatcher_MatchesRegexMatcher_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_6939d(this: *const Self, os: *mut ostream) {
        MatchesRegexMatcher::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_2d071(this: *const Self, os: *mut ostream) {
        MatchesRegexMatcher::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_5b152(
        this: *const Self,
        x: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatchesRegexMatcher::MatchAndExplain_string(&raw const (*this).impl_, x, listener)
    }
}

pub static PolymorphicMatcher_StartsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<StartsWithMatcher_string, *const string>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<StartsWithMatcher_string, *const string> { destroy: PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::testing_dtor_0baaa, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::testing_dtor_0baaa(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::testing_DescribeTo_ostream_ptr_const_5e428, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::testing_DescribeNegationTo_ostream_ptr_const_62687, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<StartsWithMatcher_string, *const string>::testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_cecd8 } },
));

impl PolymorphicMatcher_MonomorphicImpl<StartsWithMatcher_string, *const string> {
    #[inline]
    pub unsafe fn testing_dtor_0baaa(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_StartsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        StartsWithMatcher_string::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::testing_dtor_6dda5(this as *mut MatcherInterface<*const string>);
    }

    #[inline]
    pub unsafe fn ctor_StartsWithMatcher_string_ref(this: *mut Self, impl_: *const StartsWithMatcher_string) {
        *(this as *mut MatcherInterface<*const string>) = MatcherInterface::<*const string>::testing_new_ba011();
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_StartsWithMatcher_string_MonomorphicImpl_string_ref_VTABLE.0.0.slots
                as *const rt::Table;
        StartsWithMatcher_string::internal_ctor_StartsWithMatcher_string_ref_bf476(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_5e428(this: *const Self, os: *mut ostream) {
        StartsWithMatcher_string::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_62687(this: *const Self, os: *mut ostream) {
        StartsWithMatcher_string::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_MatchAndExplain_string_ref_MatchResultListener_ptr_const_cecd8(
        this: *const Self,
        x: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        StartsWithMatcher_string::MatchAndExplain_string(&raw const (*this).impl_, x, listener)
    }
}

pub static PolymorphicMatcher_StrEqualityMatcher_string_MonomorphicImpl_i8_ptr_ref_VTABLE: rt::Const<(rt::VTable<PolymorphicMatcher_MonomorphicImpl_vtable<StrEqualityMatcher_string, *const *mut i8>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: PolymorphicMatcher_MonomorphicImpl_vtable::<StrEqualityMatcher_string, *const *mut i8> { destroy: PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::testing_dtor_a9931, delete: |p0| unsafe {
        PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::testing_dtor_a9931(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, DescribeTo: PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::testing_DescribeTo_ostream_ptr_const_1e717, DescribeNegationTo: PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::testing_DescribeNegationTo_ostream_ptr_const_6c047, MatchAndExplain: PolymorphicMatcher_MonomorphicImpl::<StrEqualityMatcher_string, *const *mut i8>::MatchAndExplain } },
));

impl PolymorphicMatcher_MonomorphicImpl<StrEqualityMatcher_string, *const *mut i8> {
    #[inline]
    pub unsafe fn testing_dtor_a9931(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_StrEqualityMatcher_string_MonomorphicImpl_i8_ptr_ref_VTABLE.0.0.slots
                as *const rt::Table;
        StrEqualityMatcher_string::dtor(&raw mut (*this).impl_);
        MatcherInterface::<*const *mut i8>::testing_dtor_fe0b1(this as *mut MatcherInterface<*const *mut i8>);
    }

    #[inline]
    pub unsafe fn ctor_StrEqualityMatcher_string_ref(this: *mut Self, impl_: *const StrEqualityMatcher_string) {
        *(this as *mut MatcherInterface<*const *mut i8>) = MatcherInterface::<*const *mut i8>::testing_new_c5576();
        (*this).base.base.vptr =
            &raw const PolymorphicMatcher_StrEqualityMatcher_string_MonomorphicImpl_i8_ptr_ref_VTABLE.0.0.slots
                as *const rt::Table;
        StrEqualityMatcher_string::internal_ctor_StrEqualityMatcher_string_ref_0bbdc(&raw mut (*this).impl_, impl_);
    }

    #[inline]
    pub unsafe fn testing_DescribeTo_ostream_ptr_const_1e717(this: *const Self, os: *mut ostream) {
        StrEqualityMatcher_string::DescribeTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn testing_DescribeNegationTo_ostream_ptr_const_6c047(this: *const Self, os: *mut ostream) {
        StrEqualityMatcher_string::DescribeNegationTo(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, x: *const *mut i8, listener: *mut MatchResultListener) -> bool {
        StrEqualityMatcher_string::MatchAndExplain_i8(&raw const (*this).impl_, *x, listener)
    }
}

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// MakeMatcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn MakeMatcher_f64_ref(ret: *mut Matcher<*const f64, f64>, impl_: *const MatcherInterface<*const f64>) {
    Matcher::<*const f64, f64>::testing_ctor_MatcherInterface_f64_ref_ptr_f3dc0(ret, impl_);
}

#[inline]
pub unsafe fn MakeMatcher_f64(ret: *mut Matcher<f64, f64>, impl_: *const MatcherInterface<f64>) {
    Matcher::<f64, f64>::ctor_f64_MatcherInterface_f64_ptr_void_ptr_469(ret, impl_, std::ptr::null_mut::<rt::c_void>());
}

#[inline]
pub unsafe fn MakeMatcher_Node_ptr(ret: *mut Matcher<*mut Node, *mut Node>, impl_: *const MatcherInterface<*mut Node>) {
    Matcher::<*mut Node, *mut Node>::ctor_Node_ptr_MatcherInterface_Node_ptr_ptr_void_ptr_469(
        ret,
        impl_,
        std::ptr::null_mut::<rt::c_void>(),
    );
}

#[inline]
pub unsafe fn MakeMatcher_Status(ret: *mut Matcher<Status, Status>, impl_: *const MatcherInterface<Status>) {
    Matcher::<Status, Status>::ctor_Status(ret, impl_, std::ptr::null_mut::<rt::c_void>());
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   MakePolymorphicMatcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn MakePolymorphicMatcher_EndsWithMatcher_string(
    ret: *mut PolymorphicMatcher<EndsWithMatcher_string>,
    impl_: *const EndsWithMatcher_string,
) {
    PolymorphicMatcher::<EndsWithMatcher_string>::ctor(ret, impl_);
}

#[inline]
pub unsafe fn MakePolymorphicMatcher_2d4f(
    ret: *mut PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>,
    impl_: *const FieldMatcher_GCConfig_EmbedderStackState,
) {
    PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::ctor_FieldMatcher_GCConfig_EmbedderStackState_ref(
        ret, impl_,
    );
}

#[inline]
pub unsafe fn MakePolymorphicMatcher_HasSubstrMatcher_string(
    ret: *mut PolymorphicMatcher<HasSubstrMatcher_string>,
    impl_: *const HasSubstrMatcher_string,
) {
    PolymorphicMatcher::<HasSubstrMatcher_string>::ctor_HasSubstrMatcher_string_ref(ret, impl_);
}

#[inline]
pub unsafe fn MakePolymorphicMatcher_MatchesRegexMatcher(
    impl_: *const MatchesRegexMatcher,
) -> PolymorphicMatcher<MatchesRegexMatcher> {
    PolymorphicMatcher::<MatchesRegexMatcher>::new_MatchesRegexMatcher_ref(impl_)
}

#[inline]
pub unsafe fn MakePolymorphicMatcher_StartsWithMatcher_string(
    ret: *mut PolymorphicMatcher<StartsWithMatcher_string>,
    impl_: *const StartsWithMatcher_string,
) {
    PolymorphicMatcher::<StartsWithMatcher_string>::ctor_StartsWithMatcher_string_ref(ret, impl_);
}

#[inline]
pub unsafe fn MakePolymorphicMatcher_StrEqualityMatcher_string(
    ret: *mut PolymorphicMatcher<StrEqualityMatcher_string>,
    impl_: *const StrEqualityMatcher_string,
) {
    PolymorphicMatcher::<StrEqualityMatcher_string>::ctor_StrEqualityMatcher_string_ref(ret, impl_);
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_657bb(
        this: *mut Self,
        p1: *const Self,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).rhs_, &raw const (*p1).rhs_);
    }
}

impl ComparisonBase<*mut rt::c_void> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(rhs: *const *mut rt::c_void) -> Self {
        Self { rhs_: std::ptr::null_mut::<rt::c_void>() }
    }

    #[inline]
    pub unsafe fn MatchAndExplain_Node_ptr(this: *const Self, lhs: *mut Node, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_Node_ptr_ref_mutrtcvoid_ref(lhs, &raw const (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8db21(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*mut rt::c_void>::Desc()),
            c" ".as_ptr(),
        );
        UniversalPrint_mutrtcvoid(&raw const (*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_7165d(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*mut rt::c_void>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_mutrtcvoid(&raw const (*this).rhs_, os);
    }
}

impl ComparisonBase<FieldAccess> {
    #[inline]
    pub unsafe fn new_FieldAccess_ref(rhs: *const FieldAccess) -> Self { Self { rhs_: *rhs } }

    #[inline]
    pub unsafe fn MatchAndExplain_FieldAccess(this: *const Self, lhs: *const FieldAccess, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_FieldAccess_ref_FieldAccess_ref(lhs, &raw const (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_7a3bd(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<FieldAccess>::Desc()), c" ".as_ptr());
        UniversalPrint_FieldAccess(&raw const (*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b710a(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<FieldAccess>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_FieldAccess(&raw const (*this).rhs_, os);
    }
}

impl ComparisonBase<*const i8> {
    #[inline]
    pub unsafe fn internal_MatchAndExplain_string_string_ref_ostream_ptr_const_698_336d0(
        this: *const Self,
        lhs: *const string,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_string_ref_i8_ptr_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0e8f1(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*const i8>::Desc()), c" ".as_ptr());
        UniversalPrint_const_i8_ptr((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_338b8(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*const i8>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_const_i8_ptr((*this).rhs_, os);
    }
}

impl ComparisonBase<f64> {
    #[inline]
    pub unsafe fn MatchAndExplain_f64(this: *const Self, lhs: f64, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_f64_ref_f64_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0dccf(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<f64>::Desc()), c" ".as_ptr());
        UniversalPrint_f64((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_18671(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<f64>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_f64((*this).rhs_, os);
    }
}

impl ComparisonBase<f32> {
    #[inline]
    pub unsafe fn MatchAndExplain_f32(this: *const Self, lhs: f32, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_f32_ref_f32_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_1e852(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<f32>::Desc()), c" ".as_ptr());
        UniversalPrint_f32((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_d6b50(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<f32>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_f32((*this).rhs_, os);
    }
}

impl ComparisonBase<isize> {
    #[inline]
    pub unsafe fn MatchAndExplain_isize(this: *const Self, lhs: isize, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_isize_ref_isize_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_cccaf(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<isize>::Desc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_19955((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_2ffc6(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<isize>::NegatedDesc()),
            c" ".as_ptr(),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_19955((*this).rhs_, os);
    }
}

impl ComparisonBase_57a1 {
    #[inline]
    pub unsafe fn MatchAndExplain_pair_const_UseCounterFeature_i32(
        this: *const Self,
        lhs: pair<u32, i32>,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_5bf1(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_11b9a(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher_pair_const_UseCounterFeature_i32::Desc()),
            c" ".as_ptr(),
        );
        UniversalPrint_pair_const_UseCounterFeature_i32(&raw const (*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_2c940(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher_pair_const_UseCounterFeature_i32::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_pair_const_UseCounterFeature_i32(&raw const (*this).rhs_, os);
    }
}

impl ComparisonBase<u32> {
    #[inline]
    pub unsafe fn MatchAndExplain_u32(this: *const Self, lhs: u32, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_u32_ref_u32_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_MatchAndExplain_usize_usize_ref_ostream_ptr_const_698_3915e(
        this: *const Self,
        lhs: usize,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_usize_ref_u32_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_c0012(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u32>::Desc()), c" ".as_ptr());
        UniversalPrint_u32((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_6b120(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u32>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_u32((*this).rhs_, os);
    }
}

impl ComparisonBase<usize> {
    #[inline]
    pub unsafe fn internal_MatchAndExplain_usize_usize_ref_ostream_ptr_const_698_64cd3(
        this: *const Self,
        lhs: usize,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_usize_ref_usize_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_90f60(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<usize>::Desc()), c" ".as_ptr());
        UniversalPrint_usize((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_1554b(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<usize>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_usize((*this).rhs_, os);
    }
}

impl ComparisonBase<u16> {
    #[inline]
    pub unsafe fn MatchAndExplain_u16(this: *const Self, lhs: u16, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_u16_ref_u16_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_2a498(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u16>::Desc()), c" ".as_ptr());
        UniversalPrint_u16((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_ee351(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u16>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_u16((*this).rhs_, os);
    }
}

impl ComparisonBase<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn MatchAndExplain_Local_SharedArrayBuffer(
        this: *const Self,
        lhs: *const Local<SharedArrayBuffer>,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_09a2(lhs, &raw const (*this).rhs_)
    }
}

impl ComparisonBase<ExternalReference> {
    #[inline]
    pub unsafe fn MatchAndExplain_ExternalReference(
        this: *const Self,
        lhs: ExternalReference,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_b08e(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_b7ca7(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<ExternalReference>::Desc()),
            c" ".as_ptr(),
        );
        UniversalPrint_ExternalReference((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_2b9a1(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<ExternalReference>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_ExternalReference((*this).rhs_, os);
    }
}

impl ComparisonBase<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn MatchAndExplain_Handle_HeapObject(
        this: *const Self,
        lhs: Handle<HeapObject>,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_73fe(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_0f235(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<Handle<HeapObject>>::Desc()),
            c" ".as_ptr(),
        );
        UniversalPrint_Handle_HeapObject((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_22859(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<Handle<HeapObject>>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_Handle_HeapObject((*this).rhs_, os);
    }
}

impl ComparisonBase<MachineType> {
    #[inline]
    pub unsafe fn MatchAndExplain_MachineType(this: *const Self, lhs: MachineType, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_MachineType_ref_MachineType_ref(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_81ea4(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<MachineType>::Desc()), c" ".as_ptr());
        UniversalPrint_MachineType((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_d40c0(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<MachineType>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_MachineType((*this).rhs_, os);
    }
}

impl ComparisonBase<StoreRepresentation> {
    #[inline]
    pub unsafe fn MatchAndExplain_StoreRepresentation(
        this: *const Self,
        lhs: StoreRepresentation,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_8a87(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_b2ca6(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<StoreRepresentation>::Desc()),
            c" ".as_ptr(),
        );
        UniversalPrint_StoreRepresentation((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_52dcc(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<StoreRepresentation>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_StoreRepresentation((*this).rhs_, os);
    }
}

impl ComparisonBase<i32> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_60b28(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<i32>::Desc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_3f3cd((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_c688f(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<i32>::NegatedDesc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_3f3cd((*this).rhs_, os);
    }
}

impl ComparisonBase<u8> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_c804f(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::Desc()), c" ".as_ptr());
        UniversalPrint_u8((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_aa8b4(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::Desc()), c" ".as_ptr());
        UniversalPrint_MachineRepresentation((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_ea955(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::Desc()), c" ".as_ptr());
        UniversalPrint_NumberOperationHint((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_7f745(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_u8((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_d7782(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_MachineRepresentation((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_4571f(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<u8>::NegatedDesc()), c" ".as_ptr());
        UniversalPrint_NumberOperationHint((*this).rhs_, os);
    }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_d464f(this: *mut Self, p1: *const Self) {
        ComparisonBase::<string>::internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_657bb(
            this as *mut ComparisonBase<string>,
            p1 as *const ComparisonBase<string>,
        );
    }
}

impl EqMatcher<*mut rt::c_void> {
    #[inline]
    pub unsafe fn new_mutrtcvoid_ref(rhs: *const *mut rt::c_void) -> Self {
        Self { base: ComparisonBase::<*mut rt::c_void>::new_mutrtcvoid_ref(rhs) }
    }
}

impl EqMatcher<FieldAccess> {
    #[inline]
    pub unsafe fn new_FieldAccess_ref(rhs: *const FieldAccess) -> Self {
        Self { base: ComparisonBase::<FieldAccess>::new_FieldAccess_ref(rhs) }
    }
}

impl MatchesRegexMatcher {
    /// Matches anything that can convert to std::string.
    ///
    /// This is a template, not just a plain function with const std::string&,
    /// because std::string_view has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn MatchAndExplain_string(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        rt::local!(s2, string);
        string::__Cr_ctor_string_ref_366d5(s2, s);
        let _s2 = rt::guard(s2);
        if (*this).full_match_ {
            RE::FullMatch_string_ref(s2, (*this).regex_.op_deref())
        } else {
            RE::PartialMatch_string_ref(s2, (*this).regex_.op_deref())
        }
    }
}

pub unsafe fn ContainsRegex_const_i8_ptr(regex: *const i8) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<RE>()) as *mut RE;
    string::ctor_0(t_2.p(), regex, rt::zeroed!(allocator<i8>));
    RE::ctor(p_1, t_2.live());
    ContainsRegex(p_1)
}

pub unsafe fn ContainsRegex_string(regex: *const string) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t_2, string);
    let p_1 = rt::operator_new(size_of::<RE>()) as *mut RE;
    string::__Cr_ctor_string_ref_366d5(t_2.p(), regex);
    RE::ctor(p_1, t_2.live());
    ContainsRegex(p_1)
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn Eq_mutrtcvoid(x: *mut rt::c_void) -> EqMatcher<*mut rt::c_void> {
    EqMatcher::<*mut rt::c_void>::new_mutrtcvoid_ref(&raw const x)
}

#[inline]
pub unsafe fn Eq_FieldAccess(x: FieldAccess) -> EqMatcher<FieldAccess> {
    EqMatcher::<FieldAccess>::new_FieldAccess_ref(&raw const x)
}
