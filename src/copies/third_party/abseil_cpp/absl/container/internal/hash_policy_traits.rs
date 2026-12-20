// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h

use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::common::globals::WasmCodePointer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::V_None_;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKey_0019, SnapshotTable_ValueNode_ptr_Snapshot};
use crate::src::compiler::turboshaft::wasm_revec_reducer::PackNode;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_AllocateOp_ptr_u32_4874b, __Cr_pair_const_AstRawString_ptr_i32_f9723,
    __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca, __Cr_pair_const_OpIndex_BaseData_24360,
    __Cr_pair_const_i32_GapMoveTargets_11e30, __Cr_pair_const_i32_GapMoveTargets_4f041,
    __Cr_pair_const_i32_GapMoveTargets_a75c9, __Cr_pair_iterator_bool_01fe7, __Cr_pair_iterator_bool_030b1,
    __Cr_pair_iterator_bool_15f7a, __Cr_pair_iterator_bool_2be56, __Cr_pair_iterator_bool_2bf16,
    __Cr_pair_iterator_bool_2d4fc, __Cr_pair_iterator_bool_38c01, __Cr_pair_iterator_bool_3e157,
    __Cr_pair_iterator_bool_411a8, __Cr_pair_iterator_bool_41c72, __Cr_pair_iterator_bool_460a8,
    __Cr_pair_iterator_bool_5332e, __Cr_pair_iterator_bool_53a16, __Cr_pair_iterator_bool_5d312,
    __Cr_pair_iterator_bool_6266b, __Cr_pair_iterator_bool_646ed, __Cr_pair_iterator_bool_6612e,
    __Cr_pair_iterator_bool_6c164, __Cr_pair_iterator_bool_6f620, __Cr_pair_iterator_bool_803b8,
    __Cr_pair_iterator_bool_81ff6, __Cr_pair_iterator_bool_8ce0f, __Cr_pair_iterator_bool_8f7e4,
    __Cr_pair_iterator_bool_95f45, __Cr_pair_iterator_bool_9b51b, __Cr_pair_iterator_bool_9debe,
    __Cr_pair_iterator_bool_9ee59, __Cr_pair_iterator_bool_a006f, __Cr_pair_iterator_bool_a01dd,
    __Cr_pair_iterator_bool_a3036, __Cr_pair_iterator_bool_a4678, __Cr_pair_iterator_bool_b212c,
    __Cr_pair_iterator_bool_b29af, __Cr_pair_iterator_bool_b7317, __Cr_pair_iterator_bool_babf6,
    __Cr_pair_iterator_bool_bf394, __Cr_pair_iterator_bool_c787b, __Cr_pair_iterator_bool_ce12d,
    __Cr_pair_iterator_bool_cefbe, __Cr_pair_iterator_bool_d41d8, __Cr_pair_iterator_bool_e3ccd,
    __Cr_pair_iterator_bool_e6929, __Cr_pair_iterator_bool_eb07a, __Cr_pair_iterator_bool_ed246,
    __Cr_pair_iterator_bool_f9c16, __Cr_pair_iterator_bool_fc32b, __Cr_pair_iterator_bool_ff541, pair_0f8d, pair_1028,
    pair_1880, pair_30cd, pair_36f9, pair_3fd4, pair_43c8, pair_48b0, pair_4984, pair_49fb, pair_61f4, pair_6e77,
    pair_71a7, pair_8932, pair_895c, pair_MemoryAddress_3e64, pair_ObjectField_Key, pair_OpIndex_6a5b,
    pair_OpIndex_BaseData, pair_OpIndex_bb46, pair_OpIndex_fc65, pair_OpIndex_i32, pair_Register_i32,
    pair_V_String__9a23, pair_a287, pair_a4f4, pair_af3d, pair_b2d4, pair_b972, pair_const_BasePage_ptr_isize,
    pair_const_BlockIndex_035c, pair_const_Block_ptr_BlockPhis, pair_const_NodeBase_ptr_Snapshot,
    pair_const_ObjectField_Key, pair_const_OpIndex_0ba2, pair_const_OpIndex_22af, pair_const_OpIndex_54da,
    pair_const_OpIndex_BlockIndex, pair_const_OpIndex_Deduplicator_ptr, pair_const_OpIndex_ZoneVector_OpIndex,
    pair_const_Phi_ptr_0bc8, pair_const_Phi_ptr_Phi_ptr, pair_const_V_String__c781, pair_const_ValueNode_ptr_isize,
    pair_const_WasmCodePointer_u32, pair_const_i32_9ae8, pair_const_i32_HeapEntry_ptr, pair_const_string_HeapEntry_ptr,
    pair_const_u32_HeapEntry_ptr, pair_const_u32_RegallocLoopInfo, pair_const_u32_Snapshot, pair_const_u32_u32,
    pair_const_usize_Handle_HeapNumber, pair_d024, pair_d9f1, pair_e08c, pair_i32_1389, pair_u32_u32,
    pair_usize_Handle_HeapNumber,
};
use crate::src::copies::lib::__vector::vector::{vector_PooledPage, vector_PooledVirtualMemory};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    EqualElement_02a9, EqualElement_036b, EqualElement_05e9, EqualElement_0b6c, EqualElement_0f82, EqualElement_148a,
    EqualElement_14aa, EqualElement_1edc, EqualElement_2019, EqualElement_22a5, EqualElement_22c8, EqualElement_2435,
    EqualElement_246a, EqualElement_2e17, EqualElement_2fa6, EqualElement_30f6, EqualElement_3645, EqualElement_378c,
    EqualElement_3ed3, EqualElement_407e, EqualElement_46c1, EqualElement_4786, EqualElement_4b9b, EqualElement_4dfc,
    EqualElement_4e33, EqualElement_4e3c, EqualElement_5428, EqualElement_579a, EqualElement_5a27, EqualElement_622d,
    EqualElement_6316, EqualElement_6eb7, EqualElement_70b4, EqualElement_75e6, EqualElement_77b5, EqualElement_78cc,
    EqualElement_7a71, EqualElement_7d3b, EqualElement_83ce, EqualElement_8811, EqualElement_8829, EqualElement_886e,
    EqualElement_8909, EqualElement_8a38, EqualElement_8bc1, EqualElement_9082, EqualElement_90c3, EqualElement_976c,
    EqualElement_99f6, EqualElement_9ae6, EqualElement_9cc8, EqualElement_Abort_ptr_Eq,
    EqualElement_AllocateElementsArray_ptr_Eq, EqualElement_AllocationBlock_ptr_Eq,
    EqualElement_ArgumentsElements_ptr_Eq, EqualElement_ArgumentsLength_ptr_Eq, EqualElement_AssertInt32_ptr_Eq,
    EqualElement_AssertPeeled_ptr_Eq, EqualElement_AssertRangeFloat64_ptr_Eq, EqualElement_AssertRangeInt32_ptr_Eq,
    EqualElement_AssumeMap_ptr_Eq, EqualElement_AssumeType_ptr_Eq, EqualElement_BasePage_ptr_Eq,
    EqualElement_BasicBlock_ptr_Eq, EqualElement_BigIntBinaryOperation_ptr_Eq, EqualElement_BigIntCompare_ptr_Eq,
    EqualElement_BigIntNegate_ptr_Eq, EqualElement_BlockIndex_equal_to_BlockIndex, EqualElement_Block_ptr_Eq,
    EqualElement_BranchIfFloat64Compare_ptr_Eq, EqualElement_BranchIfFloat64IsHole_ptr_Eq,
    EqualElement_BranchIfInt32Compare_ptr_Eq, EqualElement_BranchIfJSReceiver_ptr_Eq,
    EqualElement_BranchIfReferenceEqual_ptr_Eq, EqualElement_BranchIfRootConstant_ptr_Eq,
    EqualElement_BranchIfSmi_ptr_Eq, EqualElement_BranchIfToBooleanTrue_ptr_Eq,
    EqualElement_BranchIfTypedArrayBounds_ptr_Eq, EqualElement_BranchIfUint32Compare_ptr_Eq,
    EqualElement_BranchIfUndefinedOrNull_ptr_Eq, EqualElement_BranchIfUndetectable_ptr_Eq,
    EqualElement_BuiltinStringFromCharCode_ptr_Eq, EqualElement_CallBuiltin_ptr_Eq,
    EqualElement_CallForwardVarargs_ptr_Eq, EqualElement_CallKnownApiFunction_ptr_Eq,
    EqualElement_CallKnownBuiltin_ptr_Eq, EqualElement_CallKnownJSFunction_ptr_Eq, EqualElement_CallRuntime_ptr_Eq,
    EqualElement_CallSelf_ptr_Eq, EqualElement_CallWithArrayLike_ptr_Eq, EqualElement_CallWithSpread_ptr_Eq,
    EqualElement_Call_ptr_Eq, EqualElement_ChangeInt32ToFloat64_ptr_Eq, EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
    EqualElement_ChangeIntPtrToFloat64_ptr_Eq, EqualElement_ChangeUint32ToFloat64_ptr_Eq,
    EqualElement_CheckConstructResult_ptr_Eq, EqualElement_CheckDetectableCallable_ptr_Eq,
    EqualElement_CheckDynamicValue_ptr_Eq, EqualElement_CheckFloat64IsSmi_ptr_Eq,
    EqualElement_CheckFloat64SameValue_ptr_Eq, EqualElement_CheckHeapObject_ptr_Eq,
    EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq, EqualElement_CheckHomomorphicMap_ptr_Eq,
    EqualElement_CheckInstanceType_ptr_Eq, EqualElement_CheckInt32Condition_ptr_Eq,
    EqualElement_CheckInt32IsSmi_ptr_Eq, EqualElement_CheckIntPtrIsSmi_ptr_Eq,
    EqualElement_CheckJSDataViewBounds_ptr_Eq, EqualElement_CheckMaglevType_ptr_Eq,
    EqualElement_CheckMapsWithMigration_ptr_Eq, EqualElement_CheckMaps_ptr_Eq, EqualElement_CheckNotHole_ptr_Eq,
    EqualElement_CheckNotUndefined_ptr_Eq, EqualElement_CheckNumber_ptr_Eq, EqualElement_CheckSmi_ptr_Eq,
    EqualElement_CheckStringOrOddball_ptr_Eq, EqualElement_CheckString_ptr_Eq, EqualElement_CheckSymbol_ptr_Eq,
    EqualElement_CheckTypedArrayBounds_ptr_Eq, EqualElement_CheckTypedArrayValid_ptr_Eq,
    EqualElement_CheckUint32IsSmi_ptr_Eq, EqualElement_CheckValueEqualsInt32_ptr_Eq,
    EqualElement_CheckValueEqualsString_ptr_Eq, EqualElement_CheckValue_ptr_Eq,
    EqualElement_CheckedFloat64ToInt32_ptr_Eq, EqualElement_CheckedFloat64ToUint32_ptr_Eq,
    EqualElement_CheckedInt32ToUint32_ptr_Eq, EqualElement_CheckedIntPtrToInt32_ptr_Eq,
    EqualElement_CheckedIntPtrToUint32_ptr_Eq, EqualElement_CheckedInternalizedString_ptr_Eq,
    EqualElement_CheckedNumberToFloat64_ptr_Eq, EqualElement_CheckedNumberToInt32_ptr_Eq,
    EqualElement_CheckedObjectToIndex_ptr_Eq, EqualElement_CheckedSmiDecrement_ptr_Eq,
    EqualElement_CheckedSmiIncrement_ptr_Eq, EqualElement_CheckedSmiSizedInt32_ptr_Eq,
    EqualElement_CheckedSmiTagFloat64_ptr_Eq, EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
    EqualElement_CheckedSmiTagInt32_ptr_Eq, EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
    EqualElement_CheckedSmiTagUint32_ptr_Eq, EqualElement_CheckedSmiUntag_ptr_Eq,
    EqualElement_CheckedUint32ToInt32_ptr_Eq, EqualElement_CheckpointedJump_ptr_Eq, EqualElement_ConsStringMap_ptr_Eq,
    EqualElement_ConstantGapMove_ptr_Eq, EqualElement_ConstructForwardVarargs_ptr_Eq,
    EqualElement_ConstructWithSpread_ptr_Eq, EqualElement_Construct_ptr_Eq, EqualElement_ConvertHoleToUndefined_ptr_Eq,
    EqualElement_ConvertReceiver_ptr_Eq, EqualElement_CreateArrayLiteral_ptr_Eq, EqualElement_CreateClosure_ptr_Eq,
    EqualElement_CreateFastArrayElements_ptr_Eq, EqualElement_CreateFunctionContext_ptr_Eq,
    EqualElement_CreateObjectLiteral_ptr_Eq, EqualElement_CreateRegExpLiteral_ptr_Eq,
    EqualElement_CreateShallowArrayLiteral_ptr_Eq, EqualElement_DeadValue_ptr_Eq, EqualElement_Dead_ptr_Eq,
    EqualElement_DebugBreak_ptr_Eq, EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
    EqualElement_DefineNamedOwnGeneric_ptr_Eq, EqualElement_DeleteProperty_ptr_Eq, EqualElement_DeoptFrame_ptr_Eq,
    EqualElement_Deopt_ptr_Eq, EqualElement_FastCreateClosure_ptr_Eq, EqualElement_Float64Abs_ptr_Eq,
    EqualElement_Float64Add_ptr_Eq, EqualElement_Float64Compare_ptr_Eq, EqualElement_Float64Constant_ptr_Eq,
    EqualElement_Float64CountLeadingZeros_ptr_Eq, EqualElement_Float64Divide_ptr_Eq,
    EqualElement_Float64Exponentiate_ptr_Eq, EqualElement_Float64Ieee754Binary_ptr_Eq,
    EqualElement_Float64Ieee754Unary_ptr_Eq, EqualElement_Float64Max_ptr_Eq, EqualElement_Float64Min_ptr_Eq,
    EqualElement_Float64Modulus_ptr_Eq, EqualElement_Float64Multiply_ptr_Eq, EqualElement_Float64Negate_ptr_Eq,
    EqualElement_Float64RoundToFloat32_ptr_Eq, EqualElement_Float64Round_ptr_Eq, EqualElement_Float64SameValue_ptr_Eq,
    EqualElement_Float64SpeculateSafeAdd_ptr_Eq, EqualElement_Float64Sqrt_ptr_Eq, EqualElement_Float64Subtract_ptr_Eq,
    EqualElement_Float64ToBoolean_ptr_Eq, EqualElement_Float64ToSilencedFloat64_ptr_Eq,
    EqualElement_Float64ToString_ptr_Eq, EqualElement_Float64ToTagged_ptr_Eq,
    EqualElement_Float64ToUint8Clamped_ptr_Eq, EqualElement_ForInNext_ptr_Eq, EqualElement_ForInPrepare_ptr_Eq,
    EqualElement_FulfillPromise_ptr_Eq, EqualElement_FunctionEntryStackCheck_ptr_Eq, EqualElement_GapMove_ptr_Eq,
    EqualElement_GeneratorRestoreRegister_ptr_Eq, EqualElement_GeneratorStore_ptr_Eq, EqualElement_GenericAdd_ptr_Eq,
    EqualElement_GenericBitwiseAnd_ptr_Eq, EqualElement_GenericBitwiseNot_ptr_Eq, EqualElement_GenericBitwiseOr_ptr_Eq,
    EqualElement_GenericBitwiseXor_ptr_Eq, EqualElement_GenericDecrement_ptr_Eq, EqualElement_GenericDivide_ptr_Eq,
    EqualElement_GenericEqual_ptr_Eq, EqualElement_GenericExponentiate_ptr_Eq,
    EqualElement_GenericGreaterThanOrEqual_ptr_Eq, EqualElement_GenericGreaterThan_ptr_Eq,
    EqualElement_GenericIncrement_ptr_Eq, EqualElement_GenericLessThanOrEqual_ptr_Eq,
    EqualElement_GenericLessThan_ptr_Eq, EqualElement_GenericModulus_ptr_Eq, EqualElement_GenericMultiply_ptr_Eq,
    EqualElement_GenericNegate_ptr_Eq, EqualElement_GenericShiftLeft_ptr_Eq,
    EqualElement_GenericShiftRightLogical_ptr_Eq, EqualElement_GenericShiftRight_ptr_Eq,
    EqualElement_GenericStrictEqual_ptr_Eq, EqualElement_GenericSubtract_ptr_Eq, EqualElement_GetIterator_ptr_Eq,
    EqualElement_GetKeyedGeneric_ptr_Eq, EqualElement_GetSecondReturnedValue_ptr_Eq,
    EqualElement_GetTemplateObject_ptr_Eq, EqualElement_HasInPrototypeChain_ptr_Eq, EqualElement_HeapConstant_ptr_Eq,
    EqualElement_HoleyFloat64Constant_ptr_Eq, EqualElement_HoleyFloat64ToTagged_ptr_Eq, EqualElement_Identity_ptr_Eq,
    EqualElement_InitialValue_ptr_Eq, EqualElement_Int32AbsWithOverflow_ptr_Eq,
    EqualElement_Int32AddWithOverflow_ptr_Eq, EqualElement_Int32Add_ptr_Eq, EqualElement_Int32BitwiseAnd_ptr_Eq,
    EqualElement_Int32BitwiseNot_ptr_Eq, EqualElement_Int32BitwiseOr_ptr_Eq, EqualElement_Int32BitwiseXor_ptr_Eq,
    EqualElement_Int32Compare_ptr_Eq, EqualElement_Int32Constant_ptr_Eq, EqualElement_Int32CountLeadingZeros_ptr_Eq,
    EqualElement_Int32Decrement_ptr_Eq, EqualElement_Int32DivideWithOverflow_ptr_Eq, EqualElement_Int32Divide_ptr_Eq,
    EqualElement_Int32Increment_ptr_Eq, EqualElement_Int32ModulusWithOverflow_ptr_Eq,
    EqualElement_Int32MultiplyWithOverflow_ptr_Eq, EqualElement_Int32Multiply_ptr_Eq,
    EqualElement_Int32NegateWithOverflow_ptr_Eq, EqualElement_Int32ShiftLeft_ptr_Eq,
    EqualElement_Int32ShiftRightLogical_ptr_Eq, EqualElement_Int32ShiftRight_ptr_Eq,
    EqualElement_Int32SubtractWithOverflow_ptr_Eq, EqualElement_Int32Subtract_ptr_Eq,
    EqualElement_Int32ToBoolean_ptr_Eq, EqualElement_Int32ToNumber_ptr_Eq, EqualElement_Int32ToString_ptr_Eq,
    EqualElement_Int32ToUint8Clamped_ptr_Eq, EqualElement_IntPtrConstant_ptr_Eq, EqualElement_IntPtrToBoolean_ptr_Eq,
    EqualElement_IntPtrToNumber_ptr_Eq, EqualElement_Isolate_ptr_Eq, EqualElement_JumpLoop_ptr_Eq,
    EqualElement_Jump_ptr_Eq, EqualElement_LoadContextSlotNoCells_ptr_Eq, EqualElement_LoadContextSlot_ptr_Eq,
    EqualElement_LoadDataViewByteLength_ptr_Eq, EqualElement_LoadDataViewDataPointer_ptr_Eq,
    EqualElement_LoadDictionaryField_ptr_Eq, EqualElement_LoadDoubleDataViewElement_ptr_Eq,
    EqualElement_LoadEnumCacheLength_ptr_Eq, EqualElement_LoadFixedArrayElement_ptr_Eq,
    EqualElement_LoadFloat64_ptr_Eq, EqualElement_LoadGlobal_ptr_Eq, EqualElement_LoadInt32DataViewElement_ptr_Eq,
    EqualElement_LoadInt32_ptr_Eq, EqualElement_LoadNamedFromSuperGeneric_ptr_Eq, EqualElement_LoadNamedGeneric_ptr_Eq,
    EqualElement_LoadTypedArrayLength_ptr_Eq, EqualElement_LoadUint32DataViewElement_ptr_Eq,
    EqualElement_LogicalNot_ptr_Eq, EqualElement_MajorGCForCompilerTesting_ptr_Eq,
    EqualElement_MapPrototypeGetInt32Key_ptr_Eq, EqualElement_MapPrototypeGet_ptr_Eq,
    EqualElement_MaybeGrowFastElements_ptr_Eq, EqualElement_MemoryAddress_88ca, EqualElement_MigrateMapIfNeeded_ptr_Eq,
    EqualElement_MutablePage_ptr_Eq, EqualElement_NewConsString_ptr_Eq, EqualElement_NormalPage_ptr_Eq,
    EqualElement_NumberToString_ptr_Eq, EqualElement_ObjectField_equal_to_ObjectField,
    EqualElement_ObjectIsArray_ptr_Eq, EqualElement_OpIndex_equal_to_OpIndex, EqualElement_ProcessWasmArgument_ptr_Eq,
    EqualElement_RegisterInput_ptr_Eq, EqualElement_RestLength_ptr_Eq, EqualElement_Retain_ptr_Eq,
    EqualElement_Return_ptr_Eq, EqualElement_ReturnedValue_ptr_Eq, EqualElement_RootConstant_ptr_Eq,
    EqualElement_SetKeyedGeneric_ptr_Eq, EqualElement_SetNamedGeneric_ptr_Eq, EqualElement_SetPendingMessage_ptr_Eq,
    EqualElement_SetPrototypeHas_ptr_Eq, EqualElement_SmiConstant_ptr_Eq, EqualElement_SmiToString_ptr_Eq,
    EqualElement_StoreFixedDoubleArrayHole_ptr_Eq, EqualElement_StoreFloat64ContextCell_ptr_Eq,
    EqualElement_StoreFloat64_ptr_Eq, EqualElement_StoreGlobal_ptr_Eq, EqualElement_StoreInt32ContextCell_ptr_Eq,
    EqualElement_StoreInt32DataViewElement_ptr_Eq, EqualElement_StoreInt32_ptr_Eq,
    EqualElement_StoreIntTypedArrayElement_ptr_Eq, EqualElement_StoreMap_ptr_Eq,
    EqualElement_StoreSmiContextCell_ptr_Eq, EqualElement_StringAt_ptr_Eq, EqualElement_StringConcat_ptr_Eq,
    EqualElement_StringEqual_ptr_Eq, EqualElement_StringIndexOf_ptr_Eq, EqualElement_StringLength_ptr_Eq,
    EqualElement_StringLocaleCompareIntl_ptr_Eq, EqualElement_StringSlice_ptr_Eq, EqualElement_StringSubstring_ptr_Eq,
    EqualElement_Switch_ptr_Eq, EqualElement_TaggedCountLeadingZeros_ptr_Eq, EqualElement_TaggedEqual_ptr_Eq,
    EqualElement_TaggedIndexConstant_ptr_Eq, EqualElement_TaggedNotEqual_ptr_Eq,
    EqualElement_Tagged_HeapObject_KeyEqualSafe, EqualElement_Tagged_JSObject_KeyEqualSafe,
    EqualElement_Tagged_String__KeyEqualSafe, EqualElement_TestInstanceOf_ptr_Eq, EqualElement_TestTypeOf_ptr_Eq,
    EqualElement_TestUndetectable_ptr_Eq, EqualElement_ThrowIfNotCallable_ptr_Eq, EqualElement_Throw_ptr_Eq,
    EqualElement_ToBooleanLogicalNot_ptr_Eq, EqualElement_ToBoolean_ptr_Eq, EqualElement_ToName_ptr_Eq,
    EqualElement_ToNumberOrNumeric_ptr_Eq, EqualElement_ToObject_ptr_Eq, EqualElement_ToString_ptr_Eq,
    EqualElement_TransitionElementsKind_ptr_Eq, EqualElement_Trap_ptr_Eq, EqualElement_TruncateFloat64ToInt32_ptr_Eq,
    EqualElement_TruncateUint32ToInt32_ptr_Eq, EqualElement_TrustedConstant_ptr_Eq,
    EqualElement_TurbofanStaticAssert_ptr_Eq, EqualElement_Uint32Constant_ptr_Eq, EqualElement_Uint32ToNumber_ptr_Eq,
    EqualElement_Uint32ToUint8Clamped_ptr_Eq, EqualElement_UnsafeFloat64ToInt32_ptr_Eq,
    EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq, EqualElement_UnsafeInt32ToUint32_ptr_Eq,
    EqualElement_UnsafeNumberToFloat64_ptr_Eq, EqualElement_UnsafeSmiTagFloat64_ptr_Eq,
    EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq, EqualElement_UnsafeSmiTagInt32_ptr_Eq,
    EqualElement_UnsafeSmiTagIntPtr_ptr_Eq, EqualElement_UnsafeSmiTagUint32_ptr_Eq, EqualElement_UnsafeSmiUntag_ptr_Eq,
    EqualElement_UnwrapStringWrapper_ptr_Eq, EqualElement_UpdateJSArrayLength_ptr_Eq,
    EqualElement_V_None__equal_to_V_None_, EqualElement_V_String__equal_to_V_String_, EqualElement_ValueNode_ptr_Eq,
    EqualElement_WasmCodePointer_3eea, EqualElement_WeakMapPrototypeGet_ptr_Eq, EqualElement_a0c4, EqualElement_a345,
    EqualElement_a6a6, EqualElement_ac3c, EqualElement_ad00, EqualElement_ad71, EqualElement_b282, EqualElement_b641,
    EqualElement_baf7, EqualElement_bb39, EqualElement_bd11, EqualElement_c4bc, EqualElement_c711, EqualElement_c788,
    EqualElement_caad, EqualElement_cbc5, EqualElement_ce5f, EqualElement_cf3e, EqualElement_const_AllocateOp_ptr_Eq,
    EqualElement_const_AstRawString_ptr_Eq, EqualElement_const_BasicBlock_ptr_Eq,
    EqualElement_const_HeapObjectHeader_ptr_Eq, EqualElement_const_Instruction_ptr_Eq,
    EqualElement_const_NodeBase_ptr_Eq, EqualElement_const_PackNode_ptr_Eq, EqualElement_const_i8_ptr_StringEq,
    EqualElement_d29e, EqualElement_d6a8, EqualElement_d87d, EqualElement_dc20, EqualElement_dc96, EqualElement_e13a,
    EqualElement_e5e1, EqualElement_f41a, EqualElement_f5be, EqualElement_f956, EqualElement_i32_equal_to_i32,
    EqualElement_mutrtcvoid_Eq, EqualElement_pair_OpIndex_i32_c3a8, EqualElement_string_view_StringEq,
    EqualElement_u32_equal_to_u32, EqualElement_usize_equal_to_usize, HashElement_Hash_BlockIndex_1_0,
    HashElement_Hash_MemoryAddress_1_0, HashElement_Hash_ObjectField_1_0, HashElement_Hash_OpIndex_1_0,
    HashElement_Hash_V_None__1_0, HashElement_Hash_V_String__1_0, HashElement_Hash_WasmCodePointer_1_0,
    HashElement_Hash_i32_1_0, HashElement_Hash_pair_OpIndex_i32_1_0, HashElement_Hash_u32_1_0,
    HashElement_Hash_usize_1_0, HashElement_Hasher_0_8, HashElement_StringHash_1_0, HashElement_hash_BasePage_ptr_0_8,
    HashElement_hash_MutablePage_ptr_0_8, container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93a09,
    container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
    container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
    container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
    container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e,
    container_internal_EqualElement_LoadTaggedField_ptr_Eq_ed3e2, container_internal_EqualElement_Phi_ptr_Eq_05d36,
    container_internal_EqualElement_Phi_ptr_Eq_94f16, container_internal_EqualElement_Phi_ptr_Eq_96889,
    container_internal_EqualElement_VirtualObject_ptr_Eq_28b24,
    container_internal_EqualElement_VirtualObject_ptr_Eq_9908f, container_internal_HashElement_Hash_1_0_07abe,
    container_internal_HashElement_Hash_1_0_136d6, container_internal_HashElement_Hash_1_0_15f9d,
    container_internal_HashElement_Hash_1_0_21181, container_internal_HashElement_Hash_1_0_241d2,
    container_internal_HashElement_Hash_1_0_457fd, container_internal_HashElement_Hash_1_0_56213,
    container_internal_HashElement_Hash_1_0_6a1ba, container_internal_HashElement_Hash_1_0_6c81c,
    container_internal_HashElement_Hash_1_0_9424b, container_internal_HashElement_Hash_1_0_951fb,
    container_internal_HashElement_Hash_1_0_952bd, container_internal_HashElement_Hash_1_0_a3f6a,
    container_internal_HashElement_Hash_1_0_b9468, container_internal_HashElement_Hash_1_0_baffa,
    container_internal_HashElement_Hash_1_0_bc3d7, container_internal_HashElement_Hash_1_0_edef3,
    container_internal_HashElement_Hash_1_0_f71ed, container_internal_HashElement_Hash_1_0_fbe20,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_026a_EmplaceDecomposable, raw_hash_set_1128_EmplaceDecomposable,
    raw_hash_set_1302_EmplaceDecomposable, raw_hash_set_1ad9_EmplaceDecomposable,
    raw_hash_set_1bc9_EmplaceDecomposable, raw_hash_set_2503_EmplaceDecomposable,
    raw_hash_set_2ab8_EmplaceDecomposable, raw_hash_set_2e8c_EmplaceDecomposable,
    raw_hash_set_3816_EmplaceDecomposable, raw_hash_set_3842_EmplaceDecomposable,
    raw_hash_set_3a4d_EmplaceDecomposable, raw_hash_set_4141_EmplaceDecomposable,
    raw_hash_set_4215_EmplaceDecomposable, raw_hash_set_4d9d_EmplaceDecomposable,
    raw_hash_set_5e65_EmplaceDecomposable, raw_hash_set_6103_EmplaceDecomposable,
    raw_hash_set_66dd_EmplaceDecomposable, raw_hash_set_6822_EmplaceDecomposable,
    raw_hash_set_687d_EmplaceDecomposable, raw_hash_set_6dd8_EmplaceDecomposable,
    raw_hash_set_7646_EmplaceDecomposable, raw_hash_set_78a6_EmplaceDecomposable,
    raw_hash_set_795e_EmplaceDecomposable, raw_hash_set_80a2_EmplaceDecomposable,
    raw_hash_set_84ce_EmplaceDecomposable, raw_hash_set_872d_EmplaceDecomposable,
    raw_hash_set_8795_EmplaceDecomposable, raw_hash_set_8904_EmplaceDecomposable,
    raw_hash_set_89de_EmplaceDecomposable, raw_hash_set_8a44_EmplaceDecomposable,
    raw_hash_set_8a71_EmplaceDecomposable, raw_hash_set_8d60_EmplaceDecomposable,
    raw_hash_set_8f82_EmplaceDecomposable, raw_hash_set_9600_EmplaceDecomposable,
    raw_hash_set_FlatHashMapPolicy_u32_Snapshot_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_Isolate_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_EmplaceDecomposable,
    raw_hash_set_FlatHashSetPolicy_i32_EmplaceDecomposable, raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0,
    raw_hash_set_acbb_EmplaceDecomposable, raw_hash_set_b329_EmplaceDecomposable,
    raw_hash_set_b627_EmplaceDecomposable, raw_hash_set_c8d2_EmplaceDecomposable,
    raw_hash_set_cc36_EmplaceDecomposable, raw_hash_set_e1cd_EmplaceDecomposable,
    raw_hash_set_f401_EmplaceDecomposable, raw_hash_set_f65d_EmplaceDecomposable,
    raw_hash_set_fabf_EmplaceDecomposable,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_js::cpp_snapshot::CppGraphBuilderImpl_WrapperInfo;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_Register_0_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
};
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller_NodeInfo;
use crate::src::maglev::maglev_ir::{DeoptFrame, NodeBase, Phi, ValueNode, VirtualObject};
use crate::src::objects::tagged::{
    Tagged_CppGCManagedBase, Tagged_CppHeapExternalObject, Tagged_ExternalString, Tagged_JSObject, Tagged_String_,
    Tagged_ea67,
};
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::wasm::turboshaft_graph_interface::TurboshaftGraphBuildingInterface_BlockPhis;
use crate::src::zone::zone::Zone;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyBase;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_BasicBlock_ptr, FlatHashSetPolicy_DeoptFrame_ptr, FlatHashSetPolicy_HeapObjectHeader_ptr,
    FlatHashSetPolicy_Isolate_ptr, FlatHashSetPolicy_NormalPage_ptr, FlatHashSetPolicy_Phi_ptr,
    FlatHashSetPolicy_Tagged_String_, FlatHashSetPolicy_V_None_, FlatHashSetPolicy_ValueNode_ptr,
    FlatHashSetPolicy_VirtualObject_ptr, FlatHashSetPolicy_const_AstRawString_ptr,
    FlatHashSetPolicy_const_HeapObjectHeader_ptr, FlatHashSetPolicy_const_PackNode_ptr, FlatHashSetPolicy_f50e,
    FlatHashSetPolicy_i32, FlatHashSetPolicy_u32,
};

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_84c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_4b9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_dc60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_38ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_e3f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_3761 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_3825 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_b4bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_32d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_28b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_2fad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_b779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_cf1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_815f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_2e33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_a681 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_57ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_u32_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_6732 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_b36b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_01ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_5583 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_27db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_ac24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_2972 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_6b5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_491c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_62b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_6817 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_a6e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_4288 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_c186 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_f1c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_3f48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_c702 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_08b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_5eed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_62b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_fb1e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_5f72 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_87fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_20d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_9a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_dbee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_fbac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_9039 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_e6ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_8f50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_cd7b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_f58b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_f2e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_28da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_4460 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_a86b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_a5ac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_2eed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_V_None_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_Phi_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_policy_traits_b1f0 {
    pub _empty: u8,
}

impl hash_policy_traits_84c8 {
    // Provides generalized access to the key for elements, both for elements in
    // the table and for elements that have not yet been inserted (or even
    // constructed).  We would like an API that allows us to say: `key(args...)`
    // but we cannot do that for all cases, so we use this more general API that
    // can be used for many things, including the following:
    //
    //   - Given an element in a table, get its key.
    //   - Given an element initializer, get its key.
    //   - Given `emplace()` arguments, get the element key.
    //
    // Implementations of this must adhere to a very strict technical
    // specification around aliasing and consuming arguments:
    //
    // Let `value_type` be the result type of `element()` without ref- and
    // cv-qualifiers. The first argument is a functor, the rest are constructor
    // arguments for `value_type`. Returns `std::forward<F>(f)(k, xs...)`, where
    // `k` is the element key, and `xs...` are the new constructor arguments for
    // `value_type`. It's allowed for `k` to alias `xs...`, and for both to alias
    // `ts...`. The key won't be touched once `xs...` are used to construct an
    // element; `ts...` won't be touched at all, which allows `apply()` to consume
    // any rvalues among them.
    //
    // If `value_type` is constructible from `Ts&&...`, `Policy::apply()` must not
    // trigger a hard compile error unless it originates from `f`. In other words,
    // `Policy::apply()` must be SFINAE-friendly. If `value_type` is not
    // constructible from `Ts&&...`, either SFINAE or a hard compile error is OK.
    //
    // If `Ts...` is `[cv] value_type[&]` or `[cv] init_type[&]`,
    // `Policy::apply()` must work. A compile error is not allowed, SFINAE or not.
    #[inline]
    pub unsafe fn apply_3784(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, ts: *mut pair_b2d4) -> bool {
        FlatHashMapPolicyBase::apply_4858(f, ts)
    }

    #[inline]
    pub unsafe fn apply_53e0(f: *mut container_internal_HashElement_Hash_1_0_baffa, ts: *mut pair_b2d4) -> usize {
        FlatHashMapPolicyBase::apply_2daa(f, ts)
    }

    #[inline]
    pub unsafe fn apply_11be(
        f: *mut raw_hash_set_3842_EmplaceDecomposable,
        ts: *mut *const HeapObjectHeader,
        ts_3: *mut TraceDescriptor,
    ) -> __Cr_pair_iterator_bool_bf394 {
        FlatHashMapPolicyBase::apply_42f6(f, ts, ts_3)
    }
}

impl hash_policy_traits_4b9c {
    #[inline]
    pub unsafe fn apply_858c(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, ts: *mut pair_1880) -> bool {
        FlatHashMapPolicyBase::apply_9c27(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bee4(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
        ts: *mut pair_1880,
    ) -> bool {
        FlatHashMapPolicyBase::apply_277a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_67cf(f: *mut container_internal_HashElement_Hash_1_0_baffa, ts: *mut pair_1880) -> usize {
        FlatHashMapPolicyBase::apply_203e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7808(
        f: *mut raw_hash_set_cc36_EmplaceDecomposable,
        ts: *mut *const HeapObjectHeader,
        ts_3: *mut CppGraphBuilderImpl_WrapperInfo,
    ) -> __Cr_pair_iterator_bool_2d4fc {
        FlatHashMapPolicyBase::apply_bc06(f, ts, ts_3)
    }
}

impl hash_policy_traits_dc60 {
    #[inline]
    pub unsafe fn apply_b132(f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq, ts: *mut pair_e08c) -> bool {
        FlatHashMapPolicyBase::apply_3bcd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_224c(f: *mut container_internal_HashElement_Hash_1_0_baffa, ts: *mut pair_e08c) -> usize {
        FlatHashMapPolicyBase::apply_5ef6(f, ts)
    }
}

impl hash_policy_traits_38ac {
    #[inline]
    pub unsafe fn apply_7bc0(
        f: *mut EqualElement_const_AstRawString_ptr_Eq,
        ts: *mut __Cr_pair_const_AstRawString_ptr_i32_f9723,
    ) -> bool {
        FlatHashMapPolicyBase::apply_894c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7aa0(
        f: *mut container_internal_HashElement_Hash_1_0_457fd,
        ts: *mut __Cr_pair_const_AstRawString_ptr_i32_f9723,
    ) -> usize {
        FlatHashMapPolicyBase::apply_114d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e1cc(
        f: *mut raw_hash_set_6822_EmplaceDecomposable,
        ts: *mut *const AstRawString,
        ts_3: *mut i32,
    ) -> __Cr_pair_iterator_bool_6612e {
        FlatHashMapPolicyBase::apply_ba7f(f, ts, ts_3)
    }
}

impl hash_policy_traits_e3f1 {
    #[inline]
    pub unsafe fn apply_aa2c(f: *mut EqualElement_const_Instruction_ptr_Eq, ts: *mut pair_895c) -> bool {
        FlatHashMapPolicyBase::apply_eff2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6174(f: *mut container_internal_HashElement_Hash_1_0_56213, ts: *mut pair_895c) -> usize {
        FlatHashMapPolicyBase::apply_93f9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab34(
        f: *mut raw_hash_set_026a_EmplaceDecomposable,
        ts: *mut pair_d9f1,
    ) -> __Cr_pair_iterator_bool_6266b {
        FlatHashMapPolicyBase::apply_ad83(f, ts)
    }
}

impl hash_policy_traits_3761 {
    #[inline]
    pub unsafe fn apply_4cc2(f: *mut EqualElement_const_AllocateOp_ptr_Eq, ts: *mut pair_48b0) -> bool {
        FlatHashMapPolicyBase::apply_aa90(f, ts)
    }

    #[inline]
    pub unsafe fn apply_afd9(f: *mut container_internal_HashElement_Hash_1_0_15f9d, ts: *mut pair_48b0) -> usize {
        FlatHashMapPolicyBase::apply_9844(f, ts)
    }
}

impl hash_policy_traits_3825 {
    #[inline]
    pub unsafe fn apply_31e7(
        f: *mut EqualElement_const_AllocateOp_ptr_Eq,
        ts: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3eaa(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c710(
        f: *mut container_internal_HashElement_Hash_1_0_15f9d,
        ts: *mut __Cr_pair_const_AllocateOp_ptr_u32_4874b,
    ) -> usize {
        FlatHashMapPolicyBase::apply_d4d2(f, ts)
    }
}

impl hash_policy_traits_b4bb {
    #[inline]
    pub unsafe fn apply_8463(f: *mut EqualElement_const_BasicBlock_ptr_Eq, ts: *mut pair_3fd4) -> bool {
        FlatHashMapPolicyBase::apply_12bb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0102(f: *mut container_internal_HashElement_Hash_1_0_136d6, ts: *mut pair_3fd4) -> usize {
        FlatHashMapPolicyBase::apply_a9bf(f, ts)
    }
}

impl hash_policy_traits_32d4 {
    #[inline]
    pub unsafe fn apply_9b77(
        f: *mut EqualElement_const_NodeBase_ptr_Eq,
        ts: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
    ) -> bool {
        FlatHashMapPolicyBase::apply_dd88(f, ts)
    }

    #[inline]
    pub unsafe fn apply_52a5(
        f: *mut container_internal_HashElement_Hash_1_0_21181,
        ts: *mut __Cr_pair_const_NodeBase_ptr_NodeInfo_9bbca,
    ) -> usize {
        FlatHashMapPolicyBase::apply_03b0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7786(
        f: *mut raw_hash_set_8a71_EmplaceDecomposable,
        ts: *mut *const NodeBase,
        ts_3: *mut MaglevGraphLabeller_NodeInfo,
    ) -> __Cr_pair_iterator_bool_a006f {
        FlatHashMapPolicyBase::apply_68e8(f, ts, ts_3)
    }
}

impl hash_policy_traits_28b8 {
    #[inline]
    pub unsafe fn apply_b88c(f: *mut EqualElement_BasePage_ptr_Eq, ts: *mut pair_const_BasePage_ptr_isize) -> bool {
        FlatHashMapPolicyBase::apply_db61(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d1f7(
        f: *mut HashElement_hash_BasePage_ptr_0_8,
        ts: *mut pair_const_BasePage_ptr_isize,
    ) -> usize {
        FlatHashMapPolicyBase::apply_d92d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8cec(
        f: *mut raw_hash_set_1302_EmplaceDecomposable,
        ts: *const *mut BasePage,
        ts_3: *mut isize,
    ) -> __Cr_pair_iterator_bool_eb07a {
        FlatHashMapPolicyBase::apply_5b93(f, ts, ts_3)
    }
}

impl hash_policy_traits_2fad {
    #[inline]
    pub unsafe fn apply_4762(f: *mut EqualElement_i32_equal_to_i32, ts: *mut pair_const_i32_9ae8) -> bool {
        FlatHashMapPolicyBase::apply_02fb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ac29(f: *mut HashElement_Hash_i32_1_0, ts: *mut pair_const_i32_9ae8) -> usize {
        FlatHashMapPolicyBase::apply_b03f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_547c(
        f: *mut raw_hash_set_78a6_EmplaceDecomposable,
        ts: *mut pair_i32_1389,
    ) -> __Cr_pair_iterator_bool_81ff6 {
        FlatHashMapPolicyBase::apply_ba05(f, ts)
    }
}

impl hash_policy_traits_b779 {
    #[inline]
    pub unsafe fn apply_2b5a(f: *mut EqualElement_i32_equal_to_i32, ts: *mut pair_const_i32_HeapEntry_ptr) -> bool {
        FlatHashMapPolicyBase::apply_4bcb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_65b4(f: *mut HashElement_Hash_i32_1_0, ts: *mut pair_const_i32_HeapEntry_ptr) -> usize {
        FlatHashMapPolicyBase::apply_dd3e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5a33(
        f: *mut raw_hash_set_3816_EmplaceDecomposable,
        ts: *mut i32,
        ts_3: *mut *mut HeapEntry,
    ) -> __Cr_pair_iterator_bool_a3036 {
        FlatHashMapPolicyBase::apply_bbe9(f, ts, ts_3)
    }
}

impl hash_policy_traits_cf1d {
    #[inline]
    pub unsafe fn apply_5f4f(
        f: *mut EqualElement_i32_equal_to_i32,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> bool {
        FlatHashMapPolicyBase::apply_f40a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ef64(
        f: *mut HashElement_Hash_i32_1_0,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> usize {
        FlatHashMapPolicyBase::apply_344d(f, ts)
    }
}

impl hash_policy_traits_815f {
    #[inline]
    pub unsafe fn apply_7968(
        f: *mut EqualElement_i32_equal_to_i32,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> bool {
        FlatHashMapPolicyBase::apply_894d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4eeb(
        f: *mut HashElement_Hash_i32_1_0,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> usize {
        FlatHashMapPolicyBase::apply_cbc2(f, ts)
    }
}

impl hash_policy_traits_2e33 {
    #[inline]
    pub unsafe fn apply_846e(
        f: *mut EqualElement_i32_equal_to_i32,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3faa(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cc1f(
        f: *mut HashElement_Hash_i32_1_0,
        ts: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> usize {
        FlatHashMapPolicyBase::apply_f1c0(f, ts)
    }
}

impl hash_policy_traits_a681 {
    #[inline]
    pub unsafe fn apply_1bbf(f: *mut EqualElement_pair_OpIndex_i32_c3a8, ts: *mut pair_1028) -> bool {
        FlatHashMapPolicyBase::apply_7ee4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_07e6(f: *mut HashElement_Hash_pair_OpIndex_i32_1_0, ts: *mut pair_1028) -> usize {
        FlatHashMapPolicyBase::apply_f013(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1720(
        f: *mut raw_hash_set_8904_EmplaceDecomposable,
        ts: *mut pair_OpIndex_i32,
        ts_3: *mut SnapshotTableKey_0019,
    ) -> __Cr_pair_iterator_bool_b212c {
        FlatHashMapPolicyBase::apply_c8b6(f, ts, ts_3)
    }
}

impl hash_policy_traits_57ed {
    #[inline]
    pub unsafe fn apply_8b5d(
        f: *mut EqualElement_const_i8_ptr_StringEq,
        ts: *mut pair_const_string_HeapEntry_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1879(f, ts)
    }

    #[inline]
    pub unsafe fn apply_29d9(
        f: *mut EqualElement_string_view_StringEq,
        ts: *mut pair_const_string_HeapEntry_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a9da(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b62f(f: *mut HashElement_StringHash_1_0, ts: *mut pair_const_string_HeapEntry_ptr) -> usize {
        FlatHashMapPolicyBase::apply_29e7(f, ts)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_u32_u32 {
    #[inline]
    pub unsafe fn apply_125c(f: *mut EqualElement_u32_equal_to_u32, ts: *mut pair_const_u32_u32) -> bool {
        FlatHashMapPolicyBase::apply_7481(f, ts)
    }

    #[inline]
    pub unsafe fn apply_174c(f: *mut HashElement_Hash_u32_1_0, ts: *mut pair_const_u32_u32) -> usize {
        FlatHashMapPolicyBase::apply_9698(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b4c6(
        f: *mut raw_hash_set_c8d2_EmplaceDecomposable,
        ts: *mut pair_u32_u32,
    ) -> __Cr_pair_iterator_bool_41c72 {
        FlatHashMapPolicyBase::apply_EmplaceDecomposable_pair_u32_u32(f, ts)
    }
}

impl hash_policy_traits_6732 {
    #[inline]
    pub unsafe fn apply_ab95(f: *mut EqualElement_u32_equal_to_u32, ts: *mut pair_const_u32_HeapEntry_ptr) -> bool {
        FlatHashMapPolicyBase::apply_1615(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c233(f: *mut HashElement_Hash_u32_1_0, ts: *mut pair_const_u32_HeapEntry_ptr) -> usize {
        FlatHashMapPolicyBase::apply_c317(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8928(
        f: *mut raw_hash_set_84ce_EmplaceDecomposable,
        ts: *mut u32,
        ts_3: *mut *mut HeapEntry,
    ) -> __Cr_pair_iterator_bool_fc32b {
        FlatHashMapPolicyBase::apply_aa5a(f, ts, ts_3)
    }
}

impl hash_policy_traits_FlatHashMapPolicy_u32_Snapshot {
    #[inline]
    pub unsafe fn apply_a2f1(f: *mut EqualElement_u32_equal_to_u32, ts: *mut pair_const_u32_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_8fd1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_52a3(f: *mut HashElement_Hash_u32_1_0, ts: *mut pair_const_u32_Snapshot) -> usize {
        FlatHashMapPolicyBase::apply_30a6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_08da(
        f: *mut raw_hash_set_FlatHashMapPolicy_u32_Snapshot_EmplaceDecomposable,
        ts: *mut u32,
        ts_3: *mut SnapshotTable_ValueNode_ptr_Snapshot,
    ) -> __Cr_pair_iterator_bool_9debe {
        FlatHashMapPolicyBase::apply_EmplaceDecomposable_u32_Snapshot(f, ts, ts_3)
    }
}

impl hash_policy_traits_b36b {
    #[inline]
    pub unsafe fn apply_77c4(f: *mut EqualElement_u32_equal_to_u32, ts: *mut pair_const_u32_RegallocLoopInfo) -> bool {
        FlatHashMapPolicyBase::apply_ffda(f, ts)
    }

    #[inline]
    pub unsafe fn apply_84c2(f: *mut HashElement_Hash_u32_1_0, ts: *mut pair_const_u32_RegallocLoopInfo) -> usize {
        FlatHashMapPolicyBase::apply_17fa(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c28c(
        f: *mut raw_hash_set_1ad9_EmplaceDecomposable,
        ts: *mut u32,
        ts_3: *mut *mut Zone,
    ) -> __Cr_pair_iterator_bool_d41d8 {
        FlatHashMapPolicyBase::apply_EmplaceDecomposable_u32_Zone_ptr(f, ts, ts_3)
    }
}

impl hash_policy_traits_01ad {
    #[inline]
    pub unsafe fn apply_3d53(
        f: *mut EqualElement_usize_equal_to_usize,
        ts: *mut pair_const_usize_Handle_HeapNumber,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6899(f, ts)
    }

    #[inline]
    pub unsafe fn apply_dc13(f: *mut HashElement_Hash_usize_1_0, ts: *mut pair_const_usize_Handle_HeapNumber) -> usize {
        FlatHashMapPolicyBase::apply_a43d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f6cc(
        f: *mut raw_hash_set_89de_EmplaceDecomposable,
        ts: *mut pair_usize_Handle_HeapNumber,
    ) -> __Cr_pair_iterator_bool_030b1 {
        FlatHashMapPolicyBase::apply_880b(f, ts)
    }
}

impl hash_policy_traits_5583 {
    #[inline]
    pub unsafe fn apply_c529(f: *mut EqualElement_mutrtcvoid_Eq, ts: *mut pair_49fb) -> bool {
        FlatHashMapPolicyBase::apply_a2a9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c376(f: *mut EqualElement_Isolate_ptr_Eq, ts: *mut pair_49fb) -> bool {
        FlatHashMapPolicyBase::apply_012f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ff4b(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, ts: *mut pair_49fb) -> usize {
        FlatHashMapPolicyBase::apply_58c3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_521c(
        f: *mut raw_hash_set_6dd8_EmplaceDecomposable,
        ts: *const *mut Isolate,
        ts_3: *mut vector_PooledVirtualMemory,
    ) -> __Cr_pair_iterator_bool_b29af {
        FlatHashMapPolicyBase::apply_b3af(f, ts, ts_3)
    }
}

impl hash_policy_traits_27db {
    #[inline]
    pub unsafe fn apply_02b4(f: *mut EqualElement_mutrtcvoid_Eq, ts: *mut pair_4984) -> bool {
        FlatHashMapPolicyBase::apply_f2b4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c9a1(f: *mut EqualElement_Isolate_ptr_Eq, ts: *mut pair_4984) -> bool {
        FlatHashMapPolicyBase::apply_e4e3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_da95(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, ts: *mut pair_4984) -> usize {
        FlatHashMapPolicyBase::apply_3a33(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a56b(
        f: *mut raw_hash_set_1bc9_EmplaceDecomposable,
        ts: *const *mut Isolate,
        ts_3: *mut vector_PooledPage,
    ) -> __Cr_pair_iterator_bool_ce12d {
        FlatHashMapPolicyBase::apply_86b1(f, ts, ts_3)
    }
}

impl hash_policy_traits_ac24 {
    #[inline]
    pub unsafe fn apply_c873(f: *mut EqualElement_MutablePage_ptr_Eq, ts: *mut pair_71a7) -> bool {
        FlatHashMapPolicyBase::apply_2dd8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_029f(f: HashElement_hash_MutablePage_ptr_0_8, ts: *mut pair_71a7) -> usize {
        FlatHashMapPolicyBase::apply_d47e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c35e(
        f: *mut raw_hash_set_2e8c_EmplaceDecomposable,
        ts: *const *mut MutablePage,
        ts_3: *mut unique_ptr_TypedSlots,
    ) -> __Cr_pair_iterator_bool_babf6 {
        FlatHashMapPolicyBase::apply_da26(f, ts, ts_3)
    }
}

impl hash_policy_traits_2972 {
    #[inline]
    pub unsafe fn apply_8d8e(f: EqualElement_Tagged_HeapObject_KeyEqualSafe, ts: *mut pair_30cd) -> bool {
        FlatHashMapPolicyBase::apply_a136(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0932(f: HashElement_Hasher_0_8, ts: *mut pair_30cd) -> usize {
        FlatHashMapPolicyBase::apply_1c40(f, ts)
    }
}

impl hash_policy_traits_6b5c {
    #[inline]
    pub unsafe fn apply_a5da(
        f: *mut EqualElement_WasmCodePointer_3eea,
        ts: *mut pair_const_WasmCodePointer_u32,
    ) -> bool {
        FlatHashMapPolicyBase::apply_33e3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_84a9(
        f: *mut HashElement_Hash_WasmCodePointer_1_0,
        ts: *mut pair_const_WasmCodePointer_u32,
    ) -> usize {
        FlatHashMapPolicyBase::apply_de85(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d0b7(
        f: *mut raw_hash_set_acbb_EmplaceDecomposable,
        ts: *mut WasmCodePointer,
        ts_3: *mut u32,
    ) -> __Cr_pair_iterator_bool_95f45 {
        FlatHashMapPolicyBase::apply_4bc6(f, ts, ts_3)
    }
}

impl hash_policy_traits_491c {
    #[inline]
    pub unsafe fn apply_7afe(f: *mut EqualElement_Block_ptr_Eq, ts: *mut pair_const_Block_ptr_BlockPhis) -> bool {
        FlatHashMapPolicyBase::apply_259d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b352(
        f: *mut container_internal_HashElement_Hash_1_0_951fb,
        ts: *mut pair_const_Block_ptr_BlockPhis,
    ) -> usize {
        FlatHashMapPolicyBase::apply_dee4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7655(
        f: *mut raw_hash_set_8d60_EmplaceDecomposable,
        ts: *mut *mut Block,
        ts_3: *mut TurboshaftGraphBuildingInterface_BlockPhis,
    ) -> __Cr_pair_iterator_bool_c787b {
        FlatHashMapPolicyBase::apply_fe33(f, ts, ts_3)
    }
}

impl hash_policy_traits_62b8 {
    #[inline]
    pub unsafe fn apply_240d(
        f: *mut EqualElement_BlockIndex_equal_to_BlockIndex,
        ts: *mut pair_const_BlockIndex_035c,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5cd3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c00a(f: *mut HashElement_Hash_BlockIndex_1_0, ts: *mut pair_const_BlockIndex_035c) -> usize {
        FlatHashMapPolicyBase::apply_928d(f, ts)
    }
}

impl hash_policy_traits_6817 {
    #[inline]
    pub unsafe fn apply_c37c(f: *mut EqualElement_MemoryAddress_88ca, ts: *mut pair_af3d) -> bool {
        FlatHashMapPolicyBase::apply_65e6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0f51(f: *mut HashElement_Hash_MemoryAddress_1_0, ts: *mut pair_af3d) -> usize {
        FlatHashMapPolicyBase::apply_df5a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_53cf(
        f: *mut raw_hash_set_795e_EmplaceDecomposable,
        ts: *mut pair_MemoryAddress_3e64,
    ) -> __Cr_pair_iterator_bool_e6929 {
        FlatHashMapPolicyBase::apply_6b12(f, ts)
    }
}

impl hash_policy_traits_a6e8 {
    #[inline]
    pub unsafe fn apply_5447(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        ts: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    ) -> bool {
        FlatHashMapPolicyBase::apply_08b1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1a2a(
        f: *mut HashElement_Hash_OpIndex_1_0,
        ts: *mut pair_const_OpIndex_ZoneVector_OpIndex,
    ) -> usize {
        FlatHashMapPolicyBase::apply_5ac6(f, ts)
    }
}

impl hash_policy_traits_4288 {
    #[inline]
    pub unsafe fn apply_47f0(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        ts: *mut __Cr_pair_const_OpIndex_BaseData_24360,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cdda(f, ts)
    }

    #[inline]
    pub unsafe fn apply_da3f(
        f: *mut HashElement_Hash_OpIndex_1_0,
        ts: *mut __Cr_pair_const_OpIndex_BaseData_24360,
    ) -> usize {
        FlatHashMapPolicyBase::apply_f47c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1d7e(
        f: *mut raw_hash_set_5e65_EmplaceDecomposable,
        ts: *mut pair_OpIndex_BaseData,
    ) -> __Cr_pair_iterator_bool_ff541 {
        FlatHashMapPolicyBase::apply_8ef6(f, ts)
    }
}

impl hash_policy_traits_c186 {
    #[inline]
    pub unsafe fn apply_67ec(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        ts: *mut pair_const_OpIndex_BlockIndex,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a43e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c73d(f: *mut HashElement_Hash_OpIndex_1_0, ts: *mut pair_const_OpIndex_BlockIndex) -> usize {
        FlatHashMapPolicyBase::apply_fc11(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e982(
        f: *mut raw_hash_set_8f82_EmplaceDecomposable,
        ts: *mut pair_const_OpIndex_BlockIndex,
    ) -> __Cr_pair_iterator_bool_8ce0f {
        FlatHashMapPolicyBase::apply_b61c(f, ts)
    }
}

impl hash_policy_traits_f1c5 {
    #[inline]
    pub unsafe fn apply_1afc(f: *mut EqualElement_OpIndex_equal_to_OpIndex, ts: *mut pair_const_OpIndex_22af) -> bool {
        FlatHashMapPolicyBase::apply_0581(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3085(f: *mut HashElement_Hash_OpIndex_1_0, ts: *mut pair_const_OpIndex_22af) -> usize {
        FlatHashMapPolicyBase::apply_5544(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6e3c(
        f: *mut raw_hash_set_f65d_EmplaceDecomposable,
        ts: *mut pair_OpIndex_bb46,
    ) -> __Cr_pair_iterator_bool_ed246 {
        FlatHashMapPolicyBase::apply_590b(f, ts)
    }
}

impl hash_policy_traits_3f48 {
    #[inline]
    pub unsafe fn apply_e5df(f: *mut EqualElement_OpIndex_equal_to_OpIndex, ts: *mut pair_const_OpIndex_0ba2) -> bool {
        FlatHashMapPolicyBase::apply_e0ea(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3b86(f: *mut HashElement_Hash_OpIndex_1_0, ts: *mut pair_const_OpIndex_0ba2) -> usize {
        FlatHashMapPolicyBase::apply_e686(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cd6e(
        f: *mut raw_hash_set_6103_EmplaceDecomposable,
        ts: *mut pair_OpIndex_6a5b,
    ) -> __Cr_pair_iterator_bool_15f7a {
        FlatHashMapPolicyBase::apply_19f7(f, ts)
    }
}

impl hash_policy_traits_c702 {
    #[inline]
    pub unsafe fn apply_dd04(f: *mut EqualElement_OpIndex_equal_to_OpIndex, ts: *mut pair_const_OpIndex_54da) -> bool {
        FlatHashMapPolicyBase::apply_d7d4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2003(f: *mut HashElement_Hash_OpIndex_1_0, ts: *mut pair_const_OpIndex_54da) -> usize {
        FlatHashMapPolicyBase::apply_709a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1a26(
        f: *mut raw_hash_set_66dd_EmplaceDecomposable,
        ts: *mut pair_OpIndex_fc65,
    ) -> __Cr_pair_iterator_bool_e3ccd {
        FlatHashMapPolicyBase::apply_2c49(f, ts)
    }
}

impl hash_policy_traits_08b2 {
    #[inline]
    pub unsafe fn apply_9a1d(
        f: *mut EqualElement_OpIndex_equal_to_OpIndex,
        ts: *mut pair_const_OpIndex_Deduplicator_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_17fa_EqualElement_OpIndex_equal_to_OpIndex_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_711d(
        f: *mut HashElement_Hash_OpIndex_1_0,
        ts: *mut pair_const_OpIndex_Deduplicator_ptr,
    ) -> usize {
        FlatHashMapPolicyBase::apply_21d4(f, ts)
    }
}

impl hash_policy_traits_5eed {
    #[inline]
    pub unsafe fn apply_e643(
        f: *mut EqualElement_V_String__equal_to_V_String_,
        ts: *mut pair_const_V_String__c781,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1fd1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7930(f: *mut HashElement_Hash_V_String__1_0, ts: *mut pair_const_V_String__c781) -> usize {
        FlatHashMapPolicyBase::apply_852b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_46f6(
        f: *mut raw_hash_set_4d9d_EmplaceDecomposable,
        ts: *mut pair_V_String__9a23,
    ) -> __Cr_pair_iterator_bool_01fe7 {
        FlatHashMapPolicyBase::apply_bb19(f, ts)
    }
}

impl hash_policy_traits_62b5 {
    #[inline]
    pub unsafe fn apply_11f8(f: *mut EqualElement_BasicBlock_ptr_Eq, ts: *mut pair_b972) -> bool {
        FlatHashMapPolicyBase::apply_4c29(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ccdd(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, ts: *mut pair_b972) -> usize {
        FlatHashMapPolicyBase::apply_8013(f, ts)
    }
}

impl hash_policy_traits_fb1e {
    #[inline]
    pub unsafe fn apply_e8fb(f: *mut EqualElement_BasicBlock_ptr_Eq, ts: *mut pair_6e77) -> bool {
        FlatHashMapPolicyBase::apply_623b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_89fc(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, ts: *mut pair_6e77) -> usize {
        FlatHashMapPolicyBase::apply_2a45(f, ts)
    }
}

impl hash_policy_traits_5f72 {
    #[inline]
    pub unsafe fn apply_12a2(f: *mut EqualElement_BasicBlock_ptr_Eq, ts: *mut pair_61f4) -> bool {
        FlatHashMapPolicyBase::apply_25b7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3755(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, ts: *mut pair_61f4) -> usize {
        FlatHashMapPolicyBase::apply_eb36(f, ts)
    }
}

impl hash_policy_traits_87fb {
    #[inline]
    pub unsafe fn apply_49ac(f: *mut EqualElement_DeoptFrame_ptr_Eq, ts: *mut pair_43c8) -> bool {
        FlatHashMapPolicyBase::apply_afb3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1eb4(f: *mut container_internal_HashElement_Hash_1_0_952bd, ts: *mut pair_43c8) -> usize {
        FlatHashMapPolicyBase::apply_0859(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa4b(
        f: *mut raw_hash_set_687d_EmplaceDecomposable,
        ts: *mut *mut DeoptFrame,
        ts_3: *mut pair_Register_i32,
    ) -> __Cr_pair_iterator_bool_646ed {
        FlatHashMapPolicyBase::apply_2dcb(f, ts, ts_3)
    }
}

impl hash_policy_traits_20d9 {
    #[inline]
    pub unsafe fn apply_02e7(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
        ts: *mut pair_8932,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ed89(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d020(f: *mut container_internal_HashElement_Hash_1_0_edef3, ts: *mut pair_8932) -> usize {
        FlatHashMapPolicyBase::apply_939b(f, ts)
    }
}

impl hash_policy_traits_9a25 {
    #[inline]
    pub unsafe fn apply_9f46(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_de645,
        ts: *mut pair_a287,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5c9d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b453(f: *mut container_internal_HashElement_Hash_1_0_edef3, ts: *mut pair_a287) -> usize {
        FlatHashMapPolicyBase::apply_ec59(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f31b(
        f: *mut raw_hash_set_872d_EmplaceDecomposable,
        ts: *mut pair_0f8d,
    ) -> __Cr_pair_iterator_bool_53a16 {
        FlatHashMapPolicyBase::apply_6b70(f, ts)
    }
}

impl hash_policy_traits_dbee {
    #[inline]
    pub unsafe fn apply_842b(
        f: *mut container_internal_EqualElement_LoadTaggedField_ptr_Eq_ed3e2,
        ts: *mut pair_d024,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6f66(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5eff(f: *mut container_internal_HashElement_Hash_1_0_6a1ba, ts: *mut pair_d024) -> usize {
        FlatHashMapPolicyBase::apply_f7f2(f, ts)
    }
}

impl hash_policy_traits_fbac {
    #[inline]
    pub unsafe fn apply_a931(f: *mut EqualElement_Abort_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_7223(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9bea(
        f: *mut EqualElement_AllocateElementsArray_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_dfd5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5b12(
        f: *mut EqualElement_AllocationBlock_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7bb7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8858(
        f: *mut EqualElement_ArgumentsElements_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_014c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fbdf(
        f: *mut EqualElement_ArgumentsLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d1e8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9be6(f: *mut EqualElement_8909, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_5b82(f, ts)
    }

    #[inline]
    pub unsafe fn apply_21b1(
        f: *mut EqualElement_AssertInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4e11(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1a4b(
        f: *mut EqualElement_AssertPeeled_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fe6e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9669(
        f: *mut EqualElement_AssertRangeFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fcb4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e812(
        f: *mut EqualElement_AssertRangeInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3e67(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7d9d(f: *mut EqualElement_AssumeMap_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_543e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1223(
        f: *mut EqualElement_AssumeType_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a3c2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2139(
        f: *mut EqualElement_BigIntBinaryOperation_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0bef(f, ts)
    }

    #[inline]
    pub unsafe fn apply_52e4(
        f: *mut EqualElement_BigIntCompare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6b47(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bb42(
        f: *mut EqualElement_BigIntNegate_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9982(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6dbd(
        f: *mut EqualElement_BranchIfFloat64Compare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_f635(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9f09(
        f: *mut EqualElement_BranchIfFloat64IsHole_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4859(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fb8a(f: *mut EqualElement_9082, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_7360(f, ts)
    }

    #[inline]
    pub unsafe fn apply_abad(f: *mut EqualElement_d87d, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_4bda(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8183(f: *mut EqualElement_f41a, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_bf8d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a471(f: *mut EqualElement_ad00, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_d671(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6b13(
        f: *mut EqualElement_BranchIfInt32Compare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fd62(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2f81(f: *mut EqualElement_78cc, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_116d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a8fa(f: *mut EqualElement_ce5f, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_4dcb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_81c2(
        f: *mut EqualElement_BranchIfJSReceiver_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e92c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4fa7(
        f: *mut EqualElement_BranchIfReferenceEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0b9f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d4bd(
        f: *mut EqualElement_BranchIfRootConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a1e9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_795c(
        f: *mut EqualElement_BranchIfSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_270b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8be0(
        f: *mut EqualElement_BranchIfToBooleanTrue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b23e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c9c4(
        f: *mut EqualElement_BranchIfTypedArrayBounds_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_f50a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d674(
        f: *mut EqualElement_BranchIfUint32Compare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2d54(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ce08(
        f: *mut EqualElement_BranchIfUndefinedOrNull_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ff57(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4991(
        f: *mut EqualElement_BranchIfUndetectable_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4c1a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3472(
        f: *mut EqualElement_BuiltinStringFromCharCode_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ec38(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4136(f: *mut EqualElement_5a27, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_df38(f, ts)
    }

    #[inline]
    pub unsafe fn apply_836c(f: *mut EqualElement_Call_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_01be(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e483(
        f: *mut EqualElement_CallBuiltin_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_198e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bb57(
        f: *mut EqualElement_CallForwardVarargs_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_52e9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1224(
        f: *mut EqualElement_CallKnownApiFunction_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d068(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa0a(
        f: *mut EqualElement_CallKnownBuiltin_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4034(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a770(
        f: *mut EqualElement_CallKnownJSFunction_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5bb7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a652(
        f: *mut EqualElement_CallRuntime_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c587(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9b2f(f: *mut EqualElement_CallSelf_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_b41e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5e64(
        f: *mut EqualElement_CallWithArrayLike_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7503(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c45(
        f: *mut EqualElement_CallWithSpread_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b0a2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4006(f: *mut EqualElement_4e33, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_2bc1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5f2d(
        f: *mut EqualElement_ChangeInt32ToFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_eee4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_92e5(
        f: *mut EqualElement_ChangeInt32ToHoleyFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_855f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f13e(
        f: *mut EqualElement_ChangeIntPtrToFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e164(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5e87(
        f: *mut EqualElement_ChangeUint32ToFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_bef0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6893(f: *mut EqualElement_4e3c, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_ae8f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5b7f(f: *mut EqualElement_dc96, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0efb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab80(
        f: *mut EqualElement_CheckConstructResult_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4d6f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_56ce(f: *mut EqualElement_4b9b, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_6539(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0cc3(
        f: *mut EqualElement_CheckDetectableCallable_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7e18(f, ts)
    }

    #[inline]
    pub unsafe fn apply_987d(
        f: *mut EqualElement_CheckDynamicValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0ad4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_75f8(
        f: *mut EqualElement_CheckFloat64IsSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6cf9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d0ad(
        f: *mut EqualElement_CheckFloat64SameValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_73e6_EqualElement_CheckFloat64SameValue_ptr_Eq_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4fbf(
        f: *mut EqualElement_CheckHeapObject_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6487(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5a1e(
        f: *mut EqualElement_CheckHoleyFloat64IsSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c659(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d9f1(f: *mut EqualElement_c788, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_bcb9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_888f(
        f: *mut EqualElement_CheckHomomorphicMap_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b367(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1246(
        f: *mut EqualElement_CheckInstanceType_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_19ee(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f339(
        f: *mut EqualElement_CheckInt32Condition_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3f5c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cabb(
        f: *mut EqualElement_CheckInt32IsSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5fec(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b1d6(
        f: *mut EqualElement_CheckIntPtrIsSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_474a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e1e3(
        f: *mut EqualElement_CheckJSDataViewBounds_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6d45(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d025(f: *mut EqualElement_70b4, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_f435(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f718(
        f: *mut EqualElement_CheckMaglevType_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b353(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2a3d(f: *mut EqualElement_CheckMaps_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_a348(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9868(f: *mut EqualElement_2019, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_c932(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6500(
        f: *mut EqualElement_CheckMapsWithMigration_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_06e0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0fc3(f: *mut EqualElement_2435, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_5b55(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ac8c(
        f: *mut EqualElement_CheckNotHole_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_aea9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c524(
        f: *mut EqualElement_CheckNotUndefined_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1c85(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8e24(
        f: *mut EqualElement_CheckNumber_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cd2c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d7b9(f: *mut EqualElement_CheckSmi_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_969b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_dd1c(
        f: *mut EqualElement_CheckString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fc54(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3581(
        f: *mut EqualElement_CheckStringOrOddball_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fb10(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cda1(f: *mut EqualElement_8811, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_1e3e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_51fb(
        f: *mut EqualElement_CheckSymbol_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5f16(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7d34(
        f: *mut EqualElement_CheckTypedArrayBounds_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_89d6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fba4(
        f: *mut EqualElement_CheckTypedArrayValid_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_19a4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_111a(
        f: *mut EqualElement_CheckUint32IsSmi_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_00e9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f90b(
        f: *mut EqualElement_CheckValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_64d8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f474(
        f: *mut EqualElement_CheckValueEqualsInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fcbf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2447(
        f: *mut EqualElement_CheckValueEqualsString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_95cf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_adaa(
        f: *mut EqualElement_CheckedFloat64ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_27d0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6d58(f: *mut EqualElement_622d, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0036(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab2a(
        f: *mut EqualElement_CheckedFloat64ToUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8ab4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_577a(f: *mut EqualElement_22a5, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_ddd4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_52f9(f: *mut EqualElement_2fa6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_d958(f, ts)
    }

    #[inline]
    pub unsafe fn apply_385a(f: *mut EqualElement_0f82, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_88ed(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3f78(f: *mut EqualElement_ac3c, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_a682(f, ts)
    }

    #[inline]
    pub unsafe fn apply_78e2(
        f: *mut EqualElement_CheckedInt32ToUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_736b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_95c5(
        f: *mut EqualElement_CheckedIntPtrToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ff37(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ac26(
        f: *mut EqualElement_CheckedIntPtrToUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0d9c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9dbd(
        f: *mut EqualElement_CheckedInternalizedString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_54e4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c73a(f: *mut EqualElement_22c8, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_8db7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4349(f: *mut EqualElement_6eb7, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_322c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_df3e(f: *mut EqualElement_b641, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_e39f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e8b7(
        f: *mut EqualElement_CheckedNumberToFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e4b1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4bb3(
        f: *mut EqualElement_CheckedNumberToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2060(f, ts)
    }

    #[inline]
    pub unsafe fn apply_816c(
        f: *mut EqualElement_CheckedObjectToIndex_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e3ed(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a194(
        f: *mut EqualElement_CheckedSmiDecrement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9a47(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0284(
        f: *mut EqualElement_CheckedSmiIncrement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fcd1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7a6a(
        f: *mut EqualElement_CheckedSmiSizedInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_16f3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b1ef(
        f: *mut EqualElement_CheckedSmiTagFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5fa8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b514(
        f: *mut EqualElement_CheckedSmiTagHoleyFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8e92(f, ts)
    }

    #[inline]
    pub unsafe fn apply_343e(
        f: *mut EqualElement_CheckedSmiTagInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ac53(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c56e(
        f: *mut EqualElement_CheckedSmiTagIntPtr_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d813(f, ts)
    }

    #[inline]
    pub unsafe fn apply_239f(
        f: *mut EqualElement_CheckedSmiTagUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3531(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2e66(
        f: *mut EqualElement_CheckedSmiUntag_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1960(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa59(
        f: *mut EqualElement_CheckedUint32ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ea11(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a957(
        f: *mut EqualElement_CheckpointedJump_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cbe3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_06e6(
        f: *mut EqualElement_ConsStringMap_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_201b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4d19(
        f: *mut EqualElement_ConstantGapMove_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_aa99(f, ts)
    }

    #[inline]
    pub unsafe fn apply_00b6(f: *mut EqualElement_Construct_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_40e8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2e43(
        f: *mut EqualElement_ConstructForwardVarargs_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0a6e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ac3c(
        f: *mut EqualElement_ConstructWithSpread_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_11ad(f, ts)
    }

    #[inline]
    pub unsafe fn apply_73df(
        f: *mut EqualElement_ConvertHoleToUndefined_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c375(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9737(
        f: *mut EqualElement_ConvertReceiver_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6b2b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e514(
        f: *mut EqualElement_CreateArrayLiteral_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4655(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f9ee(
        f: *mut EqualElement_CreateClosure_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4810(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d1d9(
        f: *mut EqualElement_CreateFastArrayElements_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ee6b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_38b5(
        f: *mut EqualElement_CreateFunctionContext_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a256(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a4c3(
        f: *mut EqualElement_CreateObjectLiteral_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_21a0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e7d9(
        f: *mut EqualElement_CreateRegExpLiteral_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0415(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0471(
        f: *mut EqualElement_CreateShallowArrayLiteral_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6e73(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5eb1(f: *mut EqualElement_d29e, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_1c05(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4858(f: *mut EqualElement_Dead_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_d468(f, ts)
    }

    #[inline]
    pub unsafe fn apply_eebc(f: *mut EqualElement_DeadValue_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_e68a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5652(
        f: *mut EqualElement_DebugBreak_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c7fd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_90b5(
        f: *mut EqualElement_DefineKeyedOwnGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b9cc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6fe1(
        f: *mut EqualElement_DefineNamedOwnGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c647(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1a0c(
        f: *mut EqualElement_DeleteProperty_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_aa66(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6adb(f: *mut EqualElement_Deopt_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_e70b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9fa4(f: *mut EqualElement_e13a, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_918c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2c3c(f: *mut EqualElement_1edc, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_97ae(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5869(
        f: *mut EqualElement_FastCreateClosure_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5fcc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6c00(
        f: *mut EqualElement_Float64Abs_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7ad9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fc35(
        f: *mut EqualElement_Float64Add_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4dcb_EqualElement_Float64Add_ptr_Eq_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2a7f(
        f: *mut EqualElement_Float64Compare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_73e6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9e09(
        f: *mut EqualElement_Float64Constant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b806(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e66d(
        f: *mut EqualElement_Float64CountLeadingZeros_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8fc0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0789(
        f: *mut EqualElement_Float64Divide_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5741(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8df6(
        f: *mut EqualElement_Float64Exponentiate_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_170d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5a88(
        f: *mut EqualElement_Float64Ieee754Binary_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7069(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2afd(
        f: *mut EqualElement_Float64Ieee754Unary_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a6e1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5692(
        f: *mut EqualElement_Float64Max_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5aac(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6fbb(
        f: *mut EqualElement_Float64Min_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7a2f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_539b(
        f: *mut EqualElement_Float64Modulus_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_013a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8584(
        f: *mut EqualElement_Float64Multiply_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0076(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d131(
        f: *mut EqualElement_Float64Negate_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_53d7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8420(
        f: *mut EqualElement_Float64Round_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_55d7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5a63(
        f: *mut EqualElement_Float64RoundToFloat32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5845(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c58b(
        f: *mut EqualElement_Float64SameValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_716f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_323b(
        f: *mut EqualElement_Float64SpeculateSafeAdd_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d895(f, ts)
    }

    #[inline]
    pub unsafe fn apply_26af(
        f: *mut EqualElement_Float64Sqrt_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1858(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4706(
        f: *mut EqualElement_Float64Subtract_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_faf9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f019(
        f: *mut EqualElement_Float64ToBoolean_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6090(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab12(
        f: *mut EqualElement_Float64ToSilencedFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_980a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_13a0(
        f: *mut EqualElement_Float64ToString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1141(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3e3c(
        f: *mut EqualElement_Float64ToTagged_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d45f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_adf6(
        f: *mut EqualElement_Float64ToUint8Clamped_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_324a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e5a2(f: *mut EqualElement_ForInNext_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_f02e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_598a(
        f: *mut EqualElement_ForInPrepare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6e80(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4076(
        f: *mut EqualElement_FulfillPromise_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7030(f, ts)
    }

    #[inline]
    pub unsafe fn apply_48ad(
        f: *mut EqualElement_FunctionEntryStackCheck_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5bb1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1c2a(f: *mut EqualElement_GapMove_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_59af(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1906(
        f: *mut EqualElement_GeneratorRestoreRegister_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9118(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9401(
        f: *mut EqualElement_GeneratorStore_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cdf0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f21c(
        f: *mut EqualElement_GenericAdd_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ab59(f, ts)
    }

    #[inline]
    pub unsafe fn apply_da17(
        f: *mut EqualElement_GenericBitwiseAnd_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d3e1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5d23(
        f: *mut EqualElement_GenericBitwiseNot_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_43d7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_86e7(
        f: *mut EqualElement_GenericBitwiseOr_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_28cf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_671e(
        f: *mut EqualElement_GenericBitwiseXor_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1bde(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d2df(
        f: *mut EqualElement_GenericDecrement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9586(f, ts)
    }

    #[inline]
    pub unsafe fn apply_27b3(
        f: *mut EqualElement_GenericDivide_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7763(f, ts)
    }

    #[inline]
    pub unsafe fn apply_30cd(
        f: *mut EqualElement_GenericEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2f20(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3abb(
        f: *mut EqualElement_GenericExponentiate_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b451(f, ts)
    }

    #[inline]
    pub unsafe fn apply_052e(
        f: *mut EqualElement_GenericGreaterThan_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_879a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_492a(
        f: *mut EqualElement_GenericGreaterThanOrEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_bae3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a893(
        f: *mut EqualElement_GenericIncrement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_223d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2048(
        f: *mut EqualElement_GenericLessThan_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0070(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4264(
        f: *mut EqualElement_GenericLessThanOrEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_f4ed(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa47(
        f: *mut EqualElement_GenericModulus_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1028(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4d06(
        f: *mut EqualElement_GenericMultiply_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7c76(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fd08(
        f: *mut EqualElement_GenericNegate_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_abf0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8b02(
        f: *mut EqualElement_GenericShiftLeft_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_70a3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_818a(
        f: *mut EqualElement_GenericShiftRight_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d602(f, ts)
    }

    #[inline]
    pub unsafe fn apply_501c(
        f: *mut EqualElement_GenericShiftRightLogical_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_71fe(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1481(
        f: *mut EqualElement_GenericStrictEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ae5d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1526(
        f: *mut EqualElement_GenericSubtract_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_df7f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_93e7(f: *mut EqualElement_a6a6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_c36b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f956(
        f: *mut EqualElement_GetIterator_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7fb8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bcc9(
        f: *mut EqualElement_GetKeyedGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_33f5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0630(
        f: *mut EqualElement_GetSecondReturnedValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c3e9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6c90(
        f: *mut EqualElement_GetTemplateObject_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ef42(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab93(f: *mut EqualElement_9cc8, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_fe7e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4cf5(
        f: *mut EqualElement_HasInPrototypeChain_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8150(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5835(
        f: *mut EqualElement_HeapConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_95f5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2396(
        f: *mut EqualElement_HoleyFloat64Constant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_77cc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f85d(f: *mut EqualElement_caad, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_cb32(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c10(
        f: *mut EqualElement_HoleyFloat64ToTagged_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b82d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cb4b(f: *mut EqualElement_Identity_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_db22(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e9c3(
        f: *mut EqualElement_InitialValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ae1b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_59dd(
        f: *mut container_internal_EqualElement_InlinedAllocation_ptr_Eq_c620f,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4419(f, ts)
    }

    #[inline]
    pub unsafe fn apply_72c1(
        f: *mut EqualElement_Int32AbsWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9dfd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ebbf(f: *mut EqualElement_Int32Add_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_b4a2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6f20(
        f: *mut EqualElement_Int32AddWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2a65(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e15c(
        f: *mut EqualElement_Int32BitwiseAnd_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_759e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7850(
        f: *mut EqualElement_Int32BitwiseNot_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3175(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4468(
        f: *mut EqualElement_Int32BitwiseOr_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_55aa(f, ts)
    }

    #[inline]
    pub unsafe fn apply_03b0(
        f: *mut EqualElement_Int32BitwiseXor_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d282(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8eeb(
        f: *mut EqualElement_Int32Compare_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_7c37(f, ts)
    }

    #[inline]
    pub unsafe fn apply_42ec(
        f: *mut EqualElement_Int32Constant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9ba3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6d52(
        f: *mut EqualElement_Int32CountLeadingZeros_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5e66(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5572(
        f: *mut EqualElement_Int32Decrement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3b70(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b55e(f: *mut EqualElement_75e6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_062c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bd43(
        f: *mut EqualElement_Int32Divide_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a95a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0f31(
        f: *mut EqualElement_Int32DivideWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_bb88(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f1b9(
        f: *mut EqualElement_Int32Increment_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_183b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6879(f: *mut EqualElement_a0c4, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_fec5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b0f0(
        f: *mut EqualElement_Int32ModulusWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8d71(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4683(
        f: *mut EqualElement_Int32Multiply_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8d95(f, ts)
    }

    #[inline]
    pub unsafe fn apply_db03(f: *mut EqualElement_0b6c, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_3fba(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a610(
        f: *mut EqualElement_Int32MultiplyWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0ea3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2078(
        f: *mut EqualElement_Int32NegateWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9f01(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0614(
        f: *mut EqualElement_Int32ShiftLeft_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ddcb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c170(
        f: *mut EqualElement_Int32ShiftRight_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b075(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a38a(
        f: *mut EqualElement_Int32ShiftRightLogical_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_acfe(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6524(
        f: *mut EqualElement_Int32Subtract_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e241(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3c57(
        f: *mut EqualElement_Int32SubtractWithOverflow_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a947(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f32b(
        f: *mut EqualElement_Int32ToBoolean_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_12c6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a238(
        f: *mut EqualElement_Int32ToNumber_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_aa35(f, ts)
    }

    #[inline]
    pub unsafe fn apply_961c(
        f: *mut EqualElement_Int32ToString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a933(f, ts)
    }

    #[inline]
    pub unsafe fn apply_12a2(
        f: *mut EqualElement_Int32ToUint8Clamped_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_255c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1788(
        f: *mut EqualElement_IntPtrConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_bb27(f, ts)
    }

    #[inline]
    pub unsafe fn apply_753a(
        f: *mut EqualElement_IntPtrToBoolean_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_05fe(f, ts)
    }

    #[inline]
    pub unsafe fn apply_30dd(
        f: *mut EqualElement_IntPtrToNumber_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fbab(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3f28(f: *mut EqualElement_Jump_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_78bb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_31ea(f: *mut EqualElement_JumpLoop_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_2f19(f, ts)
    }

    #[inline]
    pub unsafe fn apply_79d3(
        f: *mut EqualElement_LoadContextSlot_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2c66(f, ts)
    }

    #[inline]
    pub unsafe fn apply_56ee(
        f: *mut EqualElement_LoadContextSlotNoCells_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6c09(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ace2(
        f: *mut EqualElement_LoadDataViewByteLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d0ae(f, ts)
    }

    #[inline]
    pub unsafe fn apply_91b4(
        f: *mut EqualElement_LoadDataViewDataPointer_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_c4b5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_07a4(
        f: *mut EqualElement_LoadDictionaryField_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_536d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_444c(f: *mut EqualElement_2e17, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_f5ab(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6875(
        f: *mut EqualElement_LoadDoubleDataViewElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_964e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3483(f: *mut EqualElement_83ce, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_b52a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bfa1(
        f: *mut EqualElement_LoadEnumCacheLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8622(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d618(
        f: *mut EqualElement_LoadFixedArrayElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6a07(f, ts)
    }

    #[inline]
    pub unsafe fn apply_575a(f: *mut EqualElement_246a, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_038d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5e52(
        f: *mut EqualElement_LoadFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_62dd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_da7d(
        f: *mut EqualElement_LoadGlobal_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_fb71(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1ba1(f: *mut EqualElement_9ae6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_30b5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d2c8(f: *mut EqualElement_LoadInt32_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9e62(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0a99(
        f: *mut EqualElement_LoadInt32DataViewElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4c9f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_113a(
        f: *mut EqualElement_LoadNamedFromSuperGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_30f3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ba7f(
        f: *mut EqualElement_LoadNamedGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4428(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b371(f: *mut EqualElement_378c, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_d61d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0d7e(f: *mut EqualElement_3ed3, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_022d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e320(
        f: *mut container_internal_EqualElement_LoadTaggedField_ptr_Eq_e7b5e,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8d29(f, ts)
    }

    #[inline]
    pub unsafe fn apply_71f8(f: *mut EqualElement_5428, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_2379(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5a49(
        f: *mut EqualElement_LoadTypedArrayLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9e85(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6043(
        f: *mut EqualElement_LoadUint32DataViewElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_62ff(f, ts)
    }

    #[inline]
    pub unsafe fn apply_64d0(f: *mut EqualElement_f5be, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9e08(f, ts)
    }

    #[inline]
    pub unsafe fn apply_973e(f: *mut EqualElement_46c1, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0b63(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bbb3(
        f: *mut EqualElement_LogicalNot_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6cfc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_be83(
        f: *mut EqualElement_MajorGCForCompilerTesting_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0ef9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4cda(
        f: *mut EqualElement_MapPrototypeGet_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_30b9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_dc69(
        f: *mut EqualElement_MapPrototypeGetInt32Key_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6aba(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d568(
        f: *mut EqualElement_MaybeGrowFastElements_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3205(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7f6f(
        f: *mut EqualElement_MigrateMapIfNeeded_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3d90(f, ts)
    }

    #[inline]
    pub unsafe fn apply_067a(
        f: *mut EqualElement_NewConsString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ed8d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c8b6(
        f: *mut EqualElement_NumberToString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6253(f, ts)
    }

    #[inline]
    pub unsafe fn apply_63fc(
        f: *mut EqualElement_ObjectIsArray_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b8f3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7683(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_94f16,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_61f7(f, ts)
    }

    #[inline]
    pub unsafe fn apply_fa6c(
        f: *mut EqualElement_ProcessWasmArgument_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_e7c9(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6fb7(f: *mut EqualElement_036b, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_42bc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f317(f: *mut EqualElement_8bc1, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_4f7f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c740(
        f: *mut EqualElement_RegisterInput_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a87a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9d81(
        f: *mut EqualElement_RestLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_8f1b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ef3f(f: *mut EqualElement_Retain_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9878(f, ts)
    }

    #[inline]
    pub unsafe fn apply_aefa(f: *mut EqualElement_Return_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_47f0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_736d(
        f: *mut EqualElement_ReturnedValue_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cf8c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_502d(
        f: *mut EqualElement_RootConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_86d8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_115c(f: *mut EqualElement_7a71, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9c1e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4ebf(
        f: *mut EqualElement_SetKeyedGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5878(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2a32(
        f: *mut EqualElement_SetNamedGeneric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3fe2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_72f7(
        f: *mut EqualElement_SetPendingMessage_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_859a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_07b0(
        f: *mut EqualElement_SetPrototypeHas_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a444(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cb91(
        f: *mut EqualElement_SmiConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2138(f, ts)
    }

    #[inline]
    pub unsafe fn apply_72a0(
        f: *mut EqualElement_SmiToString_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b909(f, ts)
    }

    #[inline]
    pub unsafe fn apply_095b(f: *mut EqualElement_579a, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_95e3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_70ab(f: *mut EqualElement_148a, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_aa9b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6bfb(f: *mut EqualElement_02a9, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_340e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a3fe(f: *mut EqualElement_6316, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_fb73(f, ts)
    }

    #[inline]
    pub unsafe fn apply_115d(f: *mut EqualElement_90c3, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_3af6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_76eb(f: *mut EqualElement_b282, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_eb70(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8012(f: *mut EqualElement_05e9, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9e30(f, ts)
    }

    #[inline]
    pub unsafe fn apply_da51(
        f: *mut EqualElement_StoreFixedDoubleArrayHole_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_79d3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9bd4(f: *mut EqualElement_14aa, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_4a73(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3f04(
        f: *mut EqualElement_StoreFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_85bf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_88ca(
        f: *mut EqualElement_StoreFloat64ContextCell_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_29be(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1f35(
        f: *mut EqualElement_StoreGlobal_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0e5b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9ebb(f: *mut EqualElement_886e, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_fb5f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ac7b(
        f: *mut EqualElement_StoreInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_51ec(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0670(
        f: *mut EqualElement_StoreInt32ContextCell_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b690(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0448(
        f: *mut EqualElement_StoreInt32DataViewElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_29e7_EqualElement_StoreInt32DataViewElement_ptr_Eq_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b777(f: *mut EqualElement_dc20, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0d17(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ee41(
        f: *mut EqualElement_StoreIntTypedArrayElement_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_6a23(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c6e(f: *mut EqualElement_StoreMap_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_1c1e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_24ce(
        f: *mut EqualElement_StoreSmiContextCell_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ac3b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0711(f: *mut EqualElement_4dfc, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_7dd4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b6c5(f: *mut EqualElement_3645, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_5dfd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e513(f: *mut EqualElement_a345, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_350f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1f79(f: *mut EqualElement_StringAt_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_b7b8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e515(
        f: *mut EqualElement_StringConcat_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_863f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3bd1(
        f: *mut EqualElement_StringEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a331(f, ts)
    }

    #[inline]
    pub unsafe fn apply_45bb(
        f: *mut EqualElement_StringIndexOf_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_65bb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c26b(
        f: *mut EqualElement_StringLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_808f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_eba1(
        f: *mut EqualElement_StringLocaleCompareIntl_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_53da(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e24f(
        f: *mut EqualElement_StringSlice_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b7cf(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cc95(
        f: *mut EqualElement_StringSubstring_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b0f6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8b93(f: *mut EqualElement_Switch_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_3398(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2a5b(
        f: *mut EqualElement_TaggedCountLeadingZeros_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b6b8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0c1a(
        f: *mut EqualElement_TaggedEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5641(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0ad0(
        f: *mut EqualElement_TaggedIndexConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1dc2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f277(
        f: *mut EqualElement_TaggedNotEqual_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_be7a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3ffc(
        f: *mut EqualElement_TestInstanceOf_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1f64(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1cb4(
        f: *mut EqualElement_TestTypeOf_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0ada(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6732(
        f: *mut EqualElement_TestUndetectable_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_a879(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b15f(f: *mut EqualElement_Throw_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_78a0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7748(
        f: *mut EqualElement_ThrowIfNotCallable_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_112c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_c6af(f: *mut EqualElement_407e, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9018(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9131(f: *mut EqualElement_bb39, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_5f8f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7698(f: *mut EqualElement_976c, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0701(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bc36(f: *mut EqualElement_77b5, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_579e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e13e(f: *mut EqualElement_ToBoolean_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_48b1(f, ts)
    }

    #[inline]
    pub unsafe fn apply_911e(
        f: *mut EqualElement_ToBooleanLogicalNot_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_f44a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6381(f: *mut EqualElement_ToName_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_4383(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cd0d(
        f: *mut EqualElement_ToNumberOrNumeric_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_94db(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a53e(f: *mut EqualElement_ToObject_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_893f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b0a6(f: *mut EqualElement_ToString_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_fe08(f, ts)
    }

    #[inline]
    pub unsafe fn apply_19a8(f: *mut EqualElement_4786, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_e7b8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9a6a(
        f: *mut EqualElement_TransitionElementsKind_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_93dc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_936f(f: *mut EqualElement_baf7, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9b1d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7ad5(f: *mut EqualElement_Trap_ptr_Eq, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_ad98(f, ts)
    }

    #[inline]
    pub unsafe fn apply_63b2(f: *mut EqualElement_cbc5, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_8501(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0f4f(f: *mut EqualElement_8829, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9946(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b0f5(f: *mut EqualElement_e5e1, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_9a7e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3d84(
        f: *mut EqualElement_TruncateFloat64ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_ac22(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1a5d(f: *mut EqualElement_c711, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_5bcd(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4805(f: *mut EqualElement_99f6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_d003(f, ts)
    }

    #[inline]
    pub unsafe fn apply_813b(
        f: *mut EqualElement_TruncateUint32ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_df3c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4c8a(f: *mut EqualElement_ad71, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_949c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a7c0(f: *mut EqualElement_c4bc, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_0b3f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cf12(
        f: *mut EqualElement_TrustedConstant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2dec(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a6f2(
        f: *mut EqualElement_TurbofanStaticAssert_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9108(f, ts)
    }

    #[inline]
    pub unsafe fn apply_8fea(
        f: *mut EqualElement_Uint32Constant_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_3976(f, ts)
    }

    #[inline]
    pub unsafe fn apply_261f(
        f: *mut EqualElement_Uint32ToNumber_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d166(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ab0a(
        f: *mut EqualElement_Uint32ToUint8Clamped_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_2a9c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_67ce(f: *mut EqualElement_bd11, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_f5c4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2ec4(
        f: *mut EqualElement_UnsafeFloat64ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_9ded(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7f9e(f: *mut EqualElement_30f6, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_b7b6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6e4d(
        f: *mut EqualElement_UnsafeHoleyFloat64ToInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_382c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_05dd(
        f: *mut EqualElement_UnsafeInt32ToUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_4b15(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d791(f: *mut EqualElement_7d3b, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_92f0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a134(f: *mut EqualElement_f956, ts: *mut pair_const_NodeBase_ptr_Snapshot) -> bool {
        FlatHashMapPolicyBase::apply_a041(f, ts)
    }

    #[inline]
    pub unsafe fn apply_edc3(
        f: *mut EqualElement_UnsafeNumberToFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_75b2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e1a2(
        f: *mut EqualElement_UnsafeSmiTagFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_0a30(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7b3f(
        f: *mut EqualElement_UnsafeSmiTagHoleyFloat64_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_56fb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1fa1(
        f: *mut EqualElement_UnsafeSmiTagInt32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_5361(f, ts)
    }

    #[inline]
    pub unsafe fn apply_91b3(
        f: *mut EqualElement_UnsafeSmiTagIntPtr_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_74c3(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ae19(
        f: *mut EqualElement_UnsafeSmiTagUint32_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_d57f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_dc84(
        f: *mut EqualElement_UnsafeSmiUntag_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_442a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d4b2(
        f: *mut EqualElement_UnwrapStringWrapper_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_af6f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bb28(
        f: *mut EqualElement_UpdateJSArrayLength_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_29ae(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b807(
        f: *mut container_internal_EqualElement_VirtualObject_ptr_Eq_28b24,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_1bf5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d185(
        f: *mut EqualElement_WeakMapPrototypeGet_ptr_Eq,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> bool {
        FlatHashMapPolicyBase::apply_cd12(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9a59(
        f: *mut container_internal_HashElement_Hash_1_0_6c81c,
        ts: *mut pair_const_NodeBase_ptr_Snapshot,
    ) -> usize {
        FlatHashMapPolicyBase::apply_1177(f, ts)
    }
}

impl hash_policy_traits_9039 {
    #[inline]
    pub unsafe fn apply_f3fc(
        f: *mut EqualElement_ObjectField_equal_to_ObjectField,
        ts: *mut pair_const_ObjectField_Key,
    ) -> bool {
        FlatHashMapPolicyBase::apply_b185(f, ts)
    }

    #[inline]
    pub unsafe fn apply_754c(f: *mut HashElement_Hash_ObjectField_1_0, ts: *mut pair_const_ObjectField_Key) -> usize {
        FlatHashMapPolicyBase::apply_b6ca(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1db3(
        f: *mut raw_hash_set_fabf_EmplaceDecomposable,
        ts: *mut pair_ObjectField_Key,
    ) -> __Cr_pair_iterator_bool_cefbe {
        FlatHashMapPolicyBase::apply_bac7(f, ts)
    }
}

impl hash_policy_traits_e6ff {
    #[inline]
    pub unsafe fn apply_2d37(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36,
        ts: *mut pair_const_Phi_ptr_0bc8,
    ) -> bool {
        FlatHashMapPolicyBase::apply_732a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5d0c(
        f: *mut container_internal_HashElement_Hash_1_0_07abe,
        ts: *mut pair_const_Phi_ptr_0bc8,
    ) -> usize {
        FlatHashMapPolicyBase::apply_41be(f, ts)
    }
}

impl hash_policy_traits_8f50 {
    #[inline]
    pub unsafe fn apply_a45f(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36,
        ts: *mut pair_const_Phi_ptr_Phi_ptr,
    ) -> bool {
        FlatHashMapPolicyBase::apply_72ce(f, ts)
    }

    #[inline]
    pub unsafe fn apply_7739(
        f: *mut container_internal_HashElement_Hash_1_0_07abe,
        ts: *mut pair_const_Phi_ptr_Phi_ptr,
    ) -> usize {
        FlatHashMapPolicyBase::apply_4e5f(f, ts)
    }
}

impl hash_policy_traits_cd7b {
    #[inline]
    pub unsafe fn apply_3693(f: *mut EqualElement_ValueNode_ptr_Eq, ts: *mut pair_const_ValueNode_ptr_isize) -> bool {
        FlatHashMapPolicyBase::apply_e998(f, ts)
    }

    #[inline]
    pub unsafe fn apply_d074(
        f: *mut container_internal_HashElement_Hash_1_0_241d2,
        ts: *mut pair_const_ValueNode_ptr_isize,
    ) -> usize {
        FlatHashMapPolicyBase::apply_f431(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4e15(
        f: *mut raw_hash_set_f401_EmplaceDecomposable,
        ts: *mut *mut ValueNode,
        ts_3: *mut isize,
    ) -> __Cr_pair_iterator_bool_411a8 {
        FlatHashMapPolicyBase::apply_9b23(f, ts, ts_3)
    }
}

impl hash_policy_traits_f58b {
    #[inline]
    pub unsafe fn apply_c997(f: *mut EqualElement_ValueNode_ptr_Eq, ts: *mut pair_36f9) -> bool {
        FlatHashMapPolicyBase::apply_be3b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_930b(f: *mut container_internal_HashElement_Hash_1_0_241d2, ts: *mut pair_36f9) -> usize {
        FlatHashMapPolicyBase::apply_6e40(f, ts)
    }

    #[inline]
    pub unsafe fn apply_a7aa(
        f: *mut raw_hash_set_b329_EmplaceDecomposable,
        ts: *mut *mut ValueNode,
        ts_3: *mut *mut BasicBlock,
    ) -> __Cr_pair_iterator_bool_2bf16 {
        FlatHashMapPolicyBase::apply_ad71(f, ts, ts_3)
    }
}

impl hash_policy_traits_f2e5 {
    #[inline]
    pub unsafe fn apply_cdff(f: *mut container_internal_EqualElement_Phi_ptr_Eq_96889, ts: *mut pair_a4f4) -> bool {
        FlatHashMapPolicyBase::apply_a247(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bdd6(f: *mut EqualElement_ValueNode_ptr_Eq, ts: *mut pair_a4f4) -> bool {
        FlatHashMapPolicyBase::apply_8259(f, ts)
    }

    #[inline]
    pub unsafe fn apply_371f(f: *mut container_internal_HashElement_Hash_1_0_241d2, ts: *mut pair_a4f4) -> usize {
        FlatHashMapPolicyBase::apply_d3f6(f, ts)
    }
}

impl hash_policy_traits_28da {
    #[inline]
    pub unsafe fn apply_9ef8(
        f: *mut EqualElement_const_HeapObjectHeader_ptr_Eq,
        ts: *mut *const HeapObjectHeader,
    ) -> bool {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::apply_8ab8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5dd6(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93e3a,
        ts: *mut *const HeapObjectHeader,
    ) -> bool {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::apply_0efc(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3b60(
        f: *mut container_internal_HashElement_Hash_1_0_baffa,
        ts: *mut *const HeapObjectHeader,
    ) -> usize {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::apply_4f0c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_73af(
        f: *mut raw_hash_set_8795_EmplaceDecomposable,
        ts: *mut *const HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_f9c16 {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::apply_2745(f, ts)
    }

    #[inline]
    pub unsafe fn apply_48b2(
        f: *mut raw_hash_set_8795_EmplaceDecomposable,
        ts: *const *mut HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_f9c16 {
        FlatHashSetPolicy_const_HeapObjectHeader_ptr::apply_476e(f, ts)
    }
}

impl hash_policy_traits_4460 {
    #[inline]
    pub unsafe fn apply_c724(f: *mut EqualElement_const_AstRawString_ptr_Eq, ts: *mut *const AstRawString) -> bool {
        FlatHashSetPolicy_const_AstRawString_ptr::apply_104a(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4a49(
        f: *mut container_internal_HashElement_Hash_1_0_457fd,
        ts: *mut *const AstRawString,
    ) -> usize {
        FlatHashSetPolicy_const_AstRawString_ptr::apply_c00d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f672(
        f: *mut raw_hash_set_e1cd_EmplaceDecomposable,
        ts: *mut *const AstRawString,
    ) -> __Cr_pair_iterator_bool_a4678 {
        FlatHashSetPolicy_const_AstRawString_ptr::apply_9e96(f, ts)
    }
}

impl hash_policy_traits_a86b {
    #[inline]
    pub unsafe fn apply_fb7a(f: *mut EqualElement_const_PackNode_ptr_Eq, ts: *mut *const PackNode) -> bool {
        FlatHashSetPolicy_const_PackNode_ptr::apply_a253(f, ts)
    }

    #[inline]
    pub unsafe fn apply_716b(f: *mut container_internal_HashElement_Hash_1_0_b9468, ts: *mut *const PackNode) -> usize {
        FlatHashSetPolicy_const_PackNode_ptr::apply_59ae(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2065(
        f: *mut raw_hash_set_2503_EmplaceDecomposable,
        ts: *mut *const PackNode,
    ) -> __Cr_pair_iterator_bool_b7317 {
        FlatHashSetPolicy_const_PackNode_ptr::apply_6a4c(f, ts)
    }
}

impl hash_policy_traits_a5ac {
    #[inline]
    pub unsafe fn apply_3cfa(
        f: *mut container_internal_EqualElement_HeapObjectHeader_ptr_Eq_93a09,
        ts: *mut *mut HeapObjectHeader,
    ) -> bool {
        FlatHashSetPolicy_HeapObjectHeader_ptr::apply_13b4(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f0e1(
        f: *mut container_internal_HashElement_Hash_1_0_f71ed,
        ts: *mut *mut HeapObjectHeader,
    ) -> usize {
        FlatHashSetPolicy_HeapObjectHeader_ptr::apply_3cab(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e6b2(
        f: *mut raw_hash_set_b627_EmplaceDecomposable,
        ts: *mut *mut HeapObjectHeader,
    ) -> __Cr_pair_iterator_bool_2be56 {
        FlatHashSetPolicy_HeapObjectHeader_ptr::apply_d7b1(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_i32 {
    #[inline]
    pub unsafe fn apply_fc01(f: *mut EqualElement_i32_equal_to_i32, ts: *mut i32) -> bool {
        FlatHashSetPolicy_i32::apply_b44d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_74ee(f: *mut HashElement_Hash_i32_1_0, ts: *mut i32) -> usize {
        FlatHashSetPolicy_i32::apply_HashElement_Hash_i32_1_0_i32_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_eb91(
        f: *mut raw_hash_set_FlatHashSetPolicy_i32_EmplaceDecomposable,
        ts: *mut i32,
    ) -> __Cr_pair_iterator_bool_803b8 {
        FlatHashSetPolicy_i32::apply_EmplaceDecomposable_i32(f, ts)
    }

    #[inline]
    pub unsafe fn apply_InsertSlot_0_b655(
        f: *mut raw_hash_set_FlatHashSetPolicy_i32_InsertSlot_0,
        ts: *mut i32,
    ) -> __Cr_pair_iterator_bool_803b8 {
        FlatHashSetPolicy_i32::apply_InsertSlot_0_i32_ref(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_u32 {
    #[inline]
    pub unsafe fn apply_d260(f: *mut EqualElement_u32_equal_to_u32, ts: *mut u32) -> bool {
        FlatHashSetPolicy_u32::apply_a58d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f9d3(f: *mut HashElement_Hash_u32_1_0, ts: *mut u32) -> usize {
        FlatHashSetPolicy_u32::apply_HashElement_Hash_u32_1_0_u32_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bfef(
        f: *mut raw_hash_set_1128_EmplaceDecomposable,
        ts: *mut u32,
    ) -> __Cr_pair_iterator_bool_a01dd {
        FlatHashSetPolicy_u32::container_internal_apply_EmplaceDecomposable_u32_EmplaceDecomposable_ref_u32_ref_585_bda89(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_Isolate_ptr {
    #[inline]
    pub unsafe fn apply_2269(f: *mut EqualElement_Isolate_ptr_Eq, ts: *mut *mut Isolate) -> bool {
        FlatHashSetPolicy_Isolate_ptr::apply_1378(f, ts)
    }

    #[inline]
    pub unsafe fn apply_646a(f: *mut container_internal_HashElement_Hash_1_0_bc3d7, ts: *mut *mut Isolate) -> usize {
        FlatHashSetPolicy_Isolate_ptr::apply_4557(f, ts)
    }

    #[inline]
    pub unsafe fn apply_11cc(
        f: *mut raw_hash_set_FlatHashSetPolicy_Isolate_ptr_EmplaceDecomposable,
        ts: *mut *mut Isolate,
    ) -> __Cr_pair_iterator_bool_3e157 {
        FlatHashSetPolicy_Isolate_ptr::apply_EmplaceDecomposable_Isolate_ptr(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_NormalPage_ptr {
    #[inline]
    pub unsafe fn apply_320c(f: *mut EqualElement_NormalPage_ptr_Eq, ts: *mut *mut NormalPage) -> bool {
        FlatHashSetPolicy_NormalPage_ptr::apply_0bf5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5390(f: *mut container_internal_HashElement_Hash_1_0_9424b, ts: *mut *mut NormalPage) -> usize {
        FlatHashSetPolicy_NormalPage_ptr::apply_1c27(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0604(
        f: *mut raw_hash_set_FlatHashSetPolicy_NormalPage_ptr_EmplaceDecomposable,
        ts: *mut *mut NormalPage,
    ) -> __Cr_pair_iterator_bool_9ee59 {
        FlatHashSetPolicy_NormalPage_ptr::apply_059b(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_Tagged_String_ {
    #[inline]
    pub unsafe fn apply_7f42(f: EqualElement_Tagged_String__KeyEqualSafe, ts: *mut Tagged_String_) -> bool {
        FlatHashSetPolicy_Tagged_String_::apply_d95d(f, ts)
    }

    #[inline]
    pub unsafe fn apply_6d0a(f: HashElement_Hasher_0_8, ts: *mut Tagged_String_) -> usize {
        FlatHashSetPolicy_Tagged_String_::apply_2529(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1688(
        f: *mut raw_hash_set_2ab8_EmplaceDecomposable,
        ts: *mut Tagged_String_,
    ) -> __Cr_pair_iterator_bool_38c01 {
        FlatHashSetPolicy_Tagged_String_::apply_eecf(f, ts)
    }
}

impl hash_policy_traits_2eed {
    #[inline]
    pub unsafe fn apply_4599(f: EqualElement_cf3e, ts: *mut Tagged_ea67) -> bool {
        FlatHashSetPolicy_f50e::apply_7b3c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_073b(f: EqualElement_8a38, ts: *mut Tagged_ea67) -> bool {
        FlatHashSetPolicy_f50e::apply_6fde(f, ts)
    }

    #[inline]
    pub unsafe fn apply_bda3(f: EqualElement_d6a8, ts: *mut Tagged_ea67) -> bool {
        FlatHashSetPolicy_f50e::apply_2622(f, ts)
    }

    #[inline]
    pub unsafe fn apply_ed47(f: EqualElement_Tagged_JSObject_KeyEqualSafe, ts: *mut Tagged_ea67) -> bool {
        FlatHashSetPolicy_f50e::apply_0955(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5e0c(f: HashElement_Hasher_0_8, ts: *mut Tagged_ea67) -> usize {
        FlatHashSetPolicy_f50e::apply_7cf8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2d92(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        ts: *const Tagged_CppGCManagedBase,
    ) -> __Cr_pair_iterator_bool_9b51b {
        FlatHashSetPolicy_f50e::apply_f451(f, ts)
    }

    #[inline]
    pub unsafe fn apply_2d77(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        ts: *const Tagged_CppHeapExternalObject,
    ) -> __Cr_pair_iterator_bool_9b51b {
        FlatHashSetPolicy_f50e::apply_687c(f, ts)
    }

    #[inline]
    pub unsafe fn apply_1254(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        ts: *const Tagged_ExternalString,
    ) -> __Cr_pair_iterator_bool_9b51b {
        FlatHashSetPolicy_f50e::apply_cc66(f, ts)
    }

    #[inline]
    pub unsafe fn apply_58df(
        f: *mut raw_hash_set_9600_EmplaceDecomposable,
        ts: *const Tagged_JSObject,
    ) -> __Cr_pair_iterator_bool_9b51b {
        FlatHashSetPolicy_f50e::apply_5ec2(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_V_None_ {
    #[inline]
    pub unsafe fn apply_fea0(f: *mut EqualElement_V_None__equal_to_V_None_, ts: *mut V_None_) -> bool {
        FlatHashSetPolicy_V_None_::apply_aca6(f, ts)
    }

    #[inline]
    pub unsafe fn apply_61be(f: *mut HashElement_Hash_V_None__1_0, ts: *mut V_None_) -> usize {
        FlatHashSetPolicy_V_None_::apply_d3b8(f, ts)
    }

    #[inline]
    pub unsafe fn apply_9418(
        f: *mut raw_hash_set_3a4d_EmplaceDecomposable,
        ts: *const V_None_,
    ) -> __Cr_pair_iterator_bool_5d312 {
        FlatHashSetPolicy_V_None_::apply_EmplaceDecomposable_V_None__ref(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_BasicBlock_ptr {
    #[inline]
    pub unsafe fn apply_a63c(f: *mut EqualElement_BasicBlock_ptr_Eq, ts: *mut *mut BasicBlock) -> bool {
        FlatHashSetPolicy_BasicBlock_ptr::apply_136e(f, ts)
    }

    #[inline]
    pub unsafe fn apply_41f9(f: *mut container_internal_HashElement_Hash_1_0_a3f6a, ts: *mut *mut BasicBlock) -> usize {
        FlatHashSetPolicy_BasicBlock_ptr::apply_75a2(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cb99(
        f: *mut raw_hash_set_4215_EmplaceDecomposable,
        ts: *const *mut BasicBlock,
    ) -> __Cr_pair_iterator_bool_460a8 {
        FlatHashSetPolicy_BasicBlock_ptr::apply_de9e(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn apply_e823(f: *mut EqualElement_DeoptFrame_ptr_Eq, ts: *mut *mut DeoptFrame) -> bool {
        FlatHashSetPolicy_DeoptFrame_ptr::apply_ae84(f, ts)
    }

    #[inline]
    pub unsafe fn apply_5076(f: *mut container_internal_HashElement_Hash_1_0_952bd, ts: *mut *mut DeoptFrame) -> usize {
        FlatHashSetPolicy_DeoptFrame_ptr::apply_29d5(f, ts)
    }

    #[inline]
    pub unsafe fn apply_b92d(
        f: *mut raw_hash_set_4141_EmplaceDecomposable,
        ts: *const *mut DeoptFrame,
    ) -> __Cr_pair_iterator_bool_6f620 {
        FlatHashSetPolicy_DeoptFrame_ptr::apply_0e6e(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_Phi_ptr {
    #[inline]
    pub unsafe fn apply_9ebf(f: *mut container_internal_EqualElement_Phi_ptr_Eq_05d36, ts: *mut *mut Phi) -> bool {
        FlatHashSetPolicy_Phi_ptr::apply_f2d0(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e915(f: *mut container_internal_HashElement_Hash_1_0_07abe, ts: *mut *mut Phi) -> usize {
        FlatHashSetPolicy_Phi_ptr::apply_HashElement_Hash_1_0_Phi_ptr_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_cf76(
        f: *mut raw_hash_set_7646_EmplaceDecomposable,
        ts: *const *mut Phi,
    ) -> __Cr_pair_iterator_bool_5332e {
        FlatHashSetPolicy_Phi_ptr::apply_EmplaceDecomposable_Phi_ptr_ref(f, ts)
    }
}

impl hash_policy_traits_FlatHashSetPolicy_ValueNode_ptr {
    #[inline]
    pub unsafe fn apply_419b(
        f: *mut container_internal_EqualElement_Phi_ptr_Eq_96889,
        ts: *mut *mut ValueNode,
    ) -> bool {
        FlatHashSetPolicy_ValueNode_ptr::apply_38cb(f, ts)
    }

    #[inline]
    pub unsafe fn apply_0019(f: *mut EqualElement_ValueNode_ptr_Eq, ts: *mut *mut ValueNode) -> bool {
        FlatHashSetPolicy_ValueNode_ptr::apply_9ead(f, ts)
    }

    #[inline]
    pub unsafe fn apply_4638(f: *mut container_internal_HashElement_Hash_1_0_241d2, ts: *mut *mut ValueNode) -> usize {
        FlatHashSetPolicy_ValueNode_ptr::apply_9489(f, ts)
    }

    #[inline]
    pub unsafe fn apply_3233(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        ts: *const *mut Phi,
    ) -> __Cr_pair_iterator_bool_6c164 {
        FlatHashSetPolicy_ValueNode_ptr::apply_EmplaceDecomposable_Phi_ptr_ref(f, ts)
    }

    #[inline]
    pub unsafe fn apply_764f(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        ts: *mut *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_6c164 {
        FlatHashSetPolicy_ValueNode_ptr::apply_6f99(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f414(
        f: *mut raw_hash_set_80a2_EmplaceDecomposable,
        ts: *const *mut ValueNode,
    ) -> __Cr_pair_iterator_bool_6c164 {
        FlatHashSetPolicy_ValueNode_ptr::apply_24cf(f, ts)
    }
}

impl hash_policy_traits_b1f0 {
    #[inline]
    pub unsafe fn apply_76a6(
        f: *mut container_internal_EqualElement_VirtualObject_ptr_Eq_9908f,
        ts: *mut *mut VirtualObject,
    ) -> bool {
        FlatHashSetPolicy_VirtualObject_ptr::apply_6f7b(f, ts)
    }

    #[inline]
    pub unsafe fn apply_f8d7(
        f: *mut container_internal_HashElement_Hash_1_0_fbe20,
        ts: *mut *mut VirtualObject,
    ) -> usize {
        FlatHashSetPolicy_VirtualObject_ptr::apply_0c3f(f, ts)
    }

    #[inline]
    pub unsafe fn apply_e244(
        f: *mut raw_hash_set_8a44_EmplaceDecomposable,
        ts: *mut *mut VirtualObject,
    ) -> __Cr_pair_iterator_bool_8f7e4 {
        FlatHashSetPolicy_VirtualObject_ptr::apply_108b(f, ts)
    }
}

impl hash_policy_traits_cf1d {
    // Returns the "value" (as opposed to the "key") portion of the element. Used
    // by maps to implement `operator[]`, `at()` and `insert_or_assign()`.
    #[inline]
    pub unsafe fn value_bf51(
        elem: *mut __Cr_pair_const_i32_GapMoveTargets_a75c9,
    ) -> *mut ParallelMoveResolver_Register_0_GapMoveTargets {
        FlatHashMapPolicyBase::container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_efc6d(
            elem,
        )
    }
}

impl hash_policy_traits_815f {
    #[inline]
    pub unsafe fn value_9d37(
        elem: *mut __Cr_pair_const_i32_GapMoveTargets_4f041,
    ) -> *mut ParallelMoveResolver_Register_1_GapMoveTargets {
        FlatHashMapPolicyBase::container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_5428f(
            elem,
        )
    }
}

impl hash_policy_traits_2e33 {
    #[inline]
    pub unsafe fn value_2a02(
        elem: *mut __Cr_pair_const_i32_GapMoveTargets_11e30,
    ) -> *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets {
        FlatHashMapPolicyBase::container_internal_value_i32_GapMoveTargets_pair_const_i32_GapMoveTargets_ptr_668_cd973(
            elem,
        )
    }
}
