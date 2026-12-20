// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-cse.h

use crate::src::base::hashing::{hash_value_bool, hash_value_i32, hash_value_u32, hash_value_usize};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{ExternalArrayType, MaybeAssignedFlag, TypedArrayAccessMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InternalizedStringRef, JSTypedArrayRef, MapRef, NameRef, ObjectRef, OptionalMapRef,
    WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::base::hashing::{
    base_hash_value_Ieee754Function_Ieee754Function_296_8b2f8,
    base_hash_value_Ieee754Function_Ieee754Function_296_948ce, base_hash_value_Kind_Kind_296_de29f,
    hash_value_AbortReason, hash_value_AssertCondition, hash_value_CheckType, hash_value_Conversion,
    hash_value_DeoptimizeReason, hash_value_ElementsKind, hash_value_ExternalArrayType, hash_value_Float64,
    hash_value_HeapObjectRef, hash_value_InstanceType, hash_value_InternalizedStringRef, hash_value_IsArrayLength,
    hash_value_JSTypedArrayRef, hash_value_LiteralFlag, hash_value_LoadType, hash_value_MaybeAssignedFlag,
    hash_value_Mode, hash_value_NameRef, hash_value_NodeType, hash_value_NumberConversionMode, hash_value_Opcode,
    hash_value_Operation, hash_value_OptionalMapRef, hash_value_PropertyConstness, hash_value_StringEqualInputMode,
    hash_value_TypedArrayAccessMode, hash_value_ValueNode, hash_value_WeakHomomorphicFixedArrayRef,
};
use crate::src::copies::lib::__utility::swap::swap_ValueNode_ptr;
use crate::src::copies::lib::array::{
    array_ValueNode_ptr_0, array_ValueNode_ptr_1, array_ValueNode_ptr_2, array_ValueNode_ptr_3, array_ValueNode_ptr_4,
};
use crate::src::copies::lib::tuple::{
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_23872,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_49f01,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_5a10b,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_651da,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_81bfa,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_9374b,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_a10dd,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_bb207,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_c6692,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_ed0c6,
    __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_f6094,
    __Cr_apply_Lambda_tuple_Conversion_Lambda_ref_tuple_Conversion_ref_1370_06772,
    __Cr_apply_Lambda_tuple_DeoptimizeReason_Lambda_ref_tuple_DeoptimizeReason_ref_1370_be97b,
    __Cr_apply_Lambda_tuple_ExternalArrayType_Lambda_ref_tuple_ExternalArrayType_ref_1370_c58f9,
    __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_25ac3,
    __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_f730c,
    __Cr_apply_Lambda_tuple_Kind_Lambda_ref_tuple_Kind_ref_1370_f8c93,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_00a21, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_00caf,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_02058, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_022f6,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_037b4, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_04007,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0792c, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0a821,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0b034, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0cd9d,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_102fc, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_19a3b,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_1b463, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_2090f,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_20ba5, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_270f2,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_2864d, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_30064,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_302a4, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_30725,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_329ae, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3633c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_37347, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_38726,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3bb06, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3ceda,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3d84c, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_405e4,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_44200, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4443f,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_44ad1, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_456a1,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_45fc2, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_46598,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_46b07, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4889c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_49d4e, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4a2c0,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4c144, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4dfc6,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_51c21, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_536f3,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_53cda, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_5e53c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_5fbc6, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_60178,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_61849, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_61fbe,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6238f, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_62cf4,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_63f8b, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_64689,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6582f, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_66348,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_69855, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6c949,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6d97b, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6e4e8,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6e72a, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6eec6,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7104b, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7278f,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_72c5f, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_743b6,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_74ad6, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_75e69,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_763c3, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_77737,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_78845, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7fe24,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_812f8, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_84cf7,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8737d, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8911b,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8d6e4, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8e779,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8fa6d, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8fedb,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_95af1, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_97b05,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9cad0, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9d48c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9e2af, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9efa0,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9fb6c, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a5fe1,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a7bcb, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a8a4e,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ac041, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ad80e,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b0371, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b38b1,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b431c, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b6aab,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b6f53, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b86c8,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b9841, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b9be2,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_be4fb, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_bed89,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c0e97, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c141b,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c3982, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c5f3b,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c9d1c, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_cabda,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_cec8b, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_d7fcd,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_d9969, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e0bcf,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e2c8a, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e2d98,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e333e, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e38a2,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e78ec, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ea13c,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec3cb, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec494,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec874, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ecb2a,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_edce5, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_efaa4,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f0015, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f04a2,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f2637, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f533f,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f83e2, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fb38e,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fe13d, __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fe596,
    __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fff77,
    __Cr_apply_Lambda_tuple_LiteralFlag_Lambda_ref_tuple_LiteralFlag_ref_1370_ba643,
    __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_ea66c,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_336d7,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_5a4d4,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_6044c,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_88e98,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_8a674,
    __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_e8ead,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_01965,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_5afd2,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_95b1c,
    __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_e256e,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_0f302,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_927c3,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_bc33b,
    __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_dcf36, apply_Lambda_23b3, apply_Lambda_2c3c,
    apply_Lambda_5cd7, apply_Lambda_67ac, apply_Lambda_7d86, apply_Lambda_9133, apply_Lambda_9b75, apply_Lambda_a79d,
    apply_Lambda_a81a, apply_Lambda_b640, apply_Lambda_dacc,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64,
    ChangeInt32ToHoleyFloat64, ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64,
    CheckConstructResult, CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi,
    CheckFloat64SameValue, CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined,
    CheckInstanceType, CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds,
    CheckJSReceiverOrNullOrUndefined, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi, CheckString,
    CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayBounds, CheckUint32IsSmi,
    CheckValue, CheckValueEqualsInt32, CheckValueEqualsString, CheckedFloat64ToInt32, CheckedFloat64ToSmiSizedInt32,
    CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32,
    CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32, CheckedIntPtrToInt32,
    CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, ConsStringMap, ConstantGapMove, ConvertHoleToUndefined, Dead, Float64Abs,
    Float64Add, Float64Compare, Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary,
    Float64Ieee754Binary_Ieee754Function, Float64Ieee754Unary, Float64Ieee754Unary_Ieee754Function, Float64Max,
    Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64Round_Kind,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, GapMove,
    HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Int32AbsWithOverflow, Int32Add, Int32AddWithOverflow,
    Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare, Int32CountLeadingZeros,
    Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow, Int32Increment,
    Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    IntPtrToBoolean, IntPtrToNumber, IsArrayLength, IsConstantNode, LoadType, LogicalNot, NewConsString, NodeBase,
    NumberConversionMode, NumberToString, PropertyKey, SmiToString, StringConcat, StringEqual, StringEqualInputMode,
    TaggedCountLeadingZeros, TaggedEqual, TaggedNotEqual, TestTypeOf, TestUndetectable, ThrowIfNotCallable,
    ThrowIfNotSuperConstructor, ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole,
    ThrowSuperNotCalledIfTdzHole, ToBoolean, ToBooleanLogicalNot, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUnsafeNumberAsSafeIntToInt32,
    TruncateUnsafeNumberOrOddballToInt32, TurbofanStaticAssert, Uint32ToNumber, Uint32ToUint8Clamped,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::property_details::PropertyConstness;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::{ZoneCompactSet_MapRef, ZoneCompactSet_MapRef_const_iterator};

#[inline]
pub unsafe fn fast_hash_combine_usize(seed: usize, h: usize) -> usize {
    // Implementation from boost. Good enough for GVN.
    h.wrapping_add(0x9e3779b9).wrapping_add(seed << 6).wrapping_add(seed >> 2)
}

pub unsafe fn gvn_hash_value_Operation(in_: Operation) -> usize { hash_value_Operation(in_) }

pub unsafe fn gvn_hash_value_bool(in_: bool) -> usize { hash_value_bool(in_) }

pub unsafe fn gvn_hash_value_i32(in_: i32) -> usize { hash_value_i32(in_) }

pub unsafe fn gvn_hash_value_u32(in_: u32) -> usize { hash_value_u32(in_) }

pub unsafe fn gvn_hash_value_AbortReason(in_: AbortReason) -> usize { hash_value_AbortReason(in_) }

pub unsafe fn gvn_hash_value_DeoptimizeReason(in_: DeoptimizeReason) -> usize { hash_value_DeoptimizeReason(in_) }

pub unsafe fn gvn_hash_value_ElementsKind(in_: ElementsKind) -> usize { hash_value_ElementsKind(in_) }

pub unsafe fn gvn_hash_value_ExternalArrayType(in_: ExternalArrayType) -> usize { hash_value_ExternalArrayType(in_) }

pub unsafe fn gvn_hash_value_Float64(in_: Float64) -> usize { hash_value_Float64(in_) }

pub unsafe fn gvn_hash_value_InstanceType(in_: InstanceType) -> usize { hash_value_InstanceType(in_) }

pub unsafe fn gvn_hash_value_MaybeAssignedFlag(in_: MaybeAssignedFlag) -> usize { hash_value_MaybeAssignedFlag(in_) }

pub unsafe fn gvn_hash_value_Conversion(in_: Object_Conversion) -> usize { hash_value_Conversion(in_) }

pub unsafe fn gvn_hash_value_PropertyConstness(in_: PropertyConstness) -> usize { hash_value_PropertyConstness(in_) }

pub unsafe fn gvn_hash_value_TypedArrayAccessMode(in_: TypedArrayAccessMode) -> usize {
    hash_value_TypedArrayAccessMode(in_)
}

pub unsafe fn gvn_hash_value_HeapObjectRef(in_: *const HeapObjectRef) -> usize { hash_value_HeapObjectRef(in_) }

pub unsafe fn gvn_hash_value_InternalizedStringRef(in_: *const InternalizedStringRef) -> usize {
    hash_value_InternalizedStringRef(in_)
}

pub unsafe fn gvn_hash_value_JSTypedArrayRef(in_: *const JSTypedArrayRef) -> usize { hash_value_JSTypedArrayRef(in_) }

pub unsafe fn gvn_hash_value_NameRef(in_: *const NameRef) -> usize { hash_value_NameRef(in_) }

pub unsafe fn gvn_hash_value_OptionalMapRef(in_: OptionalMapRef) -> usize { hash_value_OptionalMapRef(in_) }

pub unsafe fn gvn_hash_value_WeakHomomorphicFixedArrayRef(in_: *const WeakHomomorphicFixedArrayRef) -> usize {
    hash_value_WeakHomomorphicFixedArrayRef(in_)
}

pub unsafe fn gvn_hash_value_LiteralFlag(in_: TestTypeOfFlags_LiteralFlag) -> usize { hash_value_LiteralFlag(in_) }

pub unsafe fn gvn_hash_value_AssertCondition(in_: AssertCondition) -> usize { hash_value_AssertCondition(in_) }

pub unsafe fn gvn_hash_value_Mode(in_: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode) -> usize {
    hash_value_Mode(in_)
}

pub unsafe fn gvn_hash_value_CheckType(in_: CheckType) -> usize { hash_value_CheckType(in_) }

pub unsafe fn cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_089f2(
    in_: Float64Ieee754Binary_Ieee754Function,
) -> usize {
    base_hash_value_Ieee754Function_Ieee754Function_296_948ce(in_)
}

pub unsafe fn cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_f8a9b(
    in_: Float64Ieee754Unary_Ieee754Function,
) -> usize {
    base_hash_value_Ieee754Function_Ieee754Function_296_8b2f8(in_)
}

pub unsafe fn gvn_hash_value_Kind(in_: Float64Round_Kind) -> usize { base_hash_value_Kind_Kind_296_de29f(in_) }

pub unsafe fn gvn_hash_value_IsArrayLength(in_: IsArrayLength) -> usize { hash_value_IsArrayLength(in_) }

pub unsafe fn gvn_hash_value_LoadType(in_: LoadType) -> usize { hash_value_LoadType(in_) }

pub unsafe fn gvn_hash_value_NodeType(in_: NodeType) -> usize { hash_value_NodeType(in_) }

pub unsafe fn gvn_hash_value_NumberConversionMode(in_: NumberConversionMode) -> usize {
    hash_value_NumberConversionMode(in_)
}

pub unsafe fn gvn_hash_value_StringEqualInputMode(in_: StringEqualInputMode) -> usize {
    hash_value_StringEqualInputMode(in_)
}

#[inline]
pub unsafe fn gvn_hash_value(map: *const MapRef) -> usize { ObjectRef::hash_value(&raw const (*map).base.base) }

#[inline]
pub unsafe fn gvn_hash_value_Register_ref(reg: Register) -> usize { hash_value_i32(reg.index()) }

#[inline]
pub unsafe fn gvn_hash_value_PropertyKey_ref(key: PropertyKey) -> usize { hash_value_usize(key.data()) }

pub unsafe fn gvn_hash_value_MapRef(vector: *const ZoneCompactSet_MapRef) -> usize {
    let mut hash = hash_value_usize((*vector).size());
    let mut begin_1 = ZoneCompactSet_MapRef::begin(vector);
    let end_1 = ZoneCompactSet_MapRef::end(vector);
    while begin_1.op_ne(end_1) {
        let e: MapRef = begin_1.op_deref();
        hash = fast_hash_combine_usize(hash, gvn_hash_value(&raw const e));
        ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
    }
    hash
}

pub unsafe fn fast_hash_combine(seed: usize) -> usize {
    let hash = seed;
    hash
}

pub unsafe fn cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_19dcb(
    seed: usize,
    args: *mut Operation,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Operation_ref_Lambda_76_40457::call(&cse_fast_hash_combine_Operation_ref_Lambda_76_40457 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_Operation(seed: usize, args: *mut Operation) -> usize {
    let mut hash = seed;
    fast_hash_combine_Operation_Lambda::call(&fast_hash_combine_Operation_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_bool(seed: usize, args: *mut bool) -> usize {
    let mut hash = seed;
    fast_hash_combine_bool_Lambda::call(&fast_hash_combine_bool_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_7e3c0(
    seed: usize,
    args: *const Operation,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Operation_ref_Lambda_76_2a495::call(&cse_fast_hash_combine_Operation_ref_Lambda_76_2a495 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_bool_ref(seed: usize, args: *const bool) -> usize {
    let mut hash = seed;
    fast_hash_combine_bool_ref_Lambda::call(&fast_hash_combine_bool_ref_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_usize_i32_ref_DeoptimizeReason_ref_74_9d4b6(
    seed: usize,
    args: *const i32,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_daeb5 =
        cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_daeb5 { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_daeb5::call(&raw const t_1);
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d::call(
        &cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_DeoptimizeReason_ref(seed: usize, args: *const DeoptimizeReason) -> usize {
    let mut hash = seed;
    fast_hash_combine_DeoptimizeReason_ref_Lambda::call(&fast_hash_combine_DeoptimizeReason_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_ExternalArrayType_ref_usize_ExternalArrayType_ref_74_b1c7b(
    seed: usize,
    args: *const ExternalArrayType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_3d584::call(
        &cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_3d584 { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_c0eaa(
    seed: usize,
    args: *const Float64,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e =
        cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e { hash: &raw mut hash, args };
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e::call(&raw const t_1);
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1::call(
        &cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1 { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Conversion_ref_usize_Conversion_ref_74_bd6f2(
    seed: usize,
    args: *const Object_Conversion,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Conversion_ref_Lambda_76_2bf52::call(&cse_fast_hash_combine_Conversion_ref_Lambda_76_2bf52 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef_ref(seed: usize, args: *const ZoneCompactSet_MapRef) -> usize {
    let mut hash = seed;
    fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda::call(&fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_391e(
    seed: usize,
    args: *const HeapObjectRef,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_391e_Lambda_76_6063d =
        cse_fast_hash_combine_391e_Lambda_76_6063d { hash: &raw mut hash, args };
    cse_fast_hash_combine_391e_Lambda_76_6063d::call(&raw const t_1);
    cse_fast_hash_combine_391e_Lambda_76_773ca::call(&cse_fast_hash_combine_391e_Lambda_76_773ca {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_6bb6(
    seed: usize,
    args: *const InternalizedStringRef,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_6bb6_Lambda_76_23a67 =
        cse_fast_hash_combine_6bb6_Lambda_76_23a67 { hash: &raw mut hash, args };
    cse_fast_hash_combine_6bb6_Lambda_76_23a67::call(&raw const t_1);
    cse_fast_hash_combine_6bb6_Lambda_76_abeaa::call(&cse_fast_hash_combine_6bb6_Lambda_76_abeaa {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_1b58f(seed: usize, args: *const NameRef) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_NameRef_ref_Lambda_76_8bd5e::call(&cse_fast_hash_combine_NameRef_ref_Lambda_76_8bd5e {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_LiteralFlag_ref(seed: usize, args: *const TestTypeOfFlags_LiteralFlag) -> usize {
    let mut hash = seed;
    fast_hash_combine_LiteralFlag_ref_Lambda::call(&fast_hash_combine_LiteralFlag_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_6c29(seed: usize, args: *const AssertCondition, args_3: *const AbortReason) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_6c29_Lambda_76_d48f8 =
        cse_fast_hash_combine_6c29_Lambda_76_d48f8 { hash: &raw mut hash, args };
    cse_fast_hash_combine_6c29_Lambda_76_d48f8::call(&raw const t_1);
    cse_fast_hash_combine_6c29_Lambda_76_0a023::call(&cse_fast_hash_combine_6c29_Lambda_76_0a023 {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_149e(
    seed: usize,
    args: *const AssertCondition,
    args_3: *const DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_149e_Lambda_76_9384f =
        cse_fast_hash_combine_149e_Lambda_76_9384f { hash: &raw mut hash, args };
    cse_fast_hash_combine_149e_Lambda_76_9384f::call(&raw const t_1);
    cse_fast_hash_combine_149e_Lambda_76_275a7::call(&cse_fast_hash_combine_149e_Lambda_76_275a7 {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_CheckType_ref_5085(
    seed: usize,
    args: *const CheckType,
    args_3: *const InstanceType,
    args_4: *const InstanceType,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c =
        cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c { hash: &raw mut hash, args };
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 =
        cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2::call(&raw const t_2);
    cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_38edf::call(
        &cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_38edf { hash: &raw mut hash, args: args_4 },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
    seed: usize,
    args: *const CheckType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_CheckType_ref_Lambda_76_845c9::call(&cse_fast_hash_combine_CheckType_ref_Lambda_76_845c9 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_Ieee754Function_ref_usize_Ieee754Function_ref_74_3741e(
    seed: usize,
    args: *const Float64Ieee754Binary_Ieee754Function,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_38c3e::call(
        &cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_38c3e { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Ieee754Function_ref_usize_Ieee754Function_ref_74_f973b(
    seed: usize,
    args: *const Float64Ieee754Unary_Ieee754Function,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_501c0::call(
        &cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_501c0 { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Kind_ref_usize_Kind_ref_74_5078d(
    seed: usize,
    args: *const Float64Round_Kind,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Kind_ref_Lambda_76_84b62::call(&cse_fast_hash_combine_Kind_ref_Lambda_76_84b62 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
    seed: usize,
    args: *const NodeType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_NodeType_ref_Lambda_76_9314a::call(&cse_fast_hash_combine_NodeType_ref_Lambda_76_9314a {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_NumberConversionMode_ref(seed: usize, args: *const NumberConversionMode) -> usize {
    let mut hash = seed;
    fast_hash_combine_NumberConversionMode_ref_Lambda::call(&fast_hash_combine_NumberConversionMode_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_StringEqualInputMode_ref(seed: usize, args: *const StringEqualInputMode) -> usize {
    let mut hash = seed;
    fast_hash_combine_StringEqualInputMode_ref_Lambda::call(&fast_hash_combine_StringEqualInputMode_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_usize_i32_ref_DeoptimizeReason_ref_74_90430(
    seed: usize,
    args: *mut i32,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_29a5d =
        cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_29a5d { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_29a5d::call(&raw const t_1);
    cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_bec63::call(
        &cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_bec63 { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32_ref_MaybeAssignedFlag_ref(
    seed: usize,
    args: *mut i32,
    args_3: *mut MaybeAssignedFlag,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_e4236 =
        cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_e4236 { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_e4236::call(&raw const t_1);
    cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_beeca::call(
        &cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_beeca { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32_ref_MaybeAssignedFlag(
    seed: usize,
    args: *mut i32,
    args_3: *mut MaybeAssignedFlag,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d =
        cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d::call(&raw const t_1);
    cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_c5adb::call(
        &cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_c5adb { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32_ref_NodeType_b938(
    seed: usize,
    args: *mut i32,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalMapRef,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_87d52 =
        cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_87d52 { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_87d52::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a =
        cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a::call(&raw const t_2);
    let t_3: cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d =
        cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d { hash: &raw mut hash, args: args_4 };
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d::call(&raw const t_3);
    let t_4: cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349 =
        cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349 { hash: &raw mut hash, args: args_5 };
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349::call(&raw const t_4);
    let t_5: cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_95a49 =
        cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_95a49 { hash: &raw mut hash, args: args_6 };
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_95a49::call(&raw const t_5);
    cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a67d0::call(
        &cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a67d0 { hash: &raw mut hash, args: args_7 },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32_ref(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    fast_hash_combine_i32_ref_Lambda::call(&fast_hash_combine_i32_ref_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_i32_NodeType_50b8(
    seed: usize,
    args: *mut i32,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalMapRef,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_b21da =
        cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_b21da { hash: &raw mut hash, args };
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_b21da::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5 =
        cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5 { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5::call(&raw const t_2);
    let t_3: cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced =
        cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced { hash: &raw mut hash, args: args_4 };
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced::call(&raw const t_3);
    let t_4: cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720 =
        cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720 { hash: &raw mut hash, args: args_5 };
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720::call(&raw const t_4);
    let t_5: cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_69f17 =
        cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_69f17 { hash: &raw mut hash, args: args_6 };
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_69f17::call(&raw const t_5);
    cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_392d3::call(
        &cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_392d3 { hash: &raw mut hash, args: args_7 },
    );
    hash
}

pub unsafe fn fast_hash_combine_i32(seed: usize, args: *mut i32) -> usize {
    let mut hash = seed;
    fast_hash_combine_i32_Lambda::call(&fast_hash_combine_i32_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_u32_ref_e079(
    seed: usize,
    args: *mut u32,
    args_3: *mut NodeType,
    args_4: *mut PropertyConstness,
    args_5: *mut PropertyKey,
    args_6: *mut IsArrayLength,
    args_7: *mut OptionalMapRef,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_u32_ref_e079_Lambda_76_63299 =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_63299 { hash: &raw mut hash, args };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_63299::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e::call(&raw const t_2);
    let t_3: cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 { hash: &raw mut hash, args: args_4 };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151::call(&raw const t_3);
    let t_4: cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 { hash: &raw mut hash, args: args_5 };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710::call(&raw const t_4);
    let t_5: cse_fast_hash_combine_u32_ref_e079_Lambda_76_154e5 =
        cse_fast_hash_combine_u32_ref_e079_Lambda_76_154e5 { hash: &raw mut hash, args: args_6 };
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_154e5::call(&raw const t_5);
    cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58::call(&cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58 {
        hash: &raw mut hash,
        args: args_7,
    });
    hash
}

pub unsafe fn fast_hash_combine_DeoptimizeReason(seed: usize, args: *mut DeoptimizeReason) -> usize {
    let mut hash = seed;
    fast_hash_combine_DeoptimizeReason_Lambda::call(&fast_hash_combine_DeoptimizeReason_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_ElementsKind_ref(seed: usize, args: *mut ElementsKind) -> usize {
    let mut hash = seed;
    fast_hash_combine_ElementsKind_ref_Lambda::call(&fast_hash_combine_ElementsKind_ref_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_ExternalArrayType_ref_usize_ExternalArrayType_ref_74_c2043(
    seed: usize,
    args: *mut ExternalArrayType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_64fc8::call(
        &cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_64fc8 { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_90975(
    seed: usize,
    args: *mut Float64,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 =
        cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 { hash: &raw mut hash, args };
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11::call(&raw const t_1);
    cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e::call(
        &cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Conversion_ref_usize_Conversion_ref_74_82349(
    seed: usize,
    args: *mut Object_Conversion,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Conversion_ref_Lambda_76_aa447::call(&cse_fast_hash_combine_Conversion_ref_Lambda_76_aa447 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_Conversion(seed: usize, args: *mut Object_Conversion) -> usize {
    let mut hash = seed;
    fast_hash_combine_Conversion_Lambda::call(&fast_hash_combine_Conversion_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_TypedArrayAccessMode(seed: usize, args: *mut TypedArrayAccessMode) -> usize {
    let mut hash = seed;
    fast_hash_combine_TypedArrayAccessMode_Lambda::call(&fast_hash_combine_TypedArrayAccessMode_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef(seed: usize, args: *mut ZoneCompactSet_MapRef) -> usize {
    let mut hash = seed;
    fast_hash_combine_ZoneCompactSet_MapRef_Lambda::call(&fast_hash_combine_ZoneCompactSet_MapRef_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_d764(seed: usize, args: *mut HeapObjectRef, args_3: *mut DeoptimizeReason) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_d764_Lambda_76_d7975 =
        cse_fast_hash_combine_d764_Lambda_76_d7975 { hash: &raw mut hash, args };
    cse_fast_hash_combine_d764_Lambda_76_d7975::call(&raw const t_1);
    cse_fast_hash_combine_d764_Lambda_76_62916::call(&cse_fast_hash_combine_d764_Lambda_76_62916 {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_HeapObjectRef_DeoptimizeReason(
    seed: usize,
    args: *mut HeapObjectRef,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649 =
        cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649 { hash: &raw mut hash, args };
    cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649::call(&raw const t_1);
    cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_cd987::call(
        &cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_cd987 { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_a7df(
    seed: usize,
    args: *mut InternalizedStringRef,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_a7df_Lambda_76_44f5c =
        cse_fast_hash_combine_a7df_Lambda_76_44f5c { hash: &raw mut hash, args };
    cse_fast_hash_combine_a7df_Lambda_76_44f5c::call(&raw const t_1);
    cse_fast_hash_combine_a7df_Lambda_76_0a713::call(&cse_fast_hash_combine_a7df_Lambda_76_0a713 {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_e996(seed: usize, args: *mut JSTypedArrayRef, args_3: *mut ElementsKind) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_e996_Lambda_76_cb73c =
        cse_fast_hash_combine_e996_Lambda_76_cb73c { hash: &raw mut hash, args };
    cse_fast_hash_combine_e996_Lambda_76_cb73c::call(&raw const t_1);
    cse_fast_hash_combine_e996_Lambda_76_5e56f::call(&cse_fast_hash_combine_e996_Lambda_76_5e56f {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_76393(seed: usize, args: *mut NameRef) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_NameRef_ref_Lambda_76_ffa79::call(&cse_fast_hash_combine_NameRef_ref_Lambda_76_ffa79 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_NameRef_087a(
    seed: usize,
    args: *mut NameRef,
    args_3: *mut WeakHomomorphicFixedArrayRef,
    args_4: *mut i32,
    args_5: *mut CheckType,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_NameRef_087a_Lambda_76_135cc =
        cse_fast_hash_combine_NameRef_087a_Lambda_76_135cc { hash: &raw mut hash, args };
    cse_fast_hash_combine_NameRef_087a_Lambda_76_135cc::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_NameRef_087a_Lambda_76_03391 =
        cse_fast_hash_combine_NameRef_087a_Lambda_76_03391 { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_NameRef_087a_Lambda_76_03391::call(&raw const t_2);
    let t_3: cse_fast_hash_combine_NameRef_087a_Lambda_76_8dc4d =
        cse_fast_hash_combine_NameRef_087a_Lambda_76_8dc4d { hash: &raw mut hash, args: args_4 };
    cse_fast_hash_combine_NameRef_087a_Lambda_76_8dc4d::call(&raw const t_3);
    cse_fast_hash_combine_NameRef_087a_Lambda_76_f1feb::call(&cse_fast_hash_combine_NameRef_087a_Lambda_76_f1feb {
        hash: &raw mut hash,
        args: args_5,
    });
    hash
}

pub unsafe fn fast_hash_combine_Register_ref_NodeType_ref(
    seed: usize,
    args: *mut Register,
    args_3: *mut NodeType,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636 =
        cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636 { hash: &raw mut hash, args };
    cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636::call(&raw const t_1);
    cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_77054::call(
        &cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_77054 { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_Register_NodeType(seed: usize, args: *mut Register, args_3: *mut NodeType) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9 =
        cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9 { hash: &raw mut hash, args };
    cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9::call(&raw const t_1);
    cse_fast_hash_combine_Register_NodeType_Lambda_76_c8acf::call(
        &cse_fast_hash_combine_Register_NodeType_Lambda_76_c8acf { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_62d3(seed: usize, args: *mut AssertCondition, args_3: *mut DeoptimizeReason) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_62d3_Lambda_76_de042 =
        cse_fast_hash_combine_62d3_Lambda_76_de042 { hash: &raw mut hash, args };
    cse_fast_hash_combine_62d3_Lambda_76_de042::call(&raw const t_1);
    cse_fast_hash_combine_62d3_Lambda_76_b6383::call(&cse_fast_hash_combine_62d3_Lambda_76_b6383 {
        hash: &raw mut hash,
        args: args_3,
    });
    hash
}

pub unsafe fn fast_hash_combine_AssertCondition_AbortReason(
    seed: usize,
    args: *mut AssertCondition,
    args_3: *mut AbortReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6944b =
        cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6944b { hash: &raw mut hash, args };
    cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6944b::call(&raw const t_1);
    cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6c23d::call(
        &cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6c23d { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_AssertCondition_DeoptimizeReason(
    seed: usize,
    args: *mut AssertCondition,
    args_3: *mut DeoptimizeReason,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_ff641 =
        cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_ff641 { hash: &raw mut hash, args };
    cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_ff641::call(&raw const t_1);
    cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_2cccd::call(
        &cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_2cccd { hash: &raw mut hash, args: args_3 },
    );
    hash
}

pub unsafe fn fast_hash_combine_Mode(
    seed: usize,
    args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
) -> usize {
    let mut hash = seed;
    fast_hash_combine_Mode_Lambda::call(&fast_hash_combine_Mode_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_4f347(
    seed: usize,
    args: *mut CheckType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_CheckType_ref_Lambda_76_c1418::call(&cse_fast_hash_combine_CheckType_ref_Lambda_76_c1418 {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_CheckType_ec26(
    seed: usize,
    args: *mut CheckType,
    args_3: *mut InstanceType,
    args_4: *mut InstanceType,
) -> usize {
    let mut hash = seed;
    let t_1: cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea =
        cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea { hash: &raw mut hash, args };
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea::call(&raw const t_1);
    let t_2: cse_fast_hash_combine_CheckType_ec26_Lambda_76_6aa5a =
        cse_fast_hash_combine_CheckType_ec26_Lambda_76_6aa5a { hash: &raw mut hash, args: args_3 };
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_6aa5a::call(&raw const t_2);
    cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c::call(&cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
        hash: &raw mut hash,
        args: args_4,
    });
    hash
}

pub unsafe fn fast_hash_combine_CheckType(seed: usize, args: *mut CheckType) -> usize {
    let mut hash = seed;
    fast_hash_combine_CheckType_Lambda::call(&fast_hash_combine_CheckType_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn cse_fast_hash_combine_Ieee754Function_usize_Ieee754Function_ref_74_9f646(
    seed: usize,
    args: *mut Float64Ieee754Binary_Ieee754Function,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Ieee754Function_Lambda_76_e8a7a::call(
        &cse_fast_hash_combine_Ieee754Function_Lambda_76_e8a7a { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Ieee754Function_usize_Ieee754Function_ref_74_d1fb0(
    seed: usize,
    args: *mut Float64Ieee754Unary_Ieee754Function,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Ieee754Function_Lambda_76_1a9a7::call(
        &cse_fast_hash_combine_Ieee754Function_Lambda_76_1a9a7 { hash: &raw mut hash, args },
    );
    hash
}

pub unsafe fn cse_fast_hash_combine_Kind_ref_usize_Kind_ref_74_61352(
    seed: usize,
    args: *mut Float64Round_Kind,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_Kind_ref_Lambda_76_5ceca::call(&cse_fast_hash_combine_Kind_ref_Lambda_76_5ceca {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_Kind(seed: usize, args: *mut Float64Round_Kind) -> usize {
    let mut hash = seed;
    fast_hash_combine_Kind_Lambda::call(&fast_hash_combine_Kind_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_LoadType_ref(seed: usize, args: *mut LoadType) -> usize {
    let mut hash = seed;
    fast_hash_combine_LoadType_ref_Lambda::call(&fast_hash_combine_LoadType_ref_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_LoadType(seed: usize, args: *mut LoadType) -> usize {
    let mut hash = seed;
    fast_hash_combine_LoadType_Lambda::call(&fast_hash_combine_LoadType_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_b9fb6(
    seed: usize,
    args: *mut NodeType,
) -> usize {
    let mut hash = seed;
    cse_fast_hash_combine_NodeType_ref_Lambda_76_dfe8e::call(&cse_fast_hash_combine_NodeType_ref_Lambda_76_dfe8e {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_NodeType(seed: usize, args: *mut NodeType) -> usize {
    let mut hash = seed;
    fast_hash_combine_NodeType_Lambda::call(&fast_hash_combine_NodeType_Lambda { hash: &raw mut hash, args });
    hash
}

pub unsafe fn fast_hash_combine_NumberConversionMode(seed: usize, args: *mut NumberConversionMode) -> usize {
    let mut hash = seed;
    fast_hash_combine_NumberConversionMode_Lambda::call(&fast_hash_combine_NumberConversionMode_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

pub unsafe fn fast_hash_combine_StringEqualInputMode(seed: usize, args: *mut StringEqualInputMode) -> usize {
    let mut hash = seed;
    fast_hash_combine_StringEqualInputMode_Lambda::call(&fast_hash_combine_StringEqualInputMode_Lambda {
        hash: &raw mut hash,
        args,
    });
    hash
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_391e_Lambda_76_6063d {
    pub hash: *mut usize,
    pub args: *const HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_NumberConversionMode_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const NumberConversionMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_StringEqualInputMode_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const StringEqualInputMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_6bb6_Lambda_76_23a67 {
    pub hash: *mut usize,
    pub args: *const InternalizedStringRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e {
    pub hash: *mut usize,
    pub args: *const Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Operation_ref_Lambda_76_2a495 {
    pub hash: *mut usize,
    pub args: *const Operation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_6c29_Lambda_76_d48f8 {
    pub hash: *mut usize,
    pub args: *const AssertCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_149e_Lambda_76_9384f {
    pub hash: *mut usize,
    pub args: *const AssertCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c {
    pub hash: *mut usize,
    pub args: *const CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ref_Lambda_76_845c9 {
    pub hash: *mut usize,
    pub args: *const CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_38c3e {
    pub hash: *mut usize,
    pub args: *const Float64Ieee754Binary_Ieee754Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_ref_Lambda_76_8bd5e {
    pub hash: *mut usize,
    pub args: *const NameRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1 {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_6bb6_Lambda_76_abeaa {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_DeoptimizeReason_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_149e_Lambda_76_275a7 {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_391e_Lambda_76_773ca {
    pub hash: *mut usize,
    pub args: *const DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_LiteralFlag_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const TestTypeOfFlags_LiteralFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 {
    pub hash: *mut usize,
    pub args: *const InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_38edf {
    pub hash: *mut usize,
    pub args: *const InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Kind_ref_Lambda_76_84b62 {
    pub hash: *mut usize,
    pub args: *const Float64Round_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NodeType_ref_Lambda_76_9314a {
    pub hash: *mut usize,
    pub args: *const NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Conversion_ref_Lambda_76_2bf52 {
    pub hash: *mut usize,
    pub args: *const Object_Conversion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_3d584 {
    pub hash: *mut usize,
    pub args: *const ExternalArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const ZoneCompactSet_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_501c0 {
    pub hash: *mut usize,
    pub args: *const Float64Ieee754Unary_Ieee754Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_6c29_Lambda_76_0a023 {
    pub hash: *mut usize,
    pub args: *const AbortReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_bool_ref_Lambda {
    pub hash: *mut usize,
    pub args: *const bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_daeb5 {
    pub hash: *mut usize,
    pub args: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_d764_Lambda_76_d7975 {
    pub hash: *mut usize,
    pub args: *mut HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649 {
    pub hash: *mut usize,
    pub args: *mut HeapObjectRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_NumberConversionMode_Lambda {
    pub hash: *mut usize,
    pub args: *mut NumberConversionMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_StringEqualInputMode_Lambda {
    pub hash: *mut usize,
    pub args: *mut StringEqualInputMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_TypedArrayAccessMode_Lambda {
    pub hash: *mut usize,
    pub args: *mut TypedArrayAccessMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_a7df_Lambda_76_44f5c {
    pub hash: *mut usize,
    pub args: *mut InternalizedStringRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 {
    pub hash: *mut usize,
    pub args: *mut Float64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Operation_ref_Lambda_76_40457 {
    pub hash: *mut usize,
    pub args: *mut Operation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_Operation_Lambda {
    pub hash: *mut usize,
    pub args: *mut Operation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_62d3_Lambda_76_de042 {
    pub hash: *mut usize,
    pub args: *mut AssertCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6944b {
    pub hash: *mut usize,
    pub args: *mut AssertCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_ff641 {
    pub hash: *mut usize,
    pub args: *mut AssertCondition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ref_Lambda_76_c1418 {
    pub hash: *mut usize,
    pub args: *mut CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_087a_Lambda_76_f1feb {
    pub hash: *mut usize,
    pub args: *mut CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_CheckType_Lambda {
    pub hash: *mut usize,
    pub args: *mut CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea {
    pub hash: *mut usize,
    pub args: *mut CheckType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Ieee754Function_Lambda_76_e8a7a {
    pub hash: *mut usize,
    pub args: *mut Float64Ieee754Binary_Ieee754Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced {
    pub hash: *mut usize,
    pub args: *mut PropertyConstness,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d {
    pub hash: *mut usize,
    pub args: *mut PropertyConstness,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 {
    pub hash: *mut usize,
    pub args: *mut PropertyConstness,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_ref_Lambda_76_ffa79 {
    pub hash: *mut usize,
    pub args: *mut NameRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_087a_Lambda_76_135cc {
    pub hash: *mut usize,
    pub args: *mut NameRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_cd987 {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_bec63 {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_62d3_Lambda_76_b6383 {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_DeoptimizeReason_Lambda {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_2cccd {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_a7df_Lambda_76_0a713 {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_d764_Lambda_76_62916 {
    pub hash: *mut usize,
    pub args: *mut DeoptimizeReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_e996_Lambda_76_cb73c {
    pub hash: *mut usize,
    pub args: *mut JSTypedArrayRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_ElementsKind_ref_Lambda {
    pub hash: *mut usize,
    pub args: *mut ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_e996_Lambda_76_5e56f {
    pub hash: *mut usize,
    pub args: *mut ElementsKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
    pub hash: *mut usize,
    pub args: *mut InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_CheckType_ec26_Lambda_76_6aa5a {
    pub hash: *mut usize,
    pub args: *mut InstanceType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Kind_ref_Lambda_76_5ceca {
    pub hash: *mut usize,
    pub args: *mut Float64Round_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_Kind_Lambda {
    pub hash: *mut usize,
    pub args: *mut Float64Round_Kind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_NodeType_Lambda {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_77054 {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5 {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NodeType_ref_Lambda_76_dfe8e {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Register_NodeType_Lambda_76_c8acf {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e {
    pub hash: *mut usize,
    pub args: *mut NodeType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_Conversion_Lambda {
    pub hash: *mut usize,
    pub args: *mut Object_Conversion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Conversion_ref_Lambda_76_aa447 {
    pub hash: *mut usize,
    pub args: *mut Object_Conversion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_64fc8 {
    pub hash: *mut usize,
    pub args: *mut ExternalArrayType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_ZoneCompactSet_MapRef_Lambda {
    pub hash: *mut usize,
    pub args: *mut ZoneCompactSet_MapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58 {
    pub hash: *mut usize,
    pub args: *mut OptionalMapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_392d3 {
    pub hash: *mut usize,
    pub args: *mut OptionalMapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a67d0 {
    pub hash: *mut usize,
    pub args: *mut OptionalMapRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636 {
    pub hash: *mut usize,
    pub args: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9 {
    pub hash: *mut usize,
    pub args: *mut Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_Mode_Lambda {
    pub hash: *mut usize,
    pub args: *mut BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_Ieee754Function_Lambda_76_1a9a7 {
    pub hash: *mut usize,
    pub args: *mut Float64Ieee754Unary_Ieee754Function,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_087a_Lambda_76_03391 {
    pub hash: *mut usize,
    pub args: *mut WeakHomomorphicFixedArrayRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_LoadType_ref_Lambda {
    pub hash: *mut usize,
    pub args: *mut LoadType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_LoadType_Lambda {
    pub hash: *mut usize,
    pub args: *mut LoadType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349 {
    pub hash: *mut usize,
    pub args: *mut PropertyKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 {
    pub hash: *mut usize,
    pub args: *mut PropertyKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720 {
    pub hash: *mut usize,
    pub args: *mut PropertyKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6c23d {
    pub hash: *mut usize,
    pub args: *mut AbortReason,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_beeca {
    pub hash: *mut usize,
    pub args: *mut MaybeAssignedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_c5adb {
    pub hash: *mut usize,
    pub args: *mut MaybeAssignedFlag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_69f17 {
    pub hash: *mut usize,
    pub args: *mut IsArrayLength,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_154e5 {
    pub hash: *mut usize,
    pub args: *mut IsArrayLength,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_95a49 {
    pub hash: *mut usize,
    pub args: *mut IsArrayLength,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_bool_Lambda {
    pub hash: *mut usize,
    pub args: *mut bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_87d52 {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_e4236 {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_b21da {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_i32_Lambda {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_29a5d {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_combine_i32_ref_Lambda {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_NameRef_087a_Lambda_76_8dc4d {
    pub hash: *mut usize,
    pub args: *mut i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cse_fast_hash_combine_u32_ref_e079_Lambda_76_63299 {
    pub hash: *mut usize,
    pub args: *mut u32,
}

impl fast_hash_combine_Operation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Operation(*(*this).args));
    }
}

impl cse_fast_hash_combine_Operation_ref_Lambda_76_40457 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Operation(*(*this).args));
    }
}

impl fast_hash_combine_bool_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_bool(*(*this).args));
    }
}

impl cse_fast_hash_combine_Operation_ref_Lambda_76_2a495 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Operation(*(*this).args));
    }
}

impl fast_hash_combine_bool_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_bool(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_daeb5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_d666d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl fast_hash_combine_DeoptimizeReason_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_3d584 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_ExternalArrayType(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_8d7b1 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_f5e5e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Float64(*(*this).args));
    }
}

impl cse_fast_hash_combine_Conversion_ref_Lambda_76_2bf52 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Conversion(*(*this).args));
    }
}

impl fast_hash_combine_ZoneCompactSet_MapRef_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MapRef((*this).args));
    }
}

impl cse_fast_hash_combine_391e_Lambda_76_6063d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_HeapObjectRef((*this).args));
    }
}

impl cse_fast_hash_combine_391e_Lambda_76_773ca {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_6bb6_Lambda_76_abeaa {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_6bb6_Lambda_76_23a67 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InternalizedStringRef((*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_ref_Lambda_76_8bd5e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NameRef((*this).args));
    }
}

impl fast_hash_combine_LiteralFlag_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_LiteralFlag(*(*this).args));
    }
}

impl cse_fast_hash_combine_6c29_Lambda_76_0a023 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AbortReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_6c29_Lambda_76_d48f8 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AssertCondition(*(*this).args));
    }
}

impl cse_fast_hash_combine_149e_Lambda_76_275a7 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_149e_Lambda_76_9384f {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AssertCondition(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_Lambda_76_845c9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_1d4d2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_17f1c {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_5085_Lambda_76_38edf {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_38c3e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(
            *(*this).hash,
            cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_089f2(*(*this).args),
        );
    }
}

impl cse_fast_hash_combine_Ieee754Function_ref_Lambda_76_501c0 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(
            *(*this).hash,
            cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_f8a9b(*(*this).args),
        );
    }
}

impl cse_fast_hash_combine_Kind_ref_Lambda_76_84b62 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Kind(*(*this).args));
    }
}

impl cse_fast_hash_combine_NodeType_ref_Lambda_76_9314a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl fast_hash_combine_NumberConversionMode_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NumberConversionMode(*(*this).args));
    }
}

impl fast_hash_combine_StringEqualInputMode_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_StringEqualInputMode(*(*this).args));
    }
}

impl fast_hash_combine_i32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_63ced {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyConstness(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_42ad5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_69f17 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_IsArrayLength(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_b21da {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_392d3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_OptionalMapRef(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_NodeType_50b8_Lambda_76_03720 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyKey_ref(*(*this).args));
    }
}

impl fast_hash_combine_i32_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_bec63 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_Lambda_76_29a5d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_e872d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_Lambda_76_c5adb {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MaybeAssignedFlag(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_beeca {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MaybeAssignedFlag(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_MaybeAssignedFlag_ref_Lambda_76_e4236 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a3349 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyKey_ref(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_87d52 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7e79d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyConstness(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_95a49 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_IsArrayLength(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_7a38a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl cse_fast_hash_combine_i32_ref_NodeType_b938_Lambda_76_a67d0 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_OptionalMapRef(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_c7d58 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_OptionalMapRef(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_77151 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyConstness(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_154e5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_IsArrayLength(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_63299 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_u32(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_12710 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_PropertyKey_ref(*(*this).args));
    }
}

impl cse_fast_hash_combine_u32_ref_e079_Lambda_76_d583e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl fast_hash_combine_DeoptimizeReason_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl fast_hash_combine_ElementsKind_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_ElementsKind(*(*this).args));
    }
}

impl cse_fast_hash_combine_ExternalArrayType_ref_Lambda_76_64fc8 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_ExternalArrayType(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_fb24e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_Lambda_76_35c11 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Float64(*(*this).args));
    }
}

impl fast_hash_combine_Conversion_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Conversion(*(*this).args));
    }
}

impl cse_fast_hash_combine_Conversion_ref_Lambda_76_aa447 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Conversion(*(*this).args));
    }
}

impl fast_hash_combine_TypedArrayAccessMode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_TypedArrayAccessMode(*(*this).args));
    }
}

impl fast_hash_combine_ZoneCompactSet_MapRef_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_MapRef((*this).args));
    }
}

impl cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_cd987 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_HeapObjectRef_DeoptimizeReason_Lambda_76_e4649 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_HeapObjectRef((*this).args));
    }
}

impl cse_fast_hash_combine_d764_Lambda_76_d7975 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_HeapObjectRef((*this).args));
    }
}

impl cse_fast_hash_combine_d764_Lambda_76_62916 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_a7df_Lambda_76_44f5c {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InternalizedStringRef((*this).args));
    }
}

impl cse_fast_hash_combine_a7df_Lambda_76_0a713 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_e996_Lambda_76_cb73c {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_JSTypedArrayRef((*this).args));
    }
}

impl cse_fast_hash_combine_e996_Lambda_76_5e56f {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_ElementsKind(*(*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_087a_Lambda_76_03391 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash =
            fast_hash_combine_usize(*(*this).hash, gvn_hash_value_WeakHomomorphicFixedArrayRef((*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_087a_Lambda_76_f1feb {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_087a_Lambda_76_8dc4d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_i32(*(*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_087a_Lambda_76_135cc {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NameRef((*this).args));
    }
}

impl cse_fast_hash_combine_NameRef_ref_Lambda_76_ffa79 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NameRef((*this).args));
    }
}

impl cse_fast_hash_combine_Register_NodeType_Lambda_76_d37f9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Register_ref(*(*this).args));
    }
}

impl cse_fast_hash_combine_Register_NodeType_Lambda_76_c8acf {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_20636 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Register_ref(*(*this).args));
    }
}

impl cse_fast_hash_combine_Register_ref_NodeType_ref_Lambda_76_77054 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6c23d {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AbortReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_AssertCondition_AbortReason_Lambda_76_6944b {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AssertCondition(*(*this).args));
    }
}

impl cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_ff641 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AssertCondition(*(*this).args));
    }
}

impl cse_fast_hash_combine_AssertCondition_DeoptimizeReason_Lambda_76_2cccd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl cse_fast_hash_combine_62d3_Lambda_76_de042 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_AssertCondition(*(*this).args));
    }
}

impl cse_fast_hash_combine_62d3_Lambda_76_b6383 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_DeoptimizeReason(*(*this).args));
    }
}

impl fast_hash_combine_Mode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Mode(*(*this).args));
    }
}

impl fast_hash_combine_CheckType_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ec26_Lambda_76_9158c {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ec26_Lambda_76_9e6ea {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ec26_Lambda_76_6aa5a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_InstanceType(*(*this).args));
    }
}

impl cse_fast_hash_combine_CheckType_ref_Lambda_76_c1418 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_CheckType(*(*this).args));
    }
}

impl cse_fast_hash_combine_Ieee754Function_Lambda_76_e8a7a {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(
            *(*this).hash,
            cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_089f2(*(*this).args),
        );
    }
}

impl cse_fast_hash_combine_Ieee754Function_Lambda_76_1a9a7 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(
            *(*this).hash,
            cse_gvn_hash_value_Ieee754Function_Ieee754Function_ref_27_f8a9b(*(*this).args),
        );
    }
}

impl fast_hash_combine_Kind_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Kind(*(*this).args));
    }
}

impl cse_fast_hash_combine_Kind_ref_Lambda_76_5ceca {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_Kind(*(*this).args));
    }
}

impl fast_hash_combine_LoadType_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_LoadType(*(*this).args));
    }
}

impl fast_hash_combine_LoadType_ref_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_LoadType(*(*this).args));
    }
}

impl fast_hash_combine_NodeType_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl cse_fast_hash_combine_NodeType_ref_Lambda_76_dfe8e {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NodeType(*(*this).args));
    }
}

impl fast_hash_combine_NumberConversionMode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_NumberConversionMode(*(*this).args));
    }
}

impl fast_hash_combine_StringEqualInputMode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, gvn_hash_value_StringEqualInputMode(*(*this).args));
    }
}

pub unsafe fn fast_hash_combine_0(seed: usize, inputs: *mut array_ValueNode_ptr_0) -> usize {
    let mut hash = seed;
    for inp in rt::each(array_ValueNode_ptr_0::begin(inputs).__i_, array_ValueNode_ptr_0::end(inputs).__i_) {
        hash = fast_hash_combine_usize(hash, hash_value_ValueNode(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_1(seed: usize, inputs: *mut array_ValueNode_ptr_1) -> usize {
    let mut hash = seed;
    for inp in rt::each(array_ValueNode_ptr_1::begin(inputs).__i_, array_ValueNode_ptr_1::end(inputs).__i_) {
        hash = fast_hash_combine_usize(hash, hash_value_ValueNode(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_2(seed: usize, inputs: *mut array_ValueNode_ptr_2) -> usize {
    let mut hash = seed;
    for inp in rt::each(array_ValueNode_ptr_2::begin(inputs).__i_, array_ValueNode_ptr_2::end(inputs).__i_) {
        hash = fast_hash_combine_usize(hash, hash_value_ValueNode(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_3(seed: usize, inputs: *mut array_ValueNode_ptr_3) -> usize {
    let mut hash = seed;
    for inp in rt::each(array_ValueNode_ptr_3::begin(inputs).__i_, array_ValueNode_ptr_3::end(inputs).__i_) {
        hash = fast_hash_combine_usize(hash, hash_value_ValueNode(*inp));
    }
    hash
}

pub unsafe fn fast_hash_combine_4(seed: usize, inputs: *mut array_ValueNode_ptr_4) -> usize {
    let mut hash = seed;
    for inp in rt::each(array_ValueNode_ptr_4::begin(inputs).__i_, array_ValueNode_ptr_4::end(inputs).__i_) {
        hash = fast_hash_combine_usize(hash, hash_value_ValueNode(*inp));
    }
    hash
}

// Canonicalizes the input order of a commutative node so that `a op b` and
// `b op a` hash and compare equal. A no-op for non-commutative nodes.
pub unsafe fn CanonicalizeCommutative_Float64Add(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Float64Max(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Float64Min(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Float64Multiply(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Float64SpeculateSafeAdd(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32Add(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32AddWithOverflow(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32BitwiseAnd(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32BitwiseOr(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32BitwiseXor(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32Multiply(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32MultiplyOverflownBits(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_Int32MultiplyWithOverflow(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_StringEqual(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_TaggedEqual(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

pub unsafe fn CanonicalizeCommutative_TaggedNotEqual(inputs: *mut array_ValueNode_ptr_2) {
    if (IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 0)).base.base))
        || *array_ValueNode_ptr_2::op_index(inputs, 0) > *array_ValueNode_ptr_2::op_index(inputs, 1))
        && !IsConstantNode(NodeBase::opcode(&raw const (**array_ValueNode_ptr_2::op_index(inputs, 1)).base.base))
    {
        swap_ValueNode_ptr(array_ValueNode_ptr_2::op_index(inputs, 0), array_ValueNode_ptr_2::op_index(inputs, 1));
    }
}

// Hashes an already-constructed node the same way
// MaglevReducer::AddNewNodeOrGetEquivalent hashes the same node at emission
// time. `inputs` must already be canonicalized (see CanonicalizeCommutative).
pub unsafe fn HashNode_AssertEscapeAnalysisElided(
    node: *const AssertEscapeAnalysisElided,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c9d1c(
            &mut HashNode_AssertEscapeAnalysisElided_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertInt32(node: *const AssertInt32, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        apply_Lambda_67ac(&mut HashNode_AssertInt32_Lambda { _empty: 0 }, &mut AssertInt32::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertPeeled(node: *const AssertPeeled, inputs: *mut array_ValueNode_ptr_0) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_dcf36(
            &mut HashNode_AssertPeeled_Lambda { _empty: 0 },
            &mut AssertPeeled::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertRangeFloat64(node: *const AssertRangeFloat64, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_d7fcd(
            &mut HashNode_AssertRangeFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_AssertRangeInt32(node: *const AssertRangeInt32, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6e72a(
            &mut HashNode_AssertRangeInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BigIntBinaryOperation(
    node: *const BigIntBinaryOperation,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_5afd2(
            &mut HashNode_BigIntBinaryOperation_Lambda { _empty: 0 },
            &mut BigIntBinaryOperation::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BigIntCompare(node: *const BigIntCompare, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_e256e(
            &mut HashNode_BigIntCompare_Lambda { _empty: 0 },
            &mut BigIntCompare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BigIntNegate(node: *const BigIntNegate, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b38b1(
            &mut HashNode_BigIntNegate_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_BuiltinStringFromCharCode(
    node: *const BuiltinStringFromCharCode,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e0bcf(
            &mut HashNode_BuiltinStringFromCharCode_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeFloat64ToHoleyFloat64(
    node: *const ChangeFloat64ToHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7104b(
            &mut HashNode_ChangeFloat64ToHoleyFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeInt32ToFloat64(
    node: *const ChangeInt32ToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6238f(
            &mut HashNode_ChangeInt32ToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeInt32ToHoleyFloat64(
    node: *const ChangeInt32ToHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_04007(
            &mut HashNode_ChangeInt32ToHoleyFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeIntPtrToFloat64(
    node: *const ChangeIntPtrToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_30064(
            &mut HashNode_ChangeIntPtrToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeUint32ToFloat64(
    node: *const ChangeUint32ToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9efa0(
            &mut HashNode_ChangeUint32ToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ChangeUint32ToHoleyFloat64(
    node: *const ChangeUint32ToHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ea13c(
            &mut HashNode_ChangeUint32ToHoleyFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckConstructResult(
    node: *const CheckConstructResult,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_302a4(
            &mut HashNode_CheckConstructResult_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckDerivedConstructResult(
    node: *const CheckDerivedConstructResult,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b9be2(
            &mut HashNode_CheckDerivedConstructResult_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckDetectableCallable(
    node: *const CheckDetectableCallable,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_9374b(
            &mut HashNode_CheckDetectableCallable_Lambda { _empty: 0 },
            &mut CheckDetectableCallable::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckDynamicValue(node: *const CheckDynamicValue, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_DeoptimizeReason_Lambda_ref_tuple_DeoptimizeReason_ref_1370_be97b(
            &mut HashNode_CheckDynamicValue_Lambda { _empty: 0 },
            &mut CheckDynamicValue::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckFloat64IsSmi(node: *const CheckFloat64IsSmi, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6582f(
            &mut HashNode_CheckFloat64IsSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckFloat64SameValue(
    node: *const CheckFloat64SameValue,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_a81a(
            &mut HashNode_CheckFloat64SameValue_Lambda { _empty: 0 },
            &mut CheckFloat64SameValue::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckHeapObject(node: *const CheckHeapObject, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_62cf4(
            &mut HashNode_CheckHeapObject_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckHoleyFloat64IsSmi(
    node: *const CheckHoleyFloat64IsSmi,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_edce5(
            &mut HashNode_CheckHoleyFloat64IsSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_4151(
    node: *const CheckHoleyFloat64NotHoleOrUndefined,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_2090f(
            &mut HashNode_4151_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckInstanceType(node: *const CheckInstanceType, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_9133(&mut HashNode_CheckInstanceType_Lambda { _empty: 0 }, &mut CheckInstanceType::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckInt32Condition(
    node: *const CheckInt32Condition,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        apply_Lambda_a79d(
            &mut HashNode_CheckInt32Condition_Lambda { _empty: 0 },
            &mut CheckInt32Condition::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckInt32IsSmi(node: *const CheckInt32IsSmi, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e38a2(
            &mut HashNode_CheckInt32IsSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckIntPtrIsSmi(node: *const CheckIntPtrIsSmi, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_46598(
            &mut HashNode_CheckIntPtrIsSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckJSDataViewBounds(
    node: *const CheckJSDataViewBounds,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_ExternalArrayType_Lambda_ref_tuple_ExternalArrayType_ref_1370_c58f9(
            &mut HashNode_CheckJSDataViewBounds_Lambda { _empty: 0 },
            &mut CheckJSDataViewBounds::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckJSReceiverOrNullOrUndefined(
    node: *const CheckJSReceiverOrNullOrUndefined,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_81bfa(
            &mut HashNode_CheckJSReceiverOrNullOrUndefined_Lambda { _empty: 0 },
            &mut CheckJSReceiverOrNullOrUndefined::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckNotHole(node: *const CheckNotHole, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_72c5f(
            &mut HashNode_CheckNotHole_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckNotUndefined(node: *const CheckNotUndefined, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e2c8a(
            &mut HashNode_CheckNotUndefined_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckNumber(node: *const CheckNumber, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Conversion_Lambda_ref_tuple_Conversion_ref_1370_06772(
            &mut HashNode_CheckNumber_Lambda { _empty: 0 },
            &mut CheckNumber::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckSmi(node: *const CheckSmi, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6e4e8(
            &mut HashNode_CheckSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckString(node: *const CheckString, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_5a10b(
            &mut HashNode_CheckString_Lambda { _empty: 0 },
            &mut CheckString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckStringOrOddball(
    node: *const CheckStringOrOddball,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_49f01(
            &mut HashNode_CheckStringOrOddball_Lambda { _empty: 0 },
            &mut CheckStringOrOddball::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckStringOrStringWrapper(
    node: *const CheckStringOrStringWrapper,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_23872(
            &mut HashNode_CheckStringOrStringWrapper_Lambda { _empty: 0 },
            &mut CheckStringOrStringWrapper::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckSymbol(node: *const CheckSymbol, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_651da(
            &mut HashNode_CheckSymbol_Lambda { _empty: 0 },
            &mut CheckSymbol::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckTypedArrayBounds(
    node: *const CheckTypedArrayBounds,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_270f2(
            &mut HashNode_CheckTypedArrayBounds_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckUint32IsSmi(node: *const CheckUint32IsSmi, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0cd9d(
            &mut HashNode_CheckUint32IsSmi_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValue(node: *const CheckValue, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_5cd7(&mut HashNode_CheckValue_Lambda { _empty: 0 }, &mut CheckValue::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValueEqualsInt32(
    node: *const CheckValueEqualsInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_9b75(
            &mut HashNode_CheckValueEqualsInt32_Lambda { _empty: 0 },
            &mut CheckValueEqualsInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckValueEqualsString(
    node: *const CheckValueEqualsString,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_7d86(
            &mut HashNode_CheckValueEqualsString_Lambda { _empty: 0 },
            &mut CheckValueEqualsString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedFloat64ToInt32(
    node: *const CheckedFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f533f(
            &mut HashNode_CheckedFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedFloat64ToSmiSizedInt32(
    node: *const CheckedFloat64ToSmiSizedInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_be4fb(
            &mut HashNode_CheckedFloat64ToSmiSizedInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedFloat64ToUint32(
    node: *const CheckedFloat64ToUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b6aab(
            &mut HashNode_CheckedFloat64ToUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedHoleyFloat64ToFloat64(
    node: *const CheckedHoleyFloat64ToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_44ad1(
            &mut HashNode_CheckedHoleyFloat64ToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedHoleyFloat64ToInt32(
    node: *const CheckedHoleyFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_5fbc6(
            &mut HashNode_CheckedHoleyFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ec75(
    node: *const CheckedHoleyFloat64ToSmiSizedInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8fa6d(
            &mut HashNode_ec75_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedHoleyFloat64ToUint32(
    node: *const CheckedHoleyFloat64ToUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6d97b(
            &mut HashNode_CheckedHoleyFloat64ToUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedInt32ToUint32(
    node: *const CheckedInt32ToUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_02058(
            &mut HashNode_CheckedInt32ToUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedIntPtrToInt32(
    node: *const CheckedIntPtrToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_49d4e(
            &mut HashNode_CheckedIntPtrToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedIntPtrToUint32(
    node: *const CheckedIntPtrToUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_95af1(
            &mut HashNode_CheckedIntPtrToUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedInternalizedString(
    node: *const CheckedInternalizedString,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_a10dd(
            &mut HashNode_CheckedInternalizedString_Lambda { _empty: 0 },
            &mut CheckedInternalizedString::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedNumberOrOddballToFloat64(
    node: *const CheckedNumberOrOddballToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_6044c(
            &mut HashNode_CheckedNumberOrOddballToFloat64_Lambda { _empty: 0 },
            &mut CheckedNumberOrOddballToFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_a6e5(
    node: *const CheckedNumberOrOddballToHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_88e98(
            &mut HashNode_a6e5_Lambda { _empty: 0 },
            &mut CheckedNumberOrOddballToHoleyFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_038f(
    node: *const CheckedNumberOrOddballToUint8Clamped,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3d84c(
            &mut HashNode_038f_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedNumberToFloat64(
    node: *const CheckedNumberToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_61fbe(
            &mut HashNode_CheckedNumberToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedNumberToInt32(
    node: *const CheckedNumberToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_102fc(
            &mut HashNode_CheckedNumberToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedObjectToIndex(
    node: *const CheckedObjectToIndex,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_bb207(
            &mut HashNode_CheckedObjectToIndex_Lambda { _empty: 0 },
            &mut CheckedObjectToIndex::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiDecrement(
    node: *const CheckedSmiDecrement,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f2637(
            &mut HashNode_CheckedSmiDecrement_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiIncrement(
    node: *const CheckedSmiIncrement,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9cad0(
            &mut HashNode_CheckedSmiIncrement_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiSizedInt32(
    node: *const CheckedSmiSizedInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f83e2(
            &mut HashNode_CheckedSmiSizedInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiTagFloat64(
    node: *const CheckedSmiTagFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_61849(
            &mut HashNode_CheckedSmiTagFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiTagHoleyFloat64(
    node: *const CheckedSmiTagHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_51c21(
            &mut HashNode_CheckedSmiTagHoleyFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiTagInt32(node: *const CheckedSmiTagInt32, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0b034(
            &mut HashNode_CheckedSmiTagInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiTagIntPtr(
    node: *const CheckedSmiTagIntPtr,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_2864d(
            &mut HashNode_CheckedSmiTagIntPtr_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiTagUint32(
    node: *const CheckedSmiTagUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_037b4(
            &mut HashNode_CheckedSmiTagUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedSmiUntag(node: *const CheckedSmiUntag, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_bed89(
            &mut HashNode_CheckedSmiUntag_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_CheckedUint32ToInt32(
    node: *const CheckedUint32ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3633c(
            &mut HashNode_CheckedUint32ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ConsStringMap(node: *const ConsStringMap, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8fedb(
            &mut HashNode_ConsStringMap_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ConstantGapMove(node: *const ConstantGapMove, inputs: *mut array_ValueNode_ptr_0) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_78845(
            &mut HashNode_ConstantGapMove_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ConvertHoleToUndefined(
    node: *const ConvertHoleToUndefined,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ad80e(
            &mut HashNode_ConvertHoleToUndefined_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Dead(node: *const Dead, inputs: *mut array_ValueNode_ptr_0) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_d9969(
            &mut HashNode_Dead_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Abs(node: *const Float64Abs, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_77737(
            &mut HashNode_Float64Abs_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Add(node: *const Float64Add, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c0e97(
            &mut HashNode_Float64Add_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Compare(node: *const Float64Compare, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_01965(
            &mut HashNode_Float64Compare_Lambda { _empty: 0 },
            &mut Float64Compare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64CountLeadingZeros(
    node: *const Float64CountLeadingZeros,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0a821(
            &mut HashNode_Float64CountLeadingZeros_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Divide(node: *const Float64Divide, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b6f53(
            &mut HashNode_Float64Divide_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Exponentiate(
    node: *const Float64Exponentiate,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3bb06(
            &mut HashNode_Float64Exponentiate_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Ieee754Binary(
    node: *const Float64Ieee754Binary,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_f730c(
            &mut HashNode_Float64Ieee754Binary_Lambda { _empty: 0 },
            &mut Float64Ieee754Binary::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Ieee754Unary(
    node: *const Float64Ieee754Unary,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Ieee754Function_Lambda_ref_tuple_Ieee754Function_ref_1370_25ac3(
            &mut HashNode_Float64Ieee754Unary_Lambda { _empty: 0 },
            &mut Float64Ieee754Unary::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Max(node: *const Float64Max, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_0792c(
            &mut HashNode_Float64Max_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Min(node: *const Float64Min, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_763c3(
            &mut HashNode_Float64Min_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Modulus(node: *const Float64Modulus, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_53cda(
            &mut HashNode_Float64Modulus_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Multiply(node: *const Float64Multiply, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9e2af(
            &mut HashNode_Float64Multiply_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Negate(node: *const Float64Negate, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_74ad6(
            &mut HashNode_Float64Negate_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Round(node: *const Float64Round, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Kind_Lambda_ref_tuple_Kind_ref_1370_f8c93(
            &mut HashNode_Float64Round_Lambda { _empty: 0 },
            &mut Float64Round::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64RoundToFloat32(
    node: *const Float64RoundToFloat32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_20ba5(
            &mut HashNode_Float64RoundToFloat32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64SameValue(node: *const Float64SameValue, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_536f3(
            &mut HashNode_Float64SameValue_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64SpeculateSafeAdd(
    node: *const Float64SpeculateSafeAdd,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c141b(
            &mut HashNode_Float64SpeculateSafeAdd_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Sqrt(node: *const Float64Sqrt, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_46b07(
            &mut HashNode_Float64Sqrt_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64Subtract(node: *const Float64Subtract, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_44200(
            &mut HashNode_Float64Subtract_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToBoolean(node: *const Float64ToBoolean, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_927c3(
            &mut HashNode_Float64ToBoolean_Lambda { _empty: 0 },
            &mut Float64ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToSilencedFloat64(
    node: *const Float64ToSilencedFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9fb6c(
            &mut HashNode_Float64ToSilencedFloat64_Lambda { _empty: 0 },
            Float64ToSilencedFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToString(node: *const Float64ToString, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_329ae(
            &mut HashNode_Float64ToString_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToTagged(node: *const Float64ToTagged, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_2c3c(&mut HashNode_Float64ToTagged_Lambda { _empty: 0 }, &mut Float64ToTagged::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Float64ToUint8Clamped(
    node: *const Float64ToUint8Clamped,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_cabda(
            &mut HashNode_Float64ToUint8Clamped_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_GapMove(node: *const GapMove, inputs: *mut array_ValueNode_ptr_0) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7fe24(
            &mut HashNode_GapMove_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_HoleyFloat64IsUndefinedOrHole(
    node: *const HoleyFloat64IsUndefinedOrHole,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e78ec(
            &mut HashNode_HoleyFloat64IsUndefinedOrHole_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_HoleyFloat64ToTagged(
    node: *const HoleyFloat64ToTagged,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_dacc(
            &mut HashNode_HoleyFloat64ToTagged_Lambda { _empty: 0 },
            &mut HoleyFloat64ToTagged::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32AbsWithOverflow(
    node: *const Int32AbsWithOverflow,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ecb2a(
            &mut HashNode_Int32AbsWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Add(node: *const Int32Add, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b86c8(
            &mut HashNode_Int32Add_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32AddWithOverflow(
    node: *const Int32AddWithOverflow,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_84cf7(
            &mut HashNode_Int32AddWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32BitwiseAnd(node: *const Int32BitwiseAnd, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4c144(
            &mut HashNode_Int32BitwiseAnd_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32BitwiseNot(node: *const Int32BitwiseNot, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_efaa4(
            &mut HashNode_Int32BitwiseNot_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32BitwiseOr(node: *const Int32BitwiseOr, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_37347(
            &mut HashNode_Int32BitwiseOr_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32BitwiseXor(node: *const Int32BitwiseXor, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_45fc2(
            &mut HashNode_Int32BitwiseXor_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Compare(node: *const Int32Compare, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Operation_Lambda_ref_tuple_Operation_ref_1370_95b1c(
            &mut HashNode_Int32Compare_Lambda { _empty: 0 },
            &mut Int32Compare::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32CountLeadingZeros(
    node: *const Int32CountLeadingZeros,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_66348(
            &mut HashNode_Int32CountLeadingZeros_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Decrement(node: *const Int32Decrement, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_97b05(
            &mut HashNode_Int32Decrement_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32DecrementWithOverflow(
    node: *const Int32DecrementWithOverflow,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec874(
            &mut HashNode_Int32DecrementWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Divide(node: *const Int32Divide, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f04a2(
            &mut HashNode_Int32Divide_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32DivideWithOverflow(
    node: *const Int32DivideWithOverflow,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_405e4(
            &mut HashNode_Int32DivideWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Increment(node: *const Int32Increment, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e2d98(
            &mut HashNode_Int32Increment_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32IncrementWithOverflow(
    node: *const Int32IncrementWithOverflow,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_63f8b(
            &mut HashNode_Int32IncrementWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ModulusWithOverflow(
    node: *const Int32ModulusWithOverflow,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_022f6(
            &mut HashNode_Int32ModulusWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Multiply(node: *const Int32Multiply, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_00a21(
            &mut HashNode_Int32Multiply_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32MultiplyOverflownBits(
    node: *const Int32MultiplyOverflownBits,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fb38e(
            &mut HashNode_Int32MultiplyOverflownBits_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32MultiplyWithOverflow(
    node: *const Int32MultiplyWithOverflow,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4dfc6(
            &mut HashNode_Int32MultiplyWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32NegateWithOverflow(
    node: *const Int32NegateWithOverflow,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_743b6(
            &mut HashNode_Int32NegateWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ShiftLeft(node: *const Int32ShiftLeft, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_00caf(
            &mut HashNode_Int32ShiftLeft_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ShiftRight(node: *const Int32ShiftRight, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_7278f(
            &mut HashNode_Int32ShiftRight_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ShiftRightLogical(
    node: *const Int32ShiftRightLogical,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4443f(
            &mut HashNode_Int32ShiftRightLogical_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32Subtract(node: *const Int32Subtract, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8911b(
            &mut HashNode_Int32Subtract_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32SubtractWithOverflow(
    node: *const Int32SubtractWithOverflow,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec3cb(
            &mut HashNode_Int32SubtractWithOverflow_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToBoolean(node: *const Int32ToBoolean, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_0f302(
            &mut HashNode_Int32ToBoolean_Lambda { _empty: 0 },
            &mut Int32ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToNumber(node: *const Int32ToNumber, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        apply_Lambda_b640(&mut HashNode_Int32ToNumber_Lambda { _empty: 0 }, &mut Int32ToNumber::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToString(node: *const Int32ToString, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b9841(
            &mut HashNode_Int32ToString_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Int32ToUint8Clamped(
    node: *const Int32ToUint8Clamped,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_f0015(
            &mut HashNode_Int32ToUint8Clamped_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_IntPtrToBoolean(node: *const IntPtrToBoolean, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_bool_Lambda_ref_tuple_bool_ref_1370_bc33b(
            &mut HashNode_IntPtrToBoolean_Lambda { _empty: 0 },
            &mut IntPtrToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_IntPtrToNumber(node: *const IntPtrToNumber, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4889c(
            &mut HashNode_IntPtrToNumber_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_LogicalNot(node: *const LogicalNot, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fe13d(
            &mut HashNode_LogicalNot_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_NewConsString(node: *const NewConsString, inputs: *mut array_ValueNode_ptr_3) -> u32 {
    fast_hash_combine_3(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a5fe1(
            &mut HashNode_NewConsString_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_NumberToString(node: *const NumberToString, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a8a4e(
            &mut HashNode_NumberToString_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_SmiToString(node: *const SmiToString, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8d6e4(
            &mut HashNode_SmiToString_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_StringConcat(node: *const StringConcat, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c5f3b(
            &mut HashNode_StringConcat_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_StringEqual(node: *const StringEqual, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        apply_Lambda_23b3(&mut HashNode_StringEqual_Lambda { _empty: 0 }, &mut StringEqual::options(node)),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TaggedCountLeadingZeros(
    node: *const TaggedCountLeadingZeros,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_e333e(
            &mut HashNode_TaggedCountLeadingZeros_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TaggedEqual(node: *const TaggedEqual, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_9d48c(
            &mut HashNode_TaggedEqual_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TaggedNotEqual(node: *const TaggedNotEqual, inputs: *mut array_ValueNode_ptr_2) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fff77(
            &mut HashNode_TaggedNotEqual_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TestTypeOf(node: *const TestTypeOf, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_LiteralFlag_Lambda_ref_tuple_LiteralFlag_ref_1370_ba643(
            &mut HashNode_TestTypeOf_Lambda { _empty: 0 },
            &mut TestTypeOf::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TestUndetectable(node: *const TestUndetectable, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_c6692(
            &mut HashNode_TestUndetectable_Lambda { _empty: 0 },
            &mut TestUndetectable::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ThrowIfNotCallable(node: *const ThrowIfNotCallable, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ac041(
            &mut HashNode_ThrowIfNotCallable_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ThrowIfNotSuperConstructor(
    node: *const ThrowIfNotSuperConstructor,
    inputs: *mut array_ValueNode_ptr_2,
) -> u32 {
    fast_hash_combine_2(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_19a3b(
            &mut HashNode_ThrowIfNotSuperConstructor_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ThrowReferenceErrorIfTdzHole(
    node: *const ThrowReferenceErrorIfTdzHole,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NameRef_Lambda_ref_tuple_NameRef_ref_1370_ea66c(
            &mut HashNode_ThrowReferenceErrorIfTdzHole_Lambda { _empty: 0 },
            &mut ThrowReferenceErrorIfTdzHole::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_577b(
    node: *const ThrowSuperAlreadyCalledIfNotTdzHole,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_cec8b(
            &mut HashNode_577b_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ThrowSuperNotCalledIfTdzHole(
    node: *const ThrowSuperNotCalledIfTdzHole,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8737d(
            &mut HashNode_ThrowSuperNotCalledIfTdzHole_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ToBoolean(node: *const ToBoolean, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_f6094(
            &mut HashNode_ToBoolean_Lambda { _empty: 0 },
            &mut ToBoolean::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_ToBooleanLogicalNot(
    node: *const ToBooleanLogicalNot,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_CheckType_Lambda_ref_tuple_CheckType_ref_1370_ed0c6(
            &mut HashNode_ToBooleanLogicalNot_Lambda { _empty: 0 },
            &mut ToBooleanLogicalNot::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Trap(node: *const Trap, inputs: *mut array_ValueNode_ptr_0) -> u32 {
    fast_hash_combine_0(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_c3982(
            &mut HashNode_Trap_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_d947(
    node: *const TruncateCheckedNumberAsSafeIntToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_75e69(
            &mut HashNode_d947_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_21b5(
    node: *const TruncateCheckedNumberOrOddballToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_336d7(
            &mut HashNode_21b5_Lambda { _empty: 0 },
            &mut TruncateCheckedNumberOrOddballToInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TruncateFloat64AsSafeIntToInt32(
    node: *const TruncateFloat64AsSafeIntToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_8e779(
            &mut HashNode_TruncateFloat64AsSafeIntToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TruncateFloat64ToInt32(
    node: *const TruncateFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b431c(
            &mut HashNode_TruncateFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_3e7f(
    node: *const TruncateHoleyFloat64AsSafeIntToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_ec494(
            &mut HashNode_3e7f_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TruncateHoleyFloat64ToInt32(
    node: *const TruncateHoleyFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_b0371(
            &mut HashNode_TruncateHoleyFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_42db(
    node: *const TruncateUnsafeNumberAsSafeIntToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6c949(
            &mut HashNode_42db_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_cfbf(
    node: *const TruncateUnsafeNumberOrOddballToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_8a674(
            &mut HashNode_cfbf_Lambda { _empty: 0 },
            &mut TruncateUnsafeNumberOrOddballToInt32::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_TurbofanStaticAssert(
    node: *const TurbofanStaticAssert,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_69855(
            &mut HashNode_TurbofanStaticAssert_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Uint32ToNumber(node: *const Uint32ToNumber, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_3ceda(
            &mut HashNode_Uint32ToNumber_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_Uint32ToUint8Clamped(
    node: *const Uint32ToUint8Clamped,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_38726(
            &mut HashNode_Uint32ToUint8Clamped_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeFloat64ToInt32(
    node: *const UnsafeFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_1b463(
            &mut HashNode_UnsafeFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeHoleyFloat64ToInt32(
    node: *const UnsafeHoleyFloat64ToInt32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_4a2c0(
            &mut HashNode_UnsafeHoleyFloat64ToInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeInt32ToUint32(
    node: *const UnsafeInt32ToUint32,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_812f8(
            &mut HashNode_UnsafeInt32ToUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeNumberOrOddballToFloat64(
    node: *const UnsafeNumberOrOddballToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_e8ead(
            &mut HashNode_UnsafeNumberOrOddballToFloat64_Lambda { _empty: 0 },
            &mut UnsafeNumberOrOddballToFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_c78b(
    node: *const UnsafeNumberOrOddballToHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_NodeType_Lambda_ref_tuple_NodeType_ref_1370_5a4d4(
            &mut HashNode_c78b_Lambda { _empty: 0 },
            &mut UnsafeNumberOrOddballToHoleyFloat64::options(node),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeNumberToFloat64(
    node: *const UnsafeNumberToFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_a7bcb(
            &mut HashNode_UnsafeNumberToFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiTagFloat64(
    node: *const UnsafeSmiTagFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_64689(
            &mut HashNode_UnsafeSmiTagFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiTagHoleyFloat64(
    node: *const UnsafeSmiTagHoleyFloat64,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_6eec6(
            &mut HashNode_UnsafeSmiTagHoleyFloat64_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiTagInt32(node: *const UnsafeSmiTagInt32, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_456a1(
            &mut HashNode_UnsafeSmiTagInt32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiTagIntPtr(node: *const UnsafeSmiTagIntPtr, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_fe596(
            &mut HashNode_UnsafeSmiTagIntPtr_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiTagUint32(node: *const UnsafeSmiTagUint32, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_30725(
            &mut HashNode_UnsafeSmiTagUint32_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnsafeSmiUntag(node: *const UnsafeSmiUntag, inputs: *mut array_ValueNode_ptr_1) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_60178(
            &mut HashNode_UnsafeSmiUntag_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

pub unsafe fn HashNode_UnwrapStringWrapper(
    node: *const UnwrapStringWrapper,
    inputs: *mut array_ValueNode_ptr_1,
) -> u32 {
    fast_hash_combine_1(
        __Cr_apply_Lambda_tuple_Lambda_ref_tuple_ref_1370_5e53c(
            &mut HashNode_UnwrapStringWrapper_Lambda { _empty: 0 },
            NodeBase::options(&raw const (*node).base.base.base.base.base.base),
        ),
        inputs,
    ) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_BigIntNegate_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32CountLeadingZeros_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckJSReceiverOrNullOrUndefined_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64SpeculateSafeAdd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_21b5_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32BitwiseOr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckStringOrOddball_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckNotHole_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Uint32ToNumber_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckStringOrStringWrapper_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedHoleyFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ShiftRightLogical_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_BigIntBinaryOperation_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_AssertRangeFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ShiftRight_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Trap_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_cfbf_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Sqrt_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeInt32ToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedNumberOrOddballToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Divide_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64ToSilencedFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_HoleyFloat64IsUndefinedOrHole_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_AssertPeeled_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckFloat64IsSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Ieee754Unary_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckHeapObject_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32AddWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeUint32ToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_LogicalNot_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64ToString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ModulusWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Dead_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_4151_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_IntPtrToBoolean_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckInt32Condition_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TaggedEqual_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiUntag_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Round_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_a6e5_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_SmiToString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Abs_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ThrowReferenceErrorIfTdzHole_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32MultiplyWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiTagFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_c78b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiDecrement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedIntPtrToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_HoleyFloat64ToTagged_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckDetectableCallable_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_AssertRangeInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedObjectToIndex_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Multiply_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ToNumber_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TurbofanStaticAssert_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64ToTagged_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Subtract_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32BitwiseXor_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedNumberToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckFloat64SameValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckJSDataViewBounds_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_42db_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiTagIntPtr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32AbsWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TestTypeOf_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedIntPtrToUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiTagFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ShiftLeft_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_StringEqual_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64ToBoolean_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiTagUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TruncateHoleyFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Increment_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckNotUndefined_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeNumberToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckInstanceType_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Add_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Exponentiate_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Subtract_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Compare_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_3e7f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckValueEqualsInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckInt32IsSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiTagIntPtr_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeHoleyFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_577b_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedFloat64ToSmiSizedInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ConstantGapMove_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Compare_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeIntPtrToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckNumber_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64CountLeadingZeros_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_GapMove_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Modulus_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32MultiplyOverflownBits_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiTagInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_NumberToString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedHoleyFloat64ToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32SubtractWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TruncateFloat64AsSafeIntToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckDynamicValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiTagHoleyFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ec75_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ConvertHoleToUndefined_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TruncateFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ToBoolean_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Negate_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Decrement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Multiply_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32IncrementWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_BigIntCompare_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiSizedInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeInt32ToHoleyFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedFloat64ToUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Divide_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Min_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TestUndetectable_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckTypedArrayBounds_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeInt32ToUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedUint32ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ToBoolean_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ToBooleanLogicalNot_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckDerivedConstructResult_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnwrapStringWrapper_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiTagUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckValueEqualsString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeNumberOrOddballToFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiTagInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_d947_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeUint32ToHoleyFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_AssertInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Ieee754Binary_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32BitwiseAnd_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckConstructResult_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeSmiUntag_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedNumberToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_NewConsString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TaggedNotEqual_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32NegateWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64ToUint8Clamped_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ThrowSuperNotCalledIfTdzHole_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ThrowIfNotSuperConstructor_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ToString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_TaggedCountLeadingZeros_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32DecrementWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_StringConcat_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiIncrement_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckSymbol_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64RoundToFloat32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_UnsafeFloat64ToInt32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckIntPtrIsSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32BitwiseNot_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Uint32ToUint8Clamped_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_AssertEscapeAnalysisElided_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckUint32IsSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_038f_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_IntPtrToNumber_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedHoleyFloat64ToUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ConsStringMap_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32ToUint8Clamped_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32Add_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ChangeFloat64ToHoleyFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckHoleyFloat64IsSmi_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedInt32ToUint32_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64SameValue_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_ThrowIfNotCallable_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedSmiTagHoleyFloat64_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Float64Max_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_CheckedInternalizedString_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_Int32DivideWithOverflow_Lambda {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashNode_BuiltinStringFromCharCode_Lambda {
    pub _empty: u8,
}

impl HashNode_AssertEscapeAnalysisElided_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_AssertEscapeAnalysisElided))
    }
}

impl HashNode_AssertInt32_Lambda {
    #[inline]
    pub unsafe fn call_AssertCondition_AbortReason(
        this: *const Self,
        opts: *const AssertCondition,
        opts_2: *const AbortReason,
    ) -> usize {
        fast_hash_combine_6c29(hash_value_Opcode(NodeBase::opcode_of_AssertInt32), opts, opts_2)
    }
}

impl HashNode_AssertPeeled_Lambda {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, opts: *const bool) -> usize {
        fast_hash_combine_bool_ref(hash_value_Opcode(NodeBase::opcode_of_AssertPeeled), opts)
    }
}

impl HashNode_AssertRangeFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_AssertRangeFloat64))
    }
}

impl HashNode_AssertRangeInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_AssertRangeInt32))
    }
}

impl HashNode_BigIntBinaryOperation_Lambda {
    #[inline]
    pub unsafe fn call_Operation(this: *const Self, opts: *const Operation) -> usize {
        cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_7e3c0(
            hash_value_Opcode(NodeBase::opcode_of_BigIntBinaryOperation),
            opts,
        )
    }
}

impl HashNode_BigIntCompare_Lambda {
    #[inline]
    pub unsafe fn call_Operation(this: *const Self, opts: *const Operation) -> usize {
        cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_7e3c0(
            hash_value_Opcode(NodeBase::opcode_of_BigIntCompare),
            opts,
        )
    }
}

impl HashNode_BigIntNegate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_BigIntNegate))
    }
}

impl HashNode_BuiltinStringFromCharCode_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_BuiltinStringFromCharCode))
    }
}

impl HashNode_ChangeFloat64ToHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeFloat64ToHoleyFloat64))
    }
}

impl HashNode_ChangeInt32ToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeInt32ToFloat64))
    }
}

impl HashNode_ChangeInt32ToHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeInt32ToHoleyFloat64))
    }
}

impl HashNode_ChangeIntPtrToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeIntPtrToFloat64))
    }
}

impl HashNode_ChangeUint32ToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeUint32ToFloat64))
    }
}

impl HashNode_ChangeUint32ToHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ChangeUint32ToHoleyFloat64))
    }
}

impl HashNode_CheckConstructResult_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckConstructResult))
    }
}

impl HashNode_CheckDerivedConstructResult_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckDerivedConstructResult))
    }
}

impl HashNode_CheckDetectableCallable_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckDetectableCallable),
            opts,
        )
    }
}

impl HashNode_CheckDynamicValue_Lambda {
    #[inline]
    pub unsafe fn call_DeoptimizeReason(this: *const Self, opts: *const DeoptimizeReason) -> usize {
        fast_hash_combine_DeoptimizeReason_ref(hash_value_Opcode(NodeBase::opcode_of_CheckDynamicValue), opts)
    }
}

impl HashNode_CheckFloat64IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckFloat64IsSmi))
    }
}

impl HashNode_CheckFloat64SameValue_Lambda {
    #[inline]
    pub unsafe fn call_Float64_DeoptimizeReason(
        this: *const Self,
        opts: *const Float64,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        cse_fast_hash_combine_Float64_ref_DeoptimizeReason_ref_usize_Float64_ref_DeoptimizeReason_ref_74_c0eaa(
            hash_value_Opcode(NodeBase::opcode_of_CheckFloat64SameValue),
            opts,
            opts_2,
        )
    }
}

impl HashNode_CheckHeapObject_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckHeapObject))
    }
}

impl HashNode_CheckHoleyFloat64IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckHoleyFloat64IsSmi))
    }
}

impl HashNode_4151_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_f7b6)) }
}

impl HashNode_CheckInstanceType_Lambda {
    #[inline]
    pub unsafe fn call_CheckType_82d2(
        this: *const Self,
        opts: *const CheckType,
        opts_2: *const InstanceType,
        opts_3: *const InstanceType,
    ) -> usize {
        fast_hash_combine_CheckType_ref_5085(
            hash_value_Opcode(NodeBase::opcode_of_CheckInstanceType),
            opts,
            opts_2,
            opts_3,
        )
    }
}

impl HashNode_CheckInt32Condition_Lambda {
    #[inline]
    pub unsafe fn call_AssertCondition_DeoptimizeReason(
        this: *const Self,
        opts: *const AssertCondition,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_149e(hash_value_Opcode(NodeBase::opcode_of_CheckInt32Condition), opts, opts_2)
    }
}

impl HashNode_CheckInt32IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckInt32IsSmi))
    }
}

impl HashNode_CheckIntPtrIsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckIntPtrIsSmi))
    }
}

impl HashNode_CheckJSDataViewBounds_Lambda {
    #[inline]
    pub unsafe fn call_ExternalArrayType(this: *const Self, opts: *const ExternalArrayType) -> usize {
        cse_fast_hash_combine_ExternalArrayType_ref_usize_ExternalArrayType_ref_74_b1c7b(
            hash_value_Opcode(NodeBase::opcode_of_CheckJSDataViewBounds),
            opts,
        )
    }
}

impl HashNode_CheckJSReceiverOrNullOrUndefined_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckJSReceiverOrNullOrUndefined),
            opts,
        )
    }
}

impl HashNode_CheckNotHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckNotHole))
    }
}

impl HashNode_CheckNotUndefined_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckNotUndefined))
    }
}

impl HashNode_CheckNumber_Lambda {
    #[inline]
    pub unsafe fn call_Conversion(this: *const Self, opts: *const Object_Conversion) -> usize {
        cse_fast_hash_combine_Conversion_ref_usize_Conversion_ref_74_bd6f2(
            hash_value_Opcode(NodeBase::opcode_of_CheckNumber),
            opts,
        )
    }
}

impl HashNode_CheckSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckSmi))
    }
}

impl HashNode_CheckString_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckString),
            opts,
        )
    }
}

impl HashNode_CheckStringOrOddball_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckStringOrOddball),
            opts,
        )
    }
}

impl HashNode_CheckStringOrStringWrapper_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckStringOrStringWrapper),
            opts,
        )
    }
}

impl HashNode_CheckSymbol_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckSymbol),
            opts,
        )
    }
}

impl HashNode_CheckTypedArrayBounds_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckTypedArrayBounds))
    }
}

impl HashNode_CheckUint32IsSmi_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckUint32IsSmi))
    }
}

impl HashNode_CheckValue_Lambda {
    #[inline]
    pub unsafe fn call_HeapObjectRef_DeoptimizeReason(
        this: *const Self,
        opts: *const HeapObjectRef,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_391e(hash_value_Opcode(NodeBase::opcode_of_CheckValue), opts, opts_2)
    }
}

impl HashNode_CheckValueEqualsInt32_Lambda {
    #[inline]
    pub unsafe fn call_i32_DeoptimizeReason(
        this: *const Self,
        opts: *const i32,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        cse_fast_hash_combine_i32_ref_DeoptimizeReason_ref_usize_i32_ref_DeoptimizeReason_ref_74_9d4b6(
            hash_value_Opcode(NodeBase::opcode_of_CheckValueEqualsInt32),
            opts,
            opts_2,
        )
    }
}

impl HashNode_CheckValueEqualsString_Lambda {
    #[inline]
    pub unsafe fn call_aa91(
        this: *const Self,
        opts: *const InternalizedStringRef,
        opts_2: *const DeoptimizeReason,
    ) -> usize {
        fast_hash_combine_6bb6(hash_value_Opcode(NodeBase::opcode_of_CheckValueEqualsString), opts, opts_2)
    }
}

impl HashNode_CheckedFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedFloat64ToInt32))
    }
}

impl HashNode_CheckedFloat64ToSmiSizedInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedFloat64ToSmiSizedInt32))
    }
}

impl HashNode_CheckedFloat64ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedFloat64ToUint32))
    }
}

impl HashNode_CheckedHoleyFloat64ToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedHoleyFloat64ToFloat64))
    }
}

impl HashNode_CheckedHoleyFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedHoleyFloat64ToInt32))
    }
}

impl HashNode_ec75_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_d992)) }
}

impl HashNode_CheckedHoleyFloat64ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedHoleyFloat64ToUint32))
    }
}

impl HashNode_CheckedInt32ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedInt32ToUint32))
    }
}

impl HashNode_CheckedIntPtrToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedIntPtrToInt32))
    }
}

impl HashNode_CheckedIntPtrToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedIntPtrToUint32))
    }
}

impl HashNode_CheckedInternalizedString_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckedInternalizedString),
            opts,
        )
    }
}

impl HashNode_CheckedNumberOrOddballToFloat64_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_CheckedNumberOrOddballToFloat64),
            opts,
        )
    }
}

impl HashNode_a6e5_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_c34b),
            opts,
        )
    }
}

impl HashNode_038f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ae48)) }
}

impl HashNode_CheckedNumberToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedNumberToFloat64))
    }
}

impl HashNode_CheckedNumberToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedNumberToInt32))
    }
}

impl HashNode_CheckedObjectToIndex_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_CheckedObjectToIndex),
            opts,
        )
    }
}

impl HashNode_CheckedSmiDecrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiDecrement))
    }
}

impl HashNode_CheckedSmiIncrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiIncrement))
    }
}

impl HashNode_CheckedSmiSizedInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiSizedInt32))
    }
}

impl HashNode_CheckedSmiTagFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiTagFloat64))
    }
}

impl HashNode_CheckedSmiTagHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiTagHoleyFloat64))
    }
}

impl HashNode_CheckedSmiTagInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiTagInt32))
    }
}

impl HashNode_CheckedSmiTagIntPtr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiTagIntPtr))
    }
}

impl HashNode_CheckedSmiTagUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiTagUint32))
    }
}

impl HashNode_CheckedSmiUntag_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedSmiUntag))
    }
}

impl HashNode_CheckedUint32ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_CheckedUint32ToInt32))
    }
}

impl HashNode_ConsStringMap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ConsStringMap))
    }
}

impl HashNode_ConstantGapMove_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ConstantGapMove))
    }
}

impl HashNode_ConvertHoleToUndefined_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ConvertHoleToUndefined))
    }
}

impl HashNode_Dead_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Dead)) }
}

impl HashNode_Float64Abs_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Abs))
    }
}

impl HashNode_Float64Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Add))
    }
}

impl HashNode_Float64Compare_Lambda {
    #[inline]
    pub unsafe fn call_Operation(this: *const Self, opts: *const Operation) -> usize {
        cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_7e3c0(
            hash_value_Opcode(NodeBase::opcode_of_Float64Compare),
            opts,
        )
    }
}

impl HashNode_Float64CountLeadingZeros_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64CountLeadingZeros))
    }
}

impl HashNode_Float64Divide_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Divide))
    }
}

impl HashNode_Float64Exponentiate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Exponentiate))
    }
}

impl HashNode_Float64Ieee754Binary_Lambda {
    #[inline]
    pub unsafe fn call_Ieee754Function(this: *const Self, opts: *const Float64Ieee754Binary_Ieee754Function) -> usize {
        cse_fast_hash_combine_Ieee754Function_ref_usize_Ieee754Function_ref_74_3741e(
            hash_value_Opcode(NodeBase::opcode_of_Float64Ieee754Binary),
            opts,
        )
    }
}

impl HashNode_Float64Ieee754Unary_Lambda {
    #[inline]
    pub unsafe fn call_Ieee754Function(this: *const Self, opts: *const Float64Ieee754Unary_Ieee754Function) -> usize {
        cse_fast_hash_combine_Ieee754Function_ref_usize_Ieee754Function_ref_74_f973b(
            hash_value_Opcode(NodeBase::opcode_of_Float64Ieee754Unary),
            opts,
        )
    }
}

impl HashNode_Float64Max_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Max))
    }
}

impl HashNode_Float64Min_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Min))
    }
}

impl HashNode_Float64Modulus_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Modulus))
    }
}

impl HashNode_Float64Multiply_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Multiply))
    }
}

impl HashNode_Float64Negate_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Negate))
    }
}

impl HashNode_Float64Round_Lambda {
    #[inline]
    pub unsafe fn call_Kind(this: *const Self, opts: *const Float64Round_Kind) -> usize {
        cse_fast_hash_combine_Kind_ref_usize_Kind_ref_74_5078d(
            hash_value_Opcode(NodeBase::opcode_of_Float64Round),
            opts,
        )
    }
}

impl HashNode_Float64RoundToFloat32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64RoundToFloat32))
    }
}

impl HashNode_Float64SameValue_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64SameValue))
    }
}

impl HashNode_Float64SpeculateSafeAdd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64SpeculateSafeAdd))
    }
}

impl HashNode_Float64Sqrt_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Sqrt))
    }
}

impl HashNode_Float64Subtract_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64Subtract))
    }
}

impl HashNode_Float64ToBoolean_Lambda {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, opts: *const bool) -> usize {
        fast_hash_combine_bool_ref(hash_value_Opcode(NodeBase::opcode_of_Float64ToBoolean), opts)
    }
}

impl HashNode_Float64ToSilencedFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64ToSilencedFloat64))
    }
}

impl HashNode_Float64ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64ToString))
    }
}

impl HashNode_Float64ToTagged_Lambda {
    #[inline]
    pub unsafe fn call_NumberConversionMode(this: *const Self, opts: *const NumberConversionMode) -> usize {
        fast_hash_combine_NumberConversionMode_ref(hash_value_Opcode(NodeBase::opcode_of_Float64ToTagged), opts)
    }
}

impl HashNode_Float64ToUint8Clamped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Float64ToUint8Clamped))
    }
}

impl HashNode_GapMove_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_GapMove)) }
}

impl HashNode_HoleyFloat64IsUndefinedOrHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_HoleyFloat64IsUndefinedOrHole))
    }
}

impl HashNode_HoleyFloat64ToTagged_Lambda {
    #[inline]
    pub unsafe fn call_NumberConversionMode(this: *const Self, opts: *const NumberConversionMode) -> usize {
        fast_hash_combine_NumberConversionMode_ref(hash_value_Opcode(NodeBase::opcode_of_HoleyFloat64ToTagged), opts)
    }
}

impl HashNode_Int32AbsWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32AbsWithOverflow))
    }
}

impl HashNode_Int32Add_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Add))
    }
}

impl HashNode_Int32AddWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32AddWithOverflow))
    }
}

impl HashNode_Int32BitwiseAnd_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32BitwiseAnd))
    }
}

impl HashNode_Int32BitwiseNot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32BitwiseNot))
    }
}

impl HashNode_Int32BitwiseOr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32BitwiseOr))
    }
}

impl HashNode_Int32BitwiseXor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32BitwiseXor))
    }
}

impl HashNode_Int32Compare_Lambda {
    #[inline]
    pub unsafe fn call_Operation(this: *const Self, opts: *const Operation) -> usize {
        cse_fast_hash_combine_Operation_ref_usize_Operation_ref_74_7e3c0(
            hash_value_Opcode(NodeBase::opcode_of_Int32Compare),
            opts,
        )
    }
}

impl HashNode_Int32CountLeadingZeros_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32CountLeadingZeros))
    }
}

impl HashNode_Int32Decrement_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Decrement))
    }
}

impl HashNode_Int32DecrementWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32DecrementWithOverflow))
    }
}

impl HashNode_Int32Divide_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Divide))
    }
}

impl HashNode_Int32DivideWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32DivideWithOverflow))
    }
}

impl HashNode_Int32Increment_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Increment))
    }
}

impl HashNode_Int32IncrementWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32IncrementWithOverflow))
    }
}

impl HashNode_Int32ModulusWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ModulusWithOverflow))
    }
}

impl HashNode_Int32Multiply_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Multiply))
    }
}

impl HashNode_Int32MultiplyOverflownBits_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32MultiplyOverflownBits))
    }
}

impl HashNode_Int32MultiplyWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32MultiplyWithOverflow))
    }
}

impl HashNode_Int32NegateWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32NegateWithOverflow))
    }
}

impl HashNode_Int32ShiftLeft_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ShiftLeft))
    }
}

impl HashNode_Int32ShiftRight_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ShiftRight))
    }
}

impl HashNode_Int32ShiftRightLogical_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ShiftRightLogical))
    }
}

impl HashNode_Int32Subtract_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32Subtract))
    }
}

impl HashNode_Int32SubtractWithOverflow_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32SubtractWithOverflow))
    }
}

impl HashNode_Int32ToBoolean_Lambda {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, opts: *const bool) -> usize {
        fast_hash_combine_bool_ref(hash_value_Opcode(NodeBase::opcode_of_Int32ToBoolean), opts)
    }
}

impl HashNode_Int32ToNumber_Lambda {
    #[inline]
    pub unsafe fn call_NumberConversionMode(this: *const Self, opts: *const NumberConversionMode) -> usize {
        fast_hash_combine_NumberConversionMode_ref(hash_value_Opcode(NodeBase::opcode_of_Int32ToNumber), opts)
    }
}

impl HashNode_Int32ToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ToString))
    }
}

impl HashNode_Int32ToUint8Clamped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Int32ToUint8Clamped))
    }
}

impl HashNode_IntPtrToBoolean_Lambda {
    #[inline]
    pub unsafe fn call_bool(this: *const Self, opts: *const bool) -> usize {
        fast_hash_combine_bool_ref(hash_value_Opcode(NodeBase::opcode_of_IntPtrToBoolean), opts)
    }
}

impl HashNode_IntPtrToNumber_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_IntPtrToNumber))
    }
}

impl HashNode_LogicalNot_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_LogicalNot))
    }
}

impl HashNode_NewConsString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_NewConsString))
    }
}

impl HashNode_NumberToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_NumberToString))
    }
}

impl HashNode_SmiToString_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_SmiToString))
    }
}

impl HashNode_StringConcat_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_StringConcat))
    }
}

impl HashNode_StringEqual_Lambda {
    #[inline]
    pub unsafe fn call_StringEqualInputMode(this: *const Self, opts: *const StringEqualInputMode) -> usize {
        fast_hash_combine_StringEqualInputMode_ref(hash_value_Opcode(NodeBase::opcode_of_StringEqual), opts)
    }
}

impl HashNode_TaggedCountLeadingZeros_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TaggedCountLeadingZeros))
    }
}

impl HashNode_TaggedEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TaggedEqual))
    }
}

impl HashNode_TaggedNotEqual_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TaggedNotEqual))
    }
}

impl HashNode_TestTypeOf_Lambda {
    #[inline]
    pub unsafe fn call_LiteralFlag(this: *const Self, opts: *const TestTypeOfFlags_LiteralFlag) -> usize {
        fast_hash_combine_LiteralFlag_ref(hash_value_Opcode(NodeBase::opcode_of_TestTypeOf), opts)
    }
}

impl HashNode_TestUndetectable_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_TestUndetectable),
            opts,
        )
    }
}

impl HashNode_ThrowIfNotCallable_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ThrowIfNotCallable))
    }
}

impl HashNode_ThrowIfNotSuperConstructor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ThrowIfNotSuperConstructor))
    }
}

impl HashNode_ThrowReferenceErrorIfTdzHole_Lambda {
    #[inline]
    pub unsafe fn call_NameRef(this: *const Self, opts: *const NameRef) -> usize {
        cse_fast_hash_combine_NameRef_ref_usize_NameRef_ref_74_1b58f(
            hash_value_Opcode(NodeBase::opcode_of_ThrowReferenceErrorIfTdzHole),
            opts,
        )
    }
}

impl HashNode_577b_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_2eeb)) }
}

impl HashNode_ThrowSuperNotCalledIfTdzHole_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_ThrowSuperNotCalledIfTdzHole))
    }
}

impl HashNode_ToBoolean_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_ToBoolean),
            opts,
        )
    }
}

impl HashNode_ToBooleanLogicalNot_Lambda {
    #[inline]
    pub unsafe fn call_CheckType(this: *const Self, opts: *const CheckType) -> usize {
        cse_fast_hash_combine_CheckType_ref_usize_CheckType_ref_74_c801b(
            hash_value_Opcode(NodeBase::opcode_of_ToBooleanLogicalNot),
            opts,
        )
    }
}

impl HashNode_Trap_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Trap)) }
}

impl HashNode_d947_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_9f02)) }
}

impl HashNode_21b5_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_45c8),
            opts,
        )
    }
}

impl HashNode_TruncateFloat64AsSafeIntToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TruncateFloat64AsSafeIntToInt32))
    }
}

impl HashNode_TruncateFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TruncateFloat64ToInt32))
    }
}

impl HashNode_3e7f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_bb2b)) }
}

impl HashNode_TruncateHoleyFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TruncateHoleyFloat64ToInt32))
    }
}

impl HashNode_42db_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize { fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_9ed0)) }
}

impl HashNode_cfbf_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_c1d8),
            opts,
        )
    }
}

impl HashNode_TurbofanStaticAssert_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_TurbofanStaticAssert))
    }
}

impl HashNode_Uint32ToNumber_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Uint32ToNumber))
    }
}

impl HashNode_Uint32ToUint8Clamped_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_Uint32ToUint8Clamped))
    }
}

impl HashNode_UnsafeFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeFloat64ToInt32))
    }
}

impl HashNode_UnsafeHoleyFloat64ToInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeHoleyFloat64ToInt32))
    }
}

impl HashNode_UnsafeInt32ToUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeInt32ToUint32))
    }
}

impl HashNode_UnsafeNumberOrOddballToFloat64_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_UnsafeNumberOrOddballToFloat64),
            opts,
        )
    }
}

impl HashNode_c78b_Lambda {
    #[inline]
    pub unsafe fn call_NodeType(this: *const Self, opts: *const NodeType) -> usize {
        cse_fast_hash_combine_NodeType_ref_usize_NodeType_ref_74_c5375(
            hash_value_Opcode(NodeBase::opcode_of_ba20),
            opts,
        )
    }
}

impl HashNode_UnsafeNumberToFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeNumberToFloat64))
    }
}

impl HashNode_UnsafeSmiTagFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiTagFloat64))
    }
}

impl HashNode_UnsafeSmiTagHoleyFloat64_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiTagHoleyFloat64))
    }
}

impl HashNode_UnsafeSmiTagInt32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiTagInt32))
    }
}

impl HashNode_UnsafeSmiTagIntPtr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiTagIntPtr))
    }
}

impl HashNode_UnsafeSmiTagUint32_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiTagUint32))
    }
}

impl HashNode_UnsafeSmiUntag_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnsafeSmiUntag))
    }
}

impl HashNode_UnwrapStringWrapper_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> usize {
        fast_hash_combine(hash_value_Opcode(NodeBase::opcode_of_UnwrapStringWrapper))
    }
}
