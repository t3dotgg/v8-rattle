// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/opcodes.cc, src/compiler/opcodes.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};

pub static kMnemonics: rt::Const<[*const i8; 1038]> = rt::Const::new([
    c"Start".as_ptr(),
    c"Loop".as_ptr(),
    c"Branch".as_ptr(),
    c"Switch".as_ptr(),
    c"IfTrue".as_ptr(),
    c"IfFalse".as_ptr(),
    c"IfSuccess".as_ptr(),
    c"IfException".as_ptr(),
    c"IfValue".as_ptr(),
    c"IfDefault".as_ptr(),
    c"Merge".as_ptr(),
    c"Deoptimize".as_ptr(),
    c"DeoptimizeIf".as_ptr(),
    c"DeoptimizeUnless".as_ptr(),
    c"Assert".as_ptr(),
    c"TrapIf".as_ptr(),
    c"TrapUnless".as_ptr(),
    c"Return".as_ptr(),
    c"TailCall".as_ptr(),
    c"Terminate".as_ptr(),
    c"Throw".as_ptr(),
    c"End".as_ptr(),
    c"ExternalConstant".as_ptr(),
    c"NumberConstant".as_ptr(),
    c"PointerConstant".as_ptr(),
    c"HeapConstant".as_ptr(),
    c"TrustedHeapConstant".as_ptr(),
    c"Int32Constant".as_ptr(),
    c"Int64Constant".as_ptr(),
    c"TaggedIndexConstant".as_ptr(),
    c"Float32Constant".as_ptr(),
    c"Float64Constant".as_ptr(),
    c"CompressedHeapConstant".as_ptr(),
    c"RelocatableInt32Constant".as_ptr(),
    c"RelocatableInt64Constant".as_ptr(),
    c"Select".as_ptr(),
    c"Phi".as_ptr(),
    c"EffectPhi".as_ptr(),
    c"InductionVariablePhi".as_ptr(),
    c"Checkpoint".as_ptr(),
    c"BeginRegion".as_ptr(),
    c"FinishRegion".as_ptr(),
    c"FrameState".as_ptr(),
    c"StateValues".as_ptr(),
    c"TypedStateValues".as_ptr(),
    c"ArgumentsElementsState".as_ptr(),
    c"ArgumentsLengthState".as_ptr(),
    c"ObjectState".as_ptr(),
    c"ObjectId".as_ptr(),
    c"TypedObjectState".as_ptr(),
    c"Call".as_ptr(),
    c"Parameter".as_ptr(),
    c"OsrValue".as_ptr(),
    c"LoopExit".as_ptr(),
    c"LoopExitValue".as_ptr(),
    c"LoopExitEffect".as_ptr(),
    c"Projection".as_ptr(),
    c"Retain".as_ptr(),
    c"MapGuard".as_ptr(),
    c"TypeGuard".as_ptr(),
    c"EnterMachineGraph".as_ptr(),
    c"ExitMachineGraph".as_ptr(),
    c"Unreachable".as_ptr(),
    c"DeadValue".as_ptr(),
    c"Dead".as_ptr(),
    c"Plug".as_ptr(),
    c"SLVerifierHint".as_ptr(),
    c"MajorGCForCompilerTesting".as_ptr(),
    c"LoadTrustedPointer".as_ptr(),
    c"StaticAssert".as_ptr(),
    c"ChangeTaggedSignedToInt32".as_ptr(),
    c"ChangeTaggedSignedToInt64".as_ptr(),
    c"ChangeTaggedToInt32".as_ptr(),
    c"ChangeTaggedToInt64".as_ptr(),
    c"ChangeTaggedToUint32".as_ptr(),
    c"ChangeTaggedToFloat64".as_ptr(),
    c"ChangeTaggedToTaggedSigned".as_ptr(),
    c"ChangeTaggedToTaggedPointer".as_ptr(),
    c"ChangeSmiOrHoleToFloat64".as_ptr(),
    c"ChangeNumberOrHoleToFloat64".as_ptr(),
    c"ChangeInt31ToTaggedSigned".as_ptr(),
    c"ChangeInt32ToTagged".as_ptr(),
    c"ChangeInt64ToTagged".as_ptr(),
    c"ChangeUint32ToTagged".as_ptr(),
    c"ChangeUint64ToTagged".as_ptr(),
    c"ChangeFloat64ToTagged".as_ptr(),
    c"ChangeFloat64ToTaggedPointer".as_ptr(),
    c"ChangeFloat64OrUndefinedToTagged".as_ptr(),
    c"ChangeTaggedToBit".as_ptr(),
    c"ChangeBitToTagged".as_ptr(),
    c"ChangeInt64ToBigInt".as_ptr(),
    c"ChangeUint64ToBigInt".as_ptr(),
    c"TruncateBigIntToWord64".as_ptr(),
    c"TruncateNumberOrOddballToWord32".as_ptr(),
    c"TruncateSmiOrHoleToWord32".as_ptr(),
    c"TruncateNumberOrOddballOrHoleToWord32".as_ptr(),
    c"TruncateTaggedToFloat64".as_ptr(),
    c"TruncateTaggedToFloat64PreserveUndefined".as_ptr(),
    c"TruncateTaggedToBit".as_ptr(),
    c"TruncateTaggedPointerToBit".as_ptr(),
    c"CheckedInt32Add".as_ptr(),
    c"CheckedInt32Sub".as_ptr(),
    c"CheckedInt32Div".as_ptr(),
    c"CheckedInt32Mod".as_ptr(),
    c"CheckedUint32Div".as_ptr(),
    c"CheckedUint32Mod".as_ptr(),
    c"CheckedInt32Mul".as_ptr(),
    c"CheckedInt64Add".as_ptr(),
    c"CheckedAdditiveSafeIntegerAdd".as_ptr(),
    c"CheckedAdditiveSafeIntegerSub".as_ptr(),
    c"CheckedInt64Sub".as_ptr(),
    c"CheckedInt64Mul".as_ptr(),
    c"CheckedInt64Div".as_ptr(),
    c"CheckedInt64Mod".as_ptr(),
    c"CheckedInt32ToTaggedSigned".as_ptr(),
    c"CheckedInt64ToInt32".as_ptr(),
    c"CheckedInt64ToAdditiveSafeInteger".as_ptr(),
    c"CheckedInt64ToTaggedSigned".as_ptr(),
    c"CheckedUint32Bounds".as_ptr(),
    c"CheckedUint32ToInt32".as_ptr(),
    c"CheckedUint32ToTaggedSigned".as_ptr(),
    c"CheckedUint64Bounds".as_ptr(),
    c"CheckedUint64ToInt32".as_ptr(),
    c"CheckedUint64ToInt64".as_ptr(),
    c"CheckedUint64ToTaggedSigned".as_ptr(),
    c"CheckedFloat64ToInt32".as_ptr(),
    c"CheckedFloat64ToInt64".as_ptr(),
    c"CheckedInt32ToUint64".as_ptr(),
    c"CheckedInt64ToUint64".as_ptr(),
    c"CheckedFloat64ToUint64".as_ptr(),
    c"CheckedFloat64ToAdditiveSafeInteger".as_ptr(),
    c"CheckedTaggedSignedToInt32".as_ptr(),
    c"CheckedTaggedToInt32".as_ptr(),
    c"CheckedTaggedToArrayIndex".as_ptr(),
    c"CheckedTruncateTaggedToWord32".as_ptr(),
    c"CheckedTaggedToFloat64".as_ptr(),
    c"CheckedTaggedToAdditiveSafeInteger".as_ptr(),
    c"CheckedTaggedToInt64".as_ptr(),
    c"CheckedTaggedToUint64".as_ptr(),
    c"CheckedTaggedToTaggedSigned".as_ptr(),
    c"CheckedTaggedToTaggedPointer".as_ptr(),
    c"NumberEqual".as_ptr(),
    c"NumberLessThan".as_ptr(),
    c"NumberLessThanOrEqual".as_ptr(),
    c"SpeculativeNumberEqual".as_ptr(),
    c"SpeculativeNumberLessThan".as_ptr(),
    c"SpeculativeNumberLessThanOrEqual".as_ptr(),
    c"ReferenceEqual".as_ptr(),
    c"SameValue".as_ptr(),
    c"SameValueNumbersOnly".as_ptr(),
    c"NumberSameValue".as_ptr(),
    c"StringEqual".as_ptr(),
    c"StringLessThan".as_ptr(),
    c"StringLessThanOrEqual".as_ptr(),
    c"StringOrOddballStrictEqual".as_ptr(),
    c"BigIntEqual".as_ptr(),
    c"BigIntLessThan".as_ptr(),
    c"BigIntLessThanOrEqual".as_ptr(),
    c"SpeculativeBigIntEqual".as_ptr(),
    c"SpeculativeBigIntLessThan".as_ptr(),
    c"SpeculativeBigIntLessThanOrEqual".as_ptr(),
    c"NumberAdd".as_ptr(),
    c"NumberSubtract".as_ptr(),
    c"NumberMultiply".as_ptr(),
    c"NumberDivide".as_ptr(),
    c"NumberModulus".as_ptr(),
    c"NumberBitwiseOr".as_ptr(),
    c"NumberBitwiseXor".as_ptr(),
    c"NumberBitwiseAnd".as_ptr(),
    c"NumberShiftLeft".as_ptr(),
    c"NumberShiftRight".as_ptr(),
    c"NumberShiftRightLogical".as_ptr(),
    c"NumberAtan2".as_ptr(),
    c"NumberImul".as_ptr(),
    c"NumberMax".as_ptr(),
    c"NumberMin".as_ptr(),
    c"NumberPow".as_ptr(),
    c"BigIntAdd".as_ptr(),
    c"BigIntSubtract".as_ptr(),
    c"BigIntMultiply".as_ptr(),
    c"BigIntDivide".as_ptr(),
    c"BigIntModulus".as_ptr(),
    c"BigIntBitwiseAnd".as_ptr(),
    c"BigIntBitwiseOr".as_ptr(),
    c"BigIntBitwiseXor".as_ptr(),
    c"BigIntShiftLeft".as_ptr(),
    c"BigIntShiftRight".as_ptr(),
    c"SpeculativeNumberAdd".as_ptr(),
    c"SpeculativeNumberSubtract".as_ptr(),
    c"SpeculativeNumberMultiply".as_ptr(),
    c"SpeculativeNumberPow".as_ptr(),
    c"SpeculativeNumberDivide".as_ptr(),
    c"SpeculativeNumberModulus".as_ptr(),
    c"SpeculativeNumberBitwiseAnd".as_ptr(),
    c"SpeculativeNumberBitwiseOr".as_ptr(),
    c"SpeculativeNumberBitwiseXor".as_ptr(),
    c"SpeculativeNumberShiftLeft".as_ptr(),
    c"SpeculativeNumberShiftRight".as_ptr(),
    c"SpeculativeNumberShiftRightLogical".as_ptr(),
    c"SpeculativeAdditiveSafeIntegerAdd".as_ptr(),
    c"SpeculativeAdditiveSafeIntegerSubtract".as_ptr(),
    c"SpeculativeSmallIntegerAdd".as_ptr(),
    c"SpeculativeSmallIntegerSubtract".as_ptr(),
    c"NumberAbs".as_ptr(),
    c"NumberAcos".as_ptr(),
    c"NumberAcosh".as_ptr(),
    c"NumberAsin".as_ptr(),
    c"NumberAsinh".as_ptr(),
    c"NumberAtan".as_ptr(),
    c"NumberAtanh".as_ptr(),
    c"NumberCbrt".as_ptr(),
    c"NumberCeil".as_ptr(),
    c"NumberClz32".as_ptr(),
    c"NumberCos".as_ptr(),
    c"NumberCosh".as_ptr(),
    c"NumberExp".as_ptr(),
    c"NumberExpm1".as_ptr(),
    c"NumberFloor".as_ptr(),
    c"NumberFround".as_ptr(),
    c"NumberLog".as_ptr(),
    c"NumberLog1p".as_ptr(),
    c"NumberLog2".as_ptr(),
    c"NumberLog10".as_ptr(),
    c"NumberRound".as_ptr(),
    c"NumberSign".as_ptr(),
    c"NumberSin".as_ptr(),
    c"NumberSinh".as_ptr(),
    c"NumberSqrt".as_ptr(),
    c"NumberTan".as_ptr(),
    c"NumberTanh".as_ptr(),
    c"NumberTrunc".as_ptr(),
    c"NumberToBoolean".as_ptr(),
    c"NumberToInt32".as_ptr(),
    c"NumberToString".as_ptr(),
    c"NumberToUint32".as_ptr(),
    c"NumberToUint8Clamped".as_ptr(),
    c"Integral32OrMinusZeroToBigInt".as_ptr(),
    c"NumberSilenceNaN".as_ptr(),
    c"BigIntNegate".as_ptr(),
    c"CheckBigInt".as_ptr(),
    c"CheckedBigIntToBigInt64".as_ptr(),
    c"SpeculativeToNumber".as_ptr(),
    c"SpeculativeBigIntAsIntN".as_ptr(),
    c"SpeculativeBigIntAsUintN".as_ptr(),
    c"SpeculativeBigIntNegate".as_ptr(),
    c"SpeculativeToBigInt".as_ptr(),
    c"SpeculativeBigIntAdd".as_ptr(),
    c"SpeculativeBigIntSubtract".as_ptr(),
    c"SpeculativeBigIntMultiply".as_ptr(),
    c"SpeculativeBigIntDivide".as_ptr(),
    c"SpeculativeBigIntModulus".as_ptr(),
    c"SpeculativeBigIntBitwiseAnd".as_ptr(),
    c"SpeculativeBigIntBitwiseOr".as_ptr(),
    c"SpeculativeBigIntBitwiseXor".as_ptr(),
    c"SpeculativeBigIntShiftLeft".as_ptr(),
    c"SpeculativeBigIntShiftRight".as_ptr(),
    c"AssertNotNull".as_ptr(),
    c"IsNull".as_ptr(),
    c"IsNotNull".as_ptr(),
    c"Null".as_ptr(),
    c"RttCanon".as_ptr(),
    c"WasmTypeCast".as_ptr(),
    c"WasmTypeCastAbstract".as_ptr(),
    c"WasmTypeCheck".as_ptr(),
    c"WasmTypeCheckAbstract".as_ptr(),
    c"WasmAnyConvertExtern".as_ptr(),
    c"WasmExternConvertAny".as_ptr(),
    c"WasmStructGet".as_ptr(),
    c"WasmStructSet".as_ptr(),
    c"WasmArrayGet".as_ptr(),
    c"WasmArraySet".as_ptr(),
    c"WasmArrayLength".as_ptr(),
    c"WasmArrayInitializeLength".as_ptr(),
    c"StringAsWtf16".as_ptr(),
    c"StringPrepareForGetCodeunit".as_ptr(),
    c"Allocate".as_ptr(),
    c"AllocateRaw".as_ptr(),
    c"ArgumentsLength".as_ptr(),
    c"AssertType".as_ptr(),
    c"BooleanNot".as_ptr(),
    c"ChangeFloat64HoleToTagged".as_ptr(),
    c"ChangeFloat64OrUndefinedOrHoleToTagged".as_ptr(),
    c"CheckBounds".as_ptr(),
    c"CheckClosure".as_ptr(),
    c"CheckEqualsInternalizedString".as_ptr(),
    c"CheckEqualsSymbol".as_ptr(),
    c"CheckFloat64Hole".as_ptr(),
    c"CheckHeapObject".as_ptr(),
    c"CheckIf".as_ptr(),
    c"CheckInternalizedString".as_ptr(),
    c"CheckMaps".as_ptr(),
    c"CheckHomomorphic".as_ptr(),
    c"CheckNotTaggedHole".as_ptr(),
    c"CheckNumber".as_ptr(),
    c"CheckNumberOrUndefined".as_ptr(),
    c"CheckNumberFitsInt32".as_ptr(),
    c"CheckReceiver".as_ptr(),
    c"CheckReceiverOrNullOrUndefined".as_ptr(),
    c"CheckSmi".as_ptr(),
    c"CheckString".as_ptr(),
    c"CheckStringOrStringWrapper".as_ptr(),
    c"CheckStringOrOddball".as_ptr(),
    c"CheckSymbol".as_ptr(),
    c"CheckTurboshaftTypeOf".as_ptr(),
    c"CompareMaps".as_ptr(),
    c"ConvertReceiver".as_ptr(),
    c"ConvertTaggedHoleToUndefined".as_ptr(),
    c"DateNow".as_ptr(),
    c"DoubleArrayMax".as_ptr(),
    c"DoubleArrayMin".as_ptr(),
    c"EnsureWritableFastElements".as_ptr(),
    c"FastApiCall".as_ptr(),
    c"FindOrderedHashMapEntry".as_ptr(),
    c"FindOrderedHashMapEntryForInt32Key".as_ptr(),
    c"FindOrderedHashSetEntry".as_ptr(),
    c"WeakCollectionGet".as_ptr(),
    c"InitializeImmutableInObject".as_ptr(),
    c"LoadDataViewElement".as_ptr(),
    c"LoadDictionaryField".as_ptr(),
    c"LoadElement".as_ptr(),
    c"LoadField".as_ptr(),
    c"LoadFieldByIndex".as_ptr(),
    c"LoadFromObject".as_ptr(),
    c"LoadImmutableFromObject".as_ptr(),
    c"LoadMessage".as_ptr(),
    c"LoadStackArgument".as_ptr(),
    c"LoadTypedElement".as_ptr(),
    c"MaybeGrowFastElements".as_ptr(),
    c"NewArgumentsElements".as_ptr(),
    c"NewConsString".as_ptr(),
    c"NewDoubleElements".as_ptr(),
    c"NewSmiOrObjectElements".as_ptr(),
    c"NumberIsFinite".as_ptr(),
    c"NumberIsFloat64Hole".as_ptr(),
    c"NumberIsInteger".as_ptr(),
    c"NumberIsMinusZero".as_ptr(),
    c"NumberIsNaN".as_ptr(),
    c"NumberIsSafeInteger".as_ptr(),
    c"ObjectIsArrayBufferView".as_ptr(),
    c"ObjectIsBigInt".as_ptr(),
    c"ObjectIsCallable".as_ptr(),
    c"ObjectIsConstructor".as_ptr(),
    c"ObjectIsDetectableCallable".as_ptr(),
    c"ObjectIsFiniteNumber".as_ptr(),
    c"ObjectIsInteger".as_ptr(),
    c"ObjectIsMinusZero".as_ptr(),
    c"ObjectIsNaN".as_ptr(),
    c"ObjectIsNonCallable".as_ptr(),
    c"ObjectIsNumber".as_ptr(),
    c"ObjectIsReceiver".as_ptr(),
    c"ObjectIsSafeInteger".as_ptr(),
    c"ObjectIsSmi".as_ptr(),
    c"ObjectIsString".as_ptr(),
    c"ObjectIsSymbol".as_ptr(),
    c"ObjectIsUndetectable".as_ptr(),
    c"PlainPrimitiveToFloat64".as_ptr(),
    c"PlainPrimitiveToNumber".as_ptr(),
    c"PlainPrimitiveToWord32".as_ptr(),
    c"RestLength".as_ptr(),
    c"RuntimeAbort".as_ptr(),
    c"StoreDataViewElement".as_ptr(),
    c"StoreElement".as_ptr(),
    c"StoreField".as_ptr(),
    c"StoreMessage".as_ptr(),
    c"StoreSignedSmallElement".as_ptr(),
    c"StoreToObject".as_ptr(),
    c"StoreTypedElement".as_ptr(),
    c"StringCharCodeAt".as_ptr(),
    c"StringCodePointAt".as_ptr(),
    c"StringConcat".as_ptr(),
    c"StringFromCodePointAt".as_ptr(),
    c"StringFromSingleCharCode".as_ptr(),
    c"StringFromSingleCodePoint".as_ptr(),
    c"StringIndexOf".as_ptr(),
    c"StringLength".as_ptr(),
    c"StringWrapperLength".as_ptr(),
    c"StringSubstring".as_ptr(),
    c"StringLocaleCompareIntl".as_ptr(),
    c"StringToLowerCaseIntl".as_ptr(),
    c"StringToNumber".as_ptr(),
    c"StringToUpperCaseIntl".as_ptr(),
    c"ToBoolean".as_ptr(),
    c"TransitionAndStoreElement".as_ptr(),
    c"TransitionAndStoreNonNumberElement".as_ptr(),
    c"TransitionAndStoreNumberElement".as_ptr(),
    c"TransitionElementsKind".as_ptr(),
    c"TransitionElementsKindOrCheckMap".as_ptr(),
    c"TypedArrayLength".as_ptr(),
    c"TypeOf".as_ptr(),
    c"Unsigned32Divide".as_ptr(),
    c"VerifyType".as_ptr(),
    c"GetContinuationPreservedEmbedderData".as_ptr(),
    c"SetContinuationPreservedEmbedderData".as_ptr(),
    c"Word32Clz".as_ptr(),
    c"Word32Ctz".as_ptr(),
    c"Int32AbsWithOverflow".as_ptr(),
    c"Word32ReverseBits".as_ptr(),
    c"Word32ReverseBytes".as_ptr(),
    c"Word32And".as_ptr(),
    c"Word32Or".as_ptr(),
    c"Word32Xor".as_ptr(),
    c"Word32Shl".as_ptr(),
    c"Word32Shr".as_ptr(),
    c"Word32Sar".as_ptr(),
    c"Word32Rol".as_ptr(),
    c"Word32Ror".as_ptr(),
    c"Int32Add".as_ptr(),
    c"Int32AddWithOverflow".as_ptr(),
    c"Int32Sub".as_ptr(),
    c"Int32SubWithOverflow".as_ptr(),
    c"Int32Mul".as_ptr(),
    c"Int32MulWithOverflow".as_ptr(),
    c"Int32MulHigh".as_ptr(),
    c"Int32Div".as_ptr(),
    c"Int32Mod".as_ptr(),
    c"Uint32Div".as_ptr(),
    c"Uint32Mod".as_ptr(),
    c"Uint32MulHigh".as_ptr(),
    c"Word64And".as_ptr(),
    c"Word64Or".as_ptr(),
    c"Word64Xor".as_ptr(),
    c"Word64Shl".as_ptr(),
    c"Word64Shr".as_ptr(),
    c"Word64Sar".as_ptr(),
    c"Word64Rol".as_ptr(),
    c"Word64Ror".as_ptr(),
    c"Word64RolLowerable".as_ptr(),
    c"Word64RorLowerable".as_ptr(),
    c"Int64Add".as_ptr(),
    c"Int64AddWithOverflow".as_ptr(),
    c"Int64Sub".as_ptr(),
    c"Int64SubWithOverflow".as_ptr(),
    c"Int64Mul".as_ptr(),
    c"Int64MulHigh".as_ptr(),
    c"Int64MulWithOverflow".as_ptr(),
    c"Int64Div".as_ptr(),
    c"Int64Mod".as_ptr(),
    c"Uint64Div".as_ptr(),
    c"Uint64Mod".as_ptr(),
    c"Uint64MulHigh".as_ptr(),
    c"Word32Equal".as_ptr(),
    c"Word64Equal".as_ptr(),
    c"Int32LessThan".as_ptr(),
    c"Int32LessThanOrEqual".as_ptr(),
    c"Uint32LessThan".as_ptr(),
    c"Uint32LessThanOrEqual".as_ptr(),
    c"Int64LessThan".as_ptr(),
    c"Int64LessThanOrEqual".as_ptr(),
    c"Uint64LessThan".as_ptr(),
    c"Uint64LessThanOrEqual".as_ptr(),
    c"Float32Equal".as_ptr(),
    c"Float32LessThan".as_ptr(),
    c"Float32LessThanOrEqual".as_ptr(),
    c"Float64Equal".as_ptr(),
    c"Float64LessThan".as_ptr(),
    c"Float64LessThanOrEqual".as_ptr(),
    c"Float32Add".as_ptr(),
    c"Float32Sub".as_ptr(),
    c"Float32Mul".as_ptr(),
    c"Float32Div".as_ptr(),
    c"Float32Max".as_ptr(),
    c"Float32Min".as_ptr(),
    c"Float32Abs".as_ptr(),
    c"Float32Neg".as_ptr(),
    c"Float32RoundDown".as_ptr(),
    c"Float32RoundTiesEven".as_ptr(),
    c"Float32RoundTruncate".as_ptr(),
    c"Float32RoundUp".as_ptr(),
    c"Float32Sqrt".as_ptr(),
    c"Float64Atan2".as_ptr(),
    c"Float64Max".as_ptr(),
    c"Float64Min".as_ptr(),
    c"Float64Add".as_ptr(),
    c"Float64Sub".as_ptr(),
    c"Float64Mul".as_ptr(),
    c"Float64Div".as_ptr(),
    c"Float64Mod".as_ptr(),
    c"Float64Pow".as_ptr(),
    c"Float64Abs".as_ptr(),
    c"Float64Acos".as_ptr(),
    c"Float64Acosh".as_ptr(),
    c"Float64Asin".as_ptr(),
    c"Float64Asinh".as_ptr(),
    c"Float64Atan".as_ptr(),
    c"Float64Atanh".as_ptr(),
    c"Float64Cbrt".as_ptr(),
    c"Float64Cos".as_ptr(),
    c"Float64Cosh".as_ptr(),
    c"Float64Exp".as_ptr(),
    c"Float64Expm1".as_ptr(),
    c"Float64Log".as_ptr(),
    c"Float64Log1p".as_ptr(),
    c"Float64Log10".as_ptr(),
    c"Float64Log2".as_ptr(),
    c"Float64Neg".as_ptr(),
    c"Float64RoundDown".as_ptr(),
    c"Float64RoundTiesAway".as_ptr(),
    c"Float64RoundTiesEven".as_ptr(),
    c"Float64RoundTruncate".as_ptr(),
    c"Float64RoundUp".as_ptr(),
    c"Float64Sin".as_ptr(),
    c"Float64Sinh".as_ptr(),
    c"Float64Sqrt".as_ptr(),
    c"Float64Tan".as_ptr(),
    c"Float64Tanh".as_ptr(),
    c"Word32AtomicLoad".as_ptr(),
    c"Word32AtomicStore".as_ptr(),
    c"Word32AtomicExchange".as_ptr(),
    c"Word32AtomicCompareExchange".as_ptr(),
    c"Word32AtomicAdd".as_ptr(),
    c"Word32AtomicSub".as_ptr(),
    c"Word32AtomicAnd".as_ptr(),
    c"Word32AtomicOr".as_ptr(),
    c"Word32AtomicXor".as_ptr(),
    c"Word32AtomicPairLoad".as_ptr(),
    c"Word32AtomicPairStore".as_ptr(),
    c"Word32AtomicPairAdd".as_ptr(),
    c"Word32AtomicPairSub".as_ptr(),
    c"Word32AtomicPairAnd".as_ptr(),
    c"Word32AtomicPairOr".as_ptr(),
    c"Word32AtomicPairXor".as_ptr(),
    c"Word32AtomicPairExchange".as_ptr(),
    c"Word32AtomicPairCompareExchange".as_ptr(),
    c"Word64AtomicLoad".as_ptr(),
    c"Word64AtomicStore".as_ptr(),
    c"Word64AtomicAdd".as_ptr(),
    c"Word64AtomicSub".as_ptr(),
    c"Word64AtomicAnd".as_ptr(),
    c"Word64AtomicOr".as_ptr(),
    c"Word64AtomicXor".as_ptr(),
    c"Word64AtomicExchange".as_ptr(),
    c"Word64AtomicCompareExchange".as_ptr(),
    c"AbortCSADcheck".as_ptr(),
    c"DebugBreak".as_ptr(),
    c"Comment".as_ptr(),
    c"Load".as_ptr(),
    c"LoadImmutable".as_ptr(),
    c"Store".as_ptr(),
    c"StorePair".as_ptr(),
    c"StoreTrustedPointer".as_ptr(),
    c"StackSlot".as_ptr(),
    c"Word32Popcnt".as_ptr(),
    c"Word64Popcnt".as_ptr(),
    c"Word64Clz".as_ptr(),
    c"Word64Ctz".as_ptr(),
    c"Word64ClzLowerable".as_ptr(),
    c"Word64CtzLowerable".as_ptr(),
    c"Word64ReverseBits".as_ptr(),
    c"Word64ReverseBytes".as_ptr(),
    c"Simd128ReverseBytes".as_ptr(),
    c"Int64AbsWithOverflow".as_ptr(),
    c"BitcastTaggedToWord".as_ptr(),
    c"BitcastTaggedToWordForTagAndSmiBits".as_ptr(),
    c"BitcastWordToTagged".as_ptr(),
    c"BitcastWordToTaggedSigned".as_ptr(),
    c"TruncateFloat64ToWord32".as_ptr(),
    c"ChangeFloat32ToFloat64".as_ptr(),
    c"ChangeFloat64ToInt32".as_ptr(),
    c"ChangeFloat64ToInt64".as_ptr(),
    c"ChangeFloat64ToUint32".as_ptr(),
    c"ChangeFloat64ToUint64".as_ptr(),
    c"Float64SilenceNaN".as_ptr(),
    c"TruncateFloat64ToInt64".as_ptr(),
    c"TruncateFloat64ToUint32".as_ptr(),
    c"TruncateFloat32ToInt32".as_ptr(),
    c"TruncateFloat32ToUint32".as_ptr(),
    c"TryTruncateFloat32ToInt64".as_ptr(),
    c"TryTruncateFloat64ToInt64".as_ptr(),
    c"TryTruncateFloat32ToUint64".as_ptr(),
    c"TryTruncateFloat64ToUint64".as_ptr(),
    c"TryTruncateFloat64ToInt32".as_ptr(),
    c"TryTruncateFloat64ToUint32".as_ptr(),
    c"ChangeInt32ToFloat64".as_ptr(),
    c"ChangeInt32ToInt64".as_ptr(),
    c"ChangeInt64ToFloat64".as_ptr(),
    c"ChangeUint32ToFloat64".as_ptr(),
    c"ChangeUint32ToUint64".as_ptr(),
    c"ChangeFloat16RawBitsToFloat64".as_ptr(),
    c"TruncateFloat64ToFloat32".as_ptr(),
    c"TruncateFloat64ToFloat16RawBits".as_ptr(),
    c"TruncateInt64ToInt32".as_ptr(),
    c"RoundFloat64ToInt32".as_ptr(),
    c"RoundInt32ToFloat32".as_ptr(),
    c"RoundInt64ToFloat32".as_ptr(),
    c"RoundInt64ToFloat64".as_ptr(),
    c"RoundUint32ToFloat32".as_ptr(),
    c"RoundUint64ToFloat32".as_ptr(),
    c"RoundUint64ToFloat64".as_ptr(),
    c"BitcastFloat32ToInt32".as_ptr(),
    c"BitcastFloat64ToInt64".as_ptr(),
    c"BitcastInt32ToFloat32".as_ptr(),
    c"BitcastInt64ToFloat64".as_ptr(),
    c"Float64ExtractLowWord32".as_ptr(),
    c"Float64ExtractHighWord32".as_ptr(),
    c"Float64InsertLowWord32".as_ptr(),
    c"Float64InsertHighWord32".as_ptr(),
    c"Word32Select".as_ptr(),
    c"Word64Select".as_ptr(),
    c"Float32Select".as_ptr(),
    c"Float64Select".as_ptr(),
    c"LoadStackCheckOffset".as_ptr(),
    c"LoadFramePointer".as_ptr(),
    c"LoadStackPointer".as_ptr(),
    c"SetStackPointer".as_ptr(),
    c"LoadParentFramePointer".as_ptr(),
    c"LoadRootRegister".as_ptr(),
    c"UnalignedLoad".as_ptr(),
    c"UnalignedStore".as_ptr(),
    c"Int32PairAdd".as_ptr(),
    c"Int32PairSub".as_ptr(),
    c"Int32PairMul".as_ptr(),
    c"Word32PairShl".as_ptr(),
    c"Word32PairShr".as_ptr(),
    c"Word32PairSar".as_ptr(),
    c"TrappingLoad".as_ptr(),
    c"TrappingStore".as_ptr(),
    c"LoadTrapOnNull".as_ptr(),
    c"StoreTrapOnNull".as_ptr(),
    c"MemoryBarrier".as_ptr(),
    c"SignExtendWord8ToInt32".as_ptr(),
    c"SignExtendWord16ToInt32".as_ptr(),
    c"SignExtendWord8ToInt64".as_ptr(),
    c"SignExtendWord16ToInt64".as_ptr(),
    c"SignExtendWord32ToInt64".as_ptr(),
    c"StackPointerGreaterThan".as_ptr(),
    c"TraceInstruction".as_ptr(),
    c"F64x2Splat".as_ptr(),
    c"F64x2ExtractLane".as_ptr(),
    c"F64x2ReplaceLane".as_ptr(),
    c"F64x2MoveLane".as_ptr(),
    c"F64x2Abs".as_ptr(),
    c"F64x2Neg".as_ptr(),
    c"F64x2Sqrt".as_ptr(),
    c"F64x2Add".as_ptr(),
    c"F64x2Sub".as_ptr(),
    c"F64x2Mul".as_ptr(),
    c"F64x2Div".as_ptr(),
    c"F64x2Min".as_ptr(),
    c"F64x2Max".as_ptr(),
    c"F64x2Eq".as_ptr(),
    c"F64x2Ne".as_ptr(),
    c"F64x2Lt".as_ptr(),
    c"F64x2Le".as_ptr(),
    c"F64x2Qfma".as_ptr(),
    c"F64x2Qfms".as_ptr(),
    c"F64x2Pmin".as_ptr(),
    c"F64x2Pmax".as_ptr(),
    c"F64x2Ceil".as_ptr(),
    c"F64x2Floor".as_ptr(),
    c"F64x2Trunc".as_ptr(),
    c"F64x2NearestInt".as_ptr(),
    c"F64x2ConvertLowI32x4S".as_ptr(),
    c"F64x2ConvertLowI32x4U".as_ptr(),
    c"F64x2PromoteLowF32x4".as_ptr(),
    c"F32x4Splat".as_ptr(),
    c"F32x4ExtractLane".as_ptr(),
    c"F32x4ReplaceLane".as_ptr(),
    c"F32x4MoveLane".as_ptr(),
    c"F32x4SConvertI32x4".as_ptr(),
    c"F32x4UConvertI32x4".as_ptr(),
    c"F32x4Abs".as_ptr(),
    c"F32x4Neg".as_ptr(),
    c"F32x4Sqrt".as_ptr(),
    c"F32x4Add".as_ptr(),
    c"F32x4Sub".as_ptr(),
    c"F32x4Mul".as_ptr(),
    c"F32x4Div".as_ptr(),
    c"F32x4Min".as_ptr(),
    c"F32x4Max".as_ptr(),
    c"F32x4Eq".as_ptr(),
    c"F32x4Ne".as_ptr(),
    c"F32x4Lt".as_ptr(),
    c"F32x4Le".as_ptr(),
    c"F32x4Gt".as_ptr(),
    c"F32x4Ge".as_ptr(),
    c"F32x4Qfma".as_ptr(),
    c"F32x4Qfms".as_ptr(),
    c"F32x4Pmin".as_ptr(),
    c"F32x4Pmax".as_ptr(),
    c"F32x4Ceil".as_ptr(),
    c"F32x4Floor".as_ptr(),
    c"F32x4Trunc".as_ptr(),
    c"F32x4NearestInt".as_ptr(),
    c"F32x4DemoteF64x2Zero".as_ptr(),
    c"F16x8Splat".as_ptr(),
    c"F16x8ExtractLane".as_ptr(),
    c"F16x8ReplaceLane".as_ptr(),
    c"F16x8MoveLane".as_ptr(),
    c"F16x8Abs".as_ptr(),
    c"F16x8Neg".as_ptr(),
    c"F16x8Sqrt".as_ptr(),
    c"F16x8Ceil".as_ptr(),
    c"F16x8Floor".as_ptr(),
    c"F16x8Trunc".as_ptr(),
    c"F16x8NearestInt".as_ptr(),
    c"F16x8Add".as_ptr(),
    c"F16x8Sub".as_ptr(),
    c"F16x8Mul".as_ptr(),
    c"F16x8Div".as_ptr(),
    c"F16x8Min".as_ptr(),
    c"F16x8Max".as_ptr(),
    c"F16x8Pmin".as_ptr(),
    c"F16x8Pmax".as_ptr(),
    c"F16x8Eq".as_ptr(),
    c"F16x8Ne".as_ptr(),
    c"F16x8Lt".as_ptr(),
    c"F16x8Le".as_ptr(),
    c"F16x8Gt".as_ptr(),
    c"F16x8Ge".as_ptr(),
    c"I16x8SConvertF16x8".as_ptr(),
    c"I16x8UConvertF16x8".as_ptr(),
    c"F16x8SConvertI16x8".as_ptr(),
    c"F16x8UConvertI16x8".as_ptr(),
    c"F16x8DemoteF32x4Zero".as_ptr(),
    c"F16x8DemoteF64x2Zero".as_ptr(),
    c"F32x4PromoteLowF16x8".as_ptr(),
    c"F16x8Qfma".as_ptr(),
    c"F16x8Qfms".as_ptr(),
    c"I64x2Splat".as_ptr(),
    c"I64x2SplatI32Pair".as_ptr(),
    c"I64x2ExtractLane".as_ptr(),
    c"I64x2ReplaceLane".as_ptr(),
    c"I64x2MoveLane".as_ptr(),
    c"I64x2ReplaceLaneI32Pair".as_ptr(),
    c"I64x2Abs".as_ptr(),
    c"I64x2Neg".as_ptr(),
    c"I64x2SConvertI32x4Low".as_ptr(),
    c"I64x2SConvertI32x4High".as_ptr(),
    c"I64x2UConvertI32x4Low".as_ptr(),
    c"I64x2UConvertI32x4High".as_ptr(),
    c"I64x2BitMask".as_ptr(),
    c"I64x2Shl".as_ptr(),
    c"I64x2ShrS".as_ptr(),
    c"I64x2Add".as_ptr(),
    c"I64x2Sub".as_ptr(),
    c"I64x2Mul".as_ptr(),
    c"I64x2Eq".as_ptr(),
    c"I64x2Ne".as_ptr(),
    c"I64x2GtS".as_ptr(),
    c"I64x2GeS".as_ptr(),
    c"I64x2ShrU".as_ptr(),
    c"I64x2ExtMulLowI32x4S".as_ptr(),
    c"I64x2ExtMulHighI32x4S".as_ptr(),
    c"I64x2ExtMulLowI32x4U".as_ptr(),
    c"I64x2ExtMulHighI32x4U".as_ptr(),
    c"I32x4Splat".as_ptr(),
    c"I32x4ExtractLane".as_ptr(),
    c"I32x4ReplaceLane".as_ptr(),
    c"I32x4MoveLane".as_ptr(),
    c"I32x4SConvertF32x4".as_ptr(),
    c"I32x4SConvertI16x8Low".as_ptr(),
    c"I32x4SConvertI16x8High".as_ptr(),
    c"I32x4Neg".as_ptr(),
    c"I32x4Shl".as_ptr(),
    c"I32x4ShrS".as_ptr(),
    c"I32x4Add".as_ptr(),
    c"I32x4Sub".as_ptr(),
    c"I32x4Mul".as_ptr(),
    c"I32x4MinS".as_ptr(),
    c"I32x4MaxS".as_ptr(),
    c"I32x4Eq".as_ptr(),
    c"I32x4Ne".as_ptr(),
    c"I32x4LtS".as_ptr(),
    c"I32x4LeS".as_ptr(),
    c"I32x4GtS".as_ptr(),
    c"I32x4GeS".as_ptr(),
    c"I32x4UConvertF32x4".as_ptr(),
    c"I32x4UConvertI16x8Low".as_ptr(),
    c"I32x4UConvertI16x8High".as_ptr(),
    c"I32x4ShrU".as_ptr(),
    c"I32x4MinU".as_ptr(),
    c"I32x4MaxU".as_ptr(),
    c"I32x4LtU".as_ptr(),
    c"I32x4LeU".as_ptr(),
    c"I32x4GtU".as_ptr(),
    c"I32x4GeU".as_ptr(),
    c"I32x4Abs".as_ptr(),
    c"I32x4BitMask".as_ptr(),
    c"I32x4DotI16x8S".as_ptr(),
    c"I32x4DotI8x16S".as_ptr(),
    c"I32x4AddPairwise".as_ptr(),
    c"I32x4ExtMulLowI16x8S".as_ptr(),
    c"I32x4ExtMulHighI16x8S".as_ptr(),
    c"I32x4ExtMulLowI16x8U".as_ptr(),
    c"I32x4ExtMulHighI16x8U".as_ptr(),
    c"I32x4ExtAddPairwiseI16x8S".as_ptr(),
    c"I32x4ExtAddPairwiseI16x8U".as_ptr(),
    c"I32x4TruncSatF64x2SZero".as_ptr(),
    c"I32x4TruncSatF64x2UZero".as_ptr(),
    c"I16x8Splat".as_ptr(),
    c"I16x8ExtractLaneU".as_ptr(),
    c"I16x8ExtractLaneS".as_ptr(),
    c"I16x8ReplaceLane".as_ptr(),
    c"I16x8MoveLane".as_ptr(),
    c"I16x8SConvertI8x16Low".as_ptr(),
    c"I16x8SConvertI8x16High".as_ptr(),
    c"I16x8Neg".as_ptr(),
    c"I16x8Shl".as_ptr(),
    c"I16x8ShrS".as_ptr(),
    c"I16x8SConvertI32x4".as_ptr(),
    c"I16x8Add".as_ptr(),
    c"I16x8AddSatS".as_ptr(),
    c"I16x8Sub".as_ptr(),
    c"I16x8SubSatS".as_ptr(),
    c"I16x8Mul".as_ptr(),
    c"I16x8MinS".as_ptr(),
    c"I16x8MaxS".as_ptr(),
    c"I16x8Eq".as_ptr(),
    c"I16x8Ne".as_ptr(),
    c"I16x8LtS".as_ptr(),
    c"I16x8LeS".as_ptr(),
    c"I16x8GtS".as_ptr(),
    c"I16x8GeS".as_ptr(),
    c"I16x8UConvertI8x16Low".as_ptr(),
    c"I16x8UConvertI8x16High".as_ptr(),
    c"I16x8ShrU".as_ptr(),
    c"I16x8UConvertI32x4".as_ptr(),
    c"I16x8AddSatU".as_ptr(),
    c"I16x8SubSatU".as_ptr(),
    c"I16x8MinU".as_ptr(),
    c"I16x8MaxU".as_ptr(),
    c"I16x8LtU".as_ptr(),
    c"I16x8LeU".as_ptr(),
    c"I16x8GtU".as_ptr(),
    c"I16x8GeU".as_ptr(),
    c"I16x8RoundingAverageU".as_ptr(),
    c"I16x8Q15MulRSatS".as_ptr(),
    c"I16x8Abs".as_ptr(),
    c"I16x8BitMask".as_ptr(),
    c"I16x8ExtMulLowI8x16S".as_ptr(),
    c"I16x8ExtMulHighI8x16S".as_ptr(),
    c"I16x8ExtMulLowI8x16U".as_ptr(),
    c"I16x8ExtMulHighI8x16U".as_ptr(),
    c"I16x8ExtAddPairwiseI8x16S".as_ptr(),
    c"I16x8ExtAddPairwiseI8x16U".as_ptr(),
    c"I8x16Splat".as_ptr(),
    c"I8x16ExtractLaneU".as_ptr(),
    c"I8x16ExtractLaneS".as_ptr(),
    c"I8x16ReplaceLane".as_ptr(),
    c"I8x16MoveLane".as_ptr(),
    c"I8x16SConvertI16x8".as_ptr(),
    c"I8x16Neg".as_ptr(),
    c"I8x16Shl".as_ptr(),
    c"I8x16ShrS".as_ptr(),
    c"I8x16Add".as_ptr(),
    c"I8x16AddSatS".as_ptr(),
    c"I8x16Sub".as_ptr(),
    c"I8x16SubSatS".as_ptr(),
    c"I8x16MinS".as_ptr(),
    c"I8x16MaxS".as_ptr(),
    c"I8x16Eq".as_ptr(),
    c"I8x16Ne".as_ptr(),
    c"I8x16LtS".as_ptr(),
    c"I8x16LeS".as_ptr(),
    c"I8x16GtS".as_ptr(),
    c"I8x16GeS".as_ptr(),
    c"I8x16UConvertI16x8".as_ptr(),
    c"I8x16AddSatU".as_ptr(),
    c"I8x16SubSatU".as_ptr(),
    c"I8x16ShrU".as_ptr(),
    c"I8x16MinU".as_ptr(),
    c"I8x16MaxU".as_ptr(),
    c"I8x16LtU".as_ptr(),
    c"I8x16LeU".as_ptr(),
    c"I8x16GtU".as_ptr(),
    c"I8x16GeU".as_ptr(),
    c"I8x16RoundingAverageU".as_ptr(),
    c"I8x16Popcnt".as_ptr(),
    c"I8x16Abs".as_ptr(),
    c"I8x16BitMask".as_ptr(),
    c"S128Zero".as_ptr(),
    c"S128Const".as_ptr(),
    c"S128Not".as_ptr(),
    c"S128And".as_ptr(),
    c"S128Or".as_ptr(),
    c"S128Xor".as_ptr(),
    c"S128Select".as_ptr(),
    c"S128AndNot".as_ptr(),
    c"I8x16Swizzle".as_ptr(),
    c"I8x16RelaxedLaneSelect".as_ptr(),
    c"I16x8RelaxedLaneSelect".as_ptr(),
    c"I32x4RelaxedLaneSelect".as_ptr(),
    c"I64x2RelaxedLaneSelect".as_ptr(),
    c"F32x4RelaxedMin".as_ptr(),
    c"F32x4RelaxedMax".as_ptr(),
    c"F64x2RelaxedMin".as_ptr(),
    c"F64x2RelaxedMax".as_ptr(),
    c"I32x4RelaxedTruncF32x4S".as_ptr(),
    c"I32x4RelaxedTruncF32x4U".as_ptr(),
    c"I32x4RelaxedTruncF64x2SZero".as_ptr(),
    c"I32x4RelaxedTruncF64x2UZero".as_ptr(),
    c"I16x8RelaxedQ15MulRS".as_ptr(),
    c"I16x8DotI8x16I7x16S".as_ptr(),
    c"I32x4DotI8x16I7x16AddS".as_ptr(),
    c"I8x16AddReduce".as_ptr(),
    c"I16x8AddReduce".as_ptr(),
    c"I32x4AddReduce".as_ptr(),
    c"I64x2AddReduce".as_ptr(),
    c"F32x4AddReduce".as_ptr(),
    c"F64x2AddReduce".as_ptr(),
    c"I8x16Shuffle".as_ptr(),
    c"I8x8Shuffle".as_ptr(),
    c"I8x4Shuffle".as_ptr(),
    c"I8x2Shuffle".as_ptr(),
    c"I8x1Shuffle".as_ptr(),
    c"V128AnyTrue".as_ptr(),
    c"I64x2AllTrue".as_ptr(),
    c"I32x4AllTrue".as_ptr(),
    c"I16x8AllTrue".as_ptr(),
    c"I8x16AllTrue".as_ptr(),
    c"LoadTransform".as_ptr(),
    c"LoadLane".as_ptr(),
    c"StoreLane".as_ptr(),
    c"JSEqual".as_ptr(),
    c"JSStrictEqual".as_ptr(),
    c"JSLessThan".as_ptr(),
    c"JSGreaterThan".as_ptr(),
    c"JSLessThanOrEqual".as_ptr(),
    c"JSGreaterThanOrEqual".as_ptr(),
    c"JSBitwiseOr".as_ptr(),
    c"JSBitwiseXor".as_ptr(),
    c"JSBitwiseAnd".as_ptr(),
    c"JSShiftLeft".as_ptr(),
    c"JSShiftRight".as_ptr(),
    c"JSShiftRightLogical".as_ptr(),
    c"JSAdd".as_ptr(),
    c"JSSubtract".as_ptr(),
    c"JSMultiply".as_ptr(),
    c"JSDivide".as_ptr(),
    c"JSModulus".as_ptr(),
    c"JSExponentiate".as_ptr(),
    c"JSHasInPrototypeChain".as_ptr(),
    c"JSInstanceOf".as_ptr(),
    c"JSOrdinaryHasInstance".as_ptr(),
    c"JSDecrement".as_ptr(),
    c"JSIncrement".as_ptr(),
    c"JSBitwiseNot".as_ptr(),
    c"JSNegate".as_ptr(),
    c"JSToLength".as_ptr(),
    c"JSToName".as_ptr(),
    c"JSToNumber".as_ptr(),
    c"JSToNumberConvertBigInt".as_ptr(),
    c"JSToBigInt".as_ptr(),
    c"JSToBigIntConvertNumber".as_ptr(),
    c"JSToNumeric".as_ptr(),
    c"JSToObject".as_ptr(),
    c"JSToString".as_ptr(),
    c"JSParseInt".as_ptr(),
    c"JSCloneObject".as_ptr(),
    c"JSCreate".as_ptr(),
    c"JSCreateArguments".as_ptr(),
    c"JSCreateArray".as_ptr(),
    c"JSCreateArrayFromIterable".as_ptr(),
    c"JSCreateArrayIterator".as_ptr(),
    c"JSCreateAsyncFunctionObject".as_ptr(),
    c"JSCreateBoundFunction".as_ptr(),
    c"JSCreateClosure".as_ptr(),
    c"JSCreateCollectionIterator".as_ptr(),
    c"JSCreateEmptyLiteralArray".as_ptr(),
    c"JSCreateEmptyLiteralObject".as_ptr(),
    c"JSCreateGeneratorObject".as_ptr(),
    c"JSCreateIterResultObject".as_ptr(),
    c"JSCreateKeyValueArray".as_ptr(),
    c"JSCreateLiteralArray".as_ptr(),
    c"JSCreateLiteralObject".as_ptr(),
    c"JSCreateLiteralRegExp".as_ptr(),
    c"JSCreateObject".as_ptr(),
    c"JSCreateStringWrapper".as_ptr(),
    c"JSCreatePromise".as_ptr(),
    c"JSCreateStringIterator".as_ptr(),
    c"JSCreateTypedArray".as_ptr(),
    c"JSGetTemplateObject".as_ptr(),
    c"JSLoadProperty".as_ptr(),
    c"JSLoadNamed".as_ptr(),
    c"JSLoadNamedFromSuper".as_ptr(),
    c"JSLoadGlobal".as_ptr(),
    c"JSSetKeyedProperty".as_ptr(),
    c"JSDefineKeyedOwnProperty".as_ptr(),
    c"JSSetNamedProperty".as_ptr(),
    c"JSSetPrototypeProperties".as_ptr(),
    c"JSDefineNamedOwnProperty".as_ptr(),
    c"JSStoreGlobal".as_ptr(),
    c"JSDefineKeyedOwnPropertyInLiteral".as_ptr(),
    c"JSStoreInArrayLiteral".as_ptr(),
    c"JSDeleteProperty".as_ptr(),
    c"JSHasProperty".as_ptr(),
    c"JSGetSuperConstructor".as_ptr(),
    c"JSFindNonDefaultConstructorOrConstruct".as_ptr(),
    c"JSHasContextExtension".as_ptr(),
    c"JSLoadContextNoCell".as_ptr(),
    c"JSLoadContext".as_ptr(),
    c"JSStoreContextNoCell".as_ptr(),
    c"JSStoreContext".as_ptr(),
    c"JSCreateFunctionContext".as_ptr(),
    c"JSCreateCatchContext".as_ptr(),
    c"JSCreateWithContext".as_ptr(),
    c"JSCreateBlockContext".as_ptr(),
    c"JSCall".as_ptr(),
    c"JSCallForwardVarargs".as_ptr(),
    c"JSCallWithArrayLike".as_ptr(),
    c"JSCallWithSpread".as_ptr(),
    c"JSWasmCall".as_ptr(),
    c"JSConstructForwardVarargs".as_ptr(),
    c"JSConstructForwardAllArgs".as_ptr(),
    c"JSConstruct".as_ptr(),
    c"JSConstructWithArrayLike".as_ptr(),
    c"JSConstructWithSpread".as_ptr(),
    c"JSAsyncFunctionAwait".as_ptr(),
    c"JSAsyncFunctionEnter".as_ptr(),
    c"JSAsyncFunctionReject".as_ptr(),
    c"JSAsyncFunctionResolve".as_ptr(),
    c"JSCallRuntime".as_ptr(),
    c"JSDetachContextCell".as_ptr(),
    c"JSForInEnumerate".as_ptr(),
    c"JSForInNext".as_ptr(),
    c"JSForInPrepare".as_ptr(),
    c"JSGetIterator".as_ptr(),
    c"JSForOfNext".as_ptr(),
    c"JSLoadMessage".as_ptr(),
    c"JSStoreMessage".as_ptr(),
    c"JSLoadModule".as_ptr(),
    c"JSStoreModule".as_ptr(),
    c"JSGetImportMeta".as_ptr(),
    c"JSGeneratorStore".as_ptr(),
    c"JSGeneratorRestoreContinuation".as_ptr(),
    c"JSGeneratorRestoreContextNoCell".as_ptr(),
    c"JSGeneratorRestoreRegister".as_ptr(),
    c"JSGeneratorRestoreInputOrDebugPos".as_ptr(),
    c"JSFulfillPromise".as_ptr(),
    c"JSPerformPromiseThen".as_ptr(),
    c"JSPromiseResolve".as_ptr(),
    c"JSRejectPromise".as_ptr(),
    c"JSResolvePromise".as_ptr(),
    c"JSStackCheck".as_ptr(),
    c"JSObjectIsArray".as_ptr(),
    c"JSRegExpTest".as_ptr(),
    c"JSDebugger".as_ptr(),
    c"UnknownOpcode".as_ptr(),
]);

impl IrOpcode {
    // static
    pub unsafe fn Mnemonic(value: IrOpcode_Value) -> *const i8 {
        let n: usize = (value as usize).min(size_of::<[i8; 1038]>() - 1);
        *(kMnemonics.p() as *const *const i8).add(n)
    }
}

pub unsafe fn op_shl(os: *mut ostream, opcode: IrOpcode_Value) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, IrOpcode::Mnemonic(opcode))
}

// Declare an enumeration with all the opcodes at all levels so that they
// can be globally, uniquely numbered.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrOpcode {
    pub _empty: u8,
}

pub type IrOpcode_Value = u32;
impl IrOpcode {
    pub const kStart: IrOpcode_Value = 0;
    pub const kLoop: IrOpcode_Value = 1;
    pub const kBranch: IrOpcode_Value = 2;
    pub const kSwitch: IrOpcode_Value = 3;
    pub const kIfTrue: IrOpcode_Value = 4;
    pub const kIfFalse: IrOpcode_Value = 5;
    pub const kIfSuccess: IrOpcode_Value = 6;
    pub const kIfException: IrOpcode_Value = 7;
    pub const kIfValue: IrOpcode_Value = 8;
    pub const kIfDefault: IrOpcode_Value = 9;
    pub const kMerge: IrOpcode_Value = 10;
    pub const kDeoptimize: IrOpcode_Value = 11;
    pub const kDeoptimizeIf: IrOpcode_Value = 12;
    pub const kDeoptimizeUnless: IrOpcode_Value = 13;
    pub const kAssert: IrOpcode_Value = 14;
    pub const kTrapIf: IrOpcode_Value = 15;
    pub const kTrapUnless: IrOpcode_Value = 16;
    pub const kReturn: IrOpcode_Value = 17;
    pub const kTailCall: IrOpcode_Value = 18;
    pub const kTerminate: IrOpcode_Value = 19;
    pub const kThrow: IrOpcode_Value = 20;
    pub const kEnd: IrOpcode_Value = 21;
    pub const kExternalConstant: IrOpcode_Value = 22;
    pub const kNumberConstant: IrOpcode_Value = 23;
    pub const kPointerConstant: IrOpcode_Value = 24;
    pub const kHeapConstant: IrOpcode_Value = 25;
    pub const kTrustedHeapConstant: IrOpcode_Value = 26;
    pub const kInt32Constant: IrOpcode_Value = 27;
    pub const kInt64Constant: IrOpcode_Value = 28;
    pub const kTaggedIndexConstant: IrOpcode_Value = 29;
    pub const kFloat32Constant: IrOpcode_Value = 30;
    pub const kFloat64Constant: IrOpcode_Value = 31;
    pub const kCompressedHeapConstant: IrOpcode_Value = 32;
    pub const kRelocatableInt32Constant: IrOpcode_Value = 33;
    pub const kRelocatableInt64Constant: IrOpcode_Value = 34;
    pub const kSelect: IrOpcode_Value = 35;
    pub const kPhi: IrOpcode_Value = 36;
    pub const kEffectPhi: IrOpcode_Value = 37;
    pub const kInductionVariablePhi: IrOpcode_Value = 38;
    pub const kCheckpoint: IrOpcode_Value = 39;
    pub const kBeginRegion: IrOpcode_Value = 40;
    pub const kFinishRegion: IrOpcode_Value = 41;
    pub const kFrameState: IrOpcode_Value = 42;
    pub const kStateValues: IrOpcode_Value = 43;
    pub const kTypedStateValues: IrOpcode_Value = 44;
    pub const kArgumentsElementsState: IrOpcode_Value = 45;
    pub const kArgumentsLengthState: IrOpcode_Value = 46;
    pub const kObjectState: IrOpcode_Value = 47;
    pub const kObjectId: IrOpcode_Value = 48;
    pub const kTypedObjectState: IrOpcode_Value = 49;
    pub const kCall: IrOpcode_Value = 50;
    pub const kParameter: IrOpcode_Value = 51;
    pub const kOsrValue: IrOpcode_Value = 52;
    pub const kLoopExit: IrOpcode_Value = 53;
    pub const kLoopExitValue: IrOpcode_Value = 54;
    pub const kLoopExitEffect: IrOpcode_Value = 55;
    pub const kProjection: IrOpcode_Value = 56;
    pub const kRetain: IrOpcode_Value = 57;
    pub const kMapGuard: IrOpcode_Value = 58;
    pub const kTypeGuard: IrOpcode_Value = 59;
    pub const kEnterMachineGraph: IrOpcode_Value = 60;
    pub const kExitMachineGraph: IrOpcode_Value = 61;
    pub const kUnreachable: IrOpcode_Value = 62;
    pub const kDeadValue: IrOpcode_Value = 63;
    pub const kDead: IrOpcode_Value = 64;
    pub const kPlug: IrOpcode_Value = 65;
    pub const kSLVerifierHint: IrOpcode_Value = 66;
    pub const kMajorGCForCompilerTesting: IrOpcode_Value = 67;
    pub const kLoadTrustedPointer: IrOpcode_Value = 68;
    pub const kStaticAssert: IrOpcode_Value = 69;
    pub const kChangeTaggedSignedToInt32: IrOpcode_Value = 70;
    pub const kChangeTaggedSignedToInt64: IrOpcode_Value = 71;
    pub const kChangeTaggedToInt32: IrOpcode_Value = 72;
    pub const kChangeTaggedToInt64: IrOpcode_Value = 73;
    pub const kChangeTaggedToUint32: IrOpcode_Value = 74;
    pub const kChangeTaggedToFloat64: IrOpcode_Value = 75;
    pub const kChangeTaggedToTaggedSigned: IrOpcode_Value = 76;
    pub const kChangeTaggedToTaggedPointer: IrOpcode_Value = 77;
    pub const kChangeSmiOrHoleToFloat64: IrOpcode_Value = 78;
    pub const kChangeNumberOrHoleToFloat64: IrOpcode_Value = 79;
    pub const kChangeInt31ToTaggedSigned: IrOpcode_Value = 80;
    pub const kChangeInt32ToTagged: IrOpcode_Value = 81;
    pub const kChangeInt64ToTagged: IrOpcode_Value = 82;
    pub const kChangeUint32ToTagged: IrOpcode_Value = 83;
    pub const kChangeUint64ToTagged: IrOpcode_Value = 84;
    pub const kChangeFloat64ToTagged: IrOpcode_Value = 85;
    pub const kChangeFloat64ToTaggedPointer: IrOpcode_Value = 86;
    pub const kChangeFloat64OrUndefinedToTagged: IrOpcode_Value = 87;
    pub const kChangeTaggedToBit: IrOpcode_Value = 88;
    pub const kChangeBitToTagged: IrOpcode_Value = 89;
    pub const kChangeInt64ToBigInt: IrOpcode_Value = 90;
    pub const kChangeUint64ToBigInt: IrOpcode_Value = 91;
    pub const kTruncateBigIntToWord64: IrOpcode_Value = 92;
    pub const kTruncateNumberOrOddballToWord32: IrOpcode_Value = 93;
    pub const kTruncateSmiOrHoleToWord32: IrOpcode_Value = 94;
    pub const kTruncateNumberOrOddballOrHoleToWord32: IrOpcode_Value = 95;
    pub const kTruncateTaggedToFloat64: IrOpcode_Value = 96;
    pub const kTruncateTaggedToFloat64PreserveUndefined: IrOpcode_Value = 97;
    pub const kTruncateTaggedToBit: IrOpcode_Value = 98;
    pub const kTruncateTaggedPointerToBit: IrOpcode_Value = 99;
    pub const kCheckedInt32Add: IrOpcode_Value = 100;
    pub const kCheckedInt32Sub: IrOpcode_Value = 101;
    pub const kCheckedInt32Div: IrOpcode_Value = 102;
    pub const kCheckedInt32Mod: IrOpcode_Value = 103;
    pub const kCheckedUint32Div: IrOpcode_Value = 104;
    pub const kCheckedUint32Mod: IrOpcode_Value = 105;
    pub const kCheckedInt32Mul: IrOpcode_Value = 106;
    pub const kCheckedInt64Add: IrOpcode_Value = 107;
    pub const kCheckedAdditiveSafeIntegerAdd: IrOpcode_Value = 108;
    pub const kCheckedAdditiveSafeIntegerSub: IrOpcode_Value = 109;
    pub const kCheckedInt64Sub: IrOpcode_Value = 110;
    pub const kCheckedInt64Mul: IrOpcode_Value = 111;
    pub const kCheckedInt64Div: IrOpcode_Value = 112;
    pub const kCheckedInt64Mod: IrOpcode_Value = 113;
    pub const kCheckedInt32ToTaggedSigned: IrOpcode_Value = 114;
    pub const kCheckedInt64ToInt32: IrOpcode_Value = 115;
    pub const kCheckedInt64ToAdditiveSafeInteger: IrOpcode_Value = 116;
    pub const kCheckedInt64ToTaggedSigned: IrOpcode_Value = 117;
    pub const kCheckedUint32Bounds: IrOpcode_Value = 118;
    pub const kCheckedUint32ToInt32: IrOpcode_Value = 119;
    pub const kCheckedUint32ToTaggedSigned: IrOpcode_Value = 120;
    pub const kCheckedUint64Bounds: IrOpcode_Value = 121;
    pub const kCheckedUint64ToInt32: IrOpcode_Value = 122;
    pub const kCheckedUint64ToInt64: IrOpcode_Value = 123;
    pub const kCheckedUint64ToTaggedSigned: IrOpcode_Value = 124;
    pub const kCheckedFloat64ToInt32: IrOpcode_Value = 125;
    pub const kCheckedFloat64ToInt64: IrOpcode_Value = 126;
    pub const kCheckedInt32ToUint64: IrOpcode_Value = 127;
    pub const kCheckedInt64ToUint64: IrOpcode_Value = 128;
    pub const kCheckedFloat64ToUint64: IrOpcode_Value = 129;
    pub const kCheckedFloat64ToAdditiveSafeInteger: IrOpcode_Value = 130;
    pub const kCheckedTaggedSignedToInt32: IrOpcode_Value = 131;
    pub const kCheckedTaggedToInt32: IrOpcode_Value = 132;
    pub const kCheckedTaggedToArrayIndex: IrOpcode_Value = 133;
    pub const kCheckedTruncateTaggedToWord32: IrOpcode_Value = 134;
    pub const kCheckedTaggedToFloat64: IrOpcode_Value = 135;
    pub const kCheckedTaggedToAdditiveSafeInteger: IrOpcode_Value = 136;
    pub const kCheckedTaggedToInt64: IrOpcode_Value = 137;
    pub const kCheckedTaggedToUint64: IrOpcode_Value = 138;
    pub const kCheckedTaggedToTaggedSigned: IrOpcode_Value = 139;
    pub const kCheckedTaggedToTaggedPointer: IrOpcode_Value = 140;
    pub const kNumberEqual: IrOpcode_Value = 141;
    pub const kNumberLessThan: IrOpcode_Value = 142;
    pub const kNumberLessThanOrEqual: IrOpcode_Value = 143;
    pub const kSpeculativeNumberEqual: IrOpcode_Value = 144;
    pub const kSpeculativeNumberLessThan: IrOpcode_Value = 145;
    pub const kSpeculativeNumberLessThanOrEqual: IrOpcode_Value = 146;
    pub const kReferenceEqual: IrOpcode_Value = 147;
    pub const kSameValue: IrOpcode_Value = 148;
    pub const kSameValueNumbersOnly: IrOpcode_Value = 149;
    pub const kNumberSameValue: IrOpcode_Value = 150;
    pub const kStringEqual: IrOpcode_Value = 151;
    pub const kStringLessThan: IrOpcode_Value = 152;
    pub const kStringLessThanOrEqual: IrOpcode_Value = 153;
    pub const kStringOrOddballStrictEqual: IrOpcode_Value = 154;
    pub const kBigIntEqual: IrOpcode_Value = 155;
    pub const kBigIntLessThan: IrOpcode_Value = 156;
    pub const kBigIntLessThanOrEqual: IrOpcode_Value = 157;
    pub const kSpeculativeBigIntEqual: IrOpcode_Value = 158;
    pub const kSpeculativeBigIntLessThan: IrOpcode_Value = 159;
    pub const kSpeculativeBigIntLessThanOrEqual: IrOpcode_Value = 160;
    pub const kNumberAdd: IrOpcode_Value = 161;
    pub const kNumberSubtract: IrOpcode_Value = 162;
    pub const kNumberMultiply: IrOpcode_Value = 163;
    pub const kNumberDivide: IrOpcode_Value = 164;
    pub const kNumberModulus: IrOpcode_Value = 165;
    pub const kNumberBitwiseOr: IrOpcode_Value = 166;
    pub const kNumberBitwiseXor: IrOpcode_Value = 167;
    pub const kNumberBitwiseAnd: IrOpcode_Value = 168;
    pub const kNumberShiftLeft: IrOpcode_Value = 169;
    pub const kNumberShiftRight: IrOpcode_Value = 170;
    pub const kNumberShiftRightLogical: IrOpcode_Value = 171;
    pub const kNumberAtan2: IrOpcode_Value = 172;
    pub const kNumberImul: IrOpcode_Value = 173;
    pub const kNumberMax: IrOpcode_Value = 174;
    pub const kNumberMin: IrOpcode_Value = 175;
    pub const kNumberPow: IrOpcode_Value = 176;
    pub const kBigIntAdd: IrOpcode_Value = 177;
    pub const kBigIntSubtract: IrOpcode_Value = 178;
    pub const kBigIntMultiply: IrOpcode_Value = 179;
    pub const kBigIntDivide: IrOpcode_Value = 180;
    pub const kBigIntModulus: IrOpcode_Value = 181;
    pub const kBigIntBitwiseAnd: IrOpcode_Value = 182;
    pub const kBigIntBitwiseOr: IrOpcode_Value = 183;
    pub const kBigIntBitwiseXor: IrOpcode_Value = 184;
    pub const kBigIntShiftLeft: IrOpcode_Value = 185;
    pub const kBigIntShiftRight: IrOpcode_Value = 186;
    pub const kSpeculativeNumberAdd: IrOpcode_Value = 187;
    pub const kSpeculativeNumberSubtract: IrOpcode_Value = 188;
    pub const kSpeculativeNumberMultiply: IrOpcode_Value = 189;
    pub const kSpeculativeNumberPow: IrOpcode_Value = 190;
    pub const kSpeculativeNumberDivide: IrOpcode_Value = 191;
    pub const kSpeculativeNumberModulus: IrOpcode_Value = 192;
    pub const kSpeculativeNumberBitwiseAnd: IrOpcode_Value = 193;
    pub const kSpeculativeNumberBitwiseOr: IrOpcode_Value = 194;
    pub const kSpeculativeNumberBitwiseXor: IrOpcode_Value = 195;
    pub const kSpeculativeNumberShiftLeft: IrOpcode_Value = 196;
    pub const kSpeculativeNumberShiftRight: IrOpcode_Value = 197;
    pub const kSpeculativeNumberShiftRightLogical: IrOpcode_Value = 198;
    pub const kSpeculativeAdditiveSafeIntegerAdd: IrOpcode_Value = 199;
    pub const kSpeculativeAdditiveSafeIntegerSubtract: IrOpcode_Value = 200;
    pub const kSpeculativeSmallIntegerAdd: IrOpcode_Value = 201;
    pub const kSpeculativeSmallIntegerSubtract: IrOpcode_Value = 202;
    pub const kNumberAbs: IrOpcode_Value = 203;
    pub const kNumberAcos: IrOpcode_Value = 204;
    pub const kNumberAcosh: IrOpcode_Value = 205;
    pub const kNumberAsin: IrOpcode_Value = 206;
    pub const kNumberAsinh: IrOpcode_Value = 207;
    pub const kNumberAtan: IrOpcode_Value = 208;
    pub const kNumberAtanh: IrOpcode_Value = 209;
    pub const kNumberCbrt: IrOpcode_Value = 210;
    pub const kNumberCeil: IrOpcode_Value = 211;
    pub const kNumberClz32: IrOpcode_Value = 212;
    pub const kNumberCos: IrOpcode_Value = 213;
    pub const kNumberCosh: IrOpcode_Value = 214;
    pub const kNumberExp: IrOpcode_Value = 215;
    pub const kNumberExpm1: IrOpcode_Value = 216;
    pub const kNumberFloor: IrOpcode_Value = 217;
    pub const kNumberFround: IrOpcode_Value = 218;
    pub const kNumberLog: IrOpcode_Value = 219;
    pub const kNumberLog1p: IrOpcode_Value = 220;
    pub const kNumberLog2: IrOpcode_Value = 221;
    pub const kNumberLog10: IrOpcode_Value = 222;
    pub const kNumberRound: IrOpcode_Value = 223;
    pub const kNumberSign: IrOpcode_Value = 224;
    pub const kNumberSin: IrOpcode_Value = 225;
    pub const kNumberSinh: IrOpcode_Value = 226;
    pub const kNumberSqrt: IrOpcode_Value = 227;
    pub const kNumberTan: IrOpcode_Value = 228;
    pub const kNumberTanh: IrOpcode_Value = 229;
    pub const kNumberTrunc: IrOpcode_Value = 230;
    pub const kNumberToBoolean: IrOpcode_Value = 231;
    pub const kNumberToInt32: IrOpcode_Value = 232;
    pub const kNumberToString: IrOpcode_Value = 233;
    pub const kNumberToUint32: IrOpcode_Value = 234;
    pub const kNumberToUint8Clamped: IrOpcode_Value = 235;
    pub const kIntegral32OrMinusZeroToBigInt: IrOpcode_Value = 236;
    pub const kNumberSilenceNaN: IrOpcode_Value = 237;
    pub const kBigIntNegate: IrOpcode_Value = 238;
    pub const kCheckBigInt: IrOpcode_Value = 239;
    pub const kCheckedBigIntToBigInt64: IrOpcode_Value = 240;
    pub const kSpeculativeToNumber: IrOpcode_Value = 241;
    pub const kSpeculativeBigIntAsIntN: IrOpcode_Value = 242;
    pub const kSpeculativeBigIntAsUintN: IrOpcode_Value = 243;
    pub const kSpeculativeBigIntNegate: IrOpcode_Value = 244;
    pub const kSpeculativeToBigInt: IrOpcode_Value = 245;
    pub const kSpeculativeBigIntAdd: IrOpcode_Value = 246;
    pub const kSpeculativeBigIntSubtract: IrOpcode_Value = 247;
    pub const kSpeculativeBigIntMultiply: IrOpcode_Value = 248;
    pub const kSpeculativeBigIntDivide: IrOpcode_Value = 249;
    pub const kSpeculativeBigIntModulus: IrOpcode_Value = 250;
    pub const kSpeculativeBigIntBitwiseAnd: IrOpcode_Value = 251;
    pub const kSpeculativeBigIntBitwiseOr: IrOpcode_Value = 252;
    pub const kSpeculativeBigIntBitwiseXor: IrOpcode_Value = 253;
    pub const kSpeculativeBigIntShiftLeft: IrOpcode_Value = 254;
    pub const kSpeculativeBigIntShiftRight: IrOpcode_Value = 255;
    pub const kAssertNotNull: IrOpcode_Value = 256;
    pub const kIsNull: IrOpcode_Value = 257;
    pub const kIsNotNull: IrOpcode_Value = 258;
    pub const kNull: IrOpcode_Value = 259;
    pub const kRttCanon: IrOpcode_Value = 260;
    pub const kWasmTypeCast: IrOpcode_Value = 261;
    pub const kWasmTypeCastAbstract: IrOpcode_Value = 262;
    pub const kWasmTypeCheck: IrOpcode_Value = 263;
    pub const kWasmTypeCheckAbstract: IrOpcode_Value = 264;
    pub const kWasmAnyConvertExtern: IrOpcode_Value = 265;
    pub const kWasmExternConvertAny: IrOpcode_Value = 266;
    pub const kWasmStructGet: IrOpcode_Value = 267;
    pub const kWasmStructSet: IrOpcode_Value = 268;
    pub const kWasmArrayGet: IrOpcode_Value = 269;
    pub const kWasmArraySet: IrOpcode_Value = 270;
    pub const kWasmArrayLength: IrOpcode_Value = 271;
    pub const kWasmArrayInitializeLength: IrOpcode_Value = 272;
    pub const kStringAsWtf16: IrOpcode_Value = 273;
    pub const kStringPrepareForGetCodeunit: IrOpcode_Value = 274;
    pub const kAllocate: IrOpcode_Value = 275;
    pub const kAllocateRaw: IrOpcode_Value = 276;
    pub const kArgumentsLength: IrOpcode_Value = 277;
    pub const kAssertType: IrOpcode_Value = 278;
    pub const kBooleanNot: IrOpcode_Value = 279;
    pub const kChangeFloat64HoleToTagged: IrOpcode_Value = 280;
    pub const kChangeFloat64OrUndefinedOrHoleToTagged: IrOpcode_Value = 281;
    pub const kCheckBounds: IrOpcode_Value = 282;
    pub const kCheckClosure: IrOpcode_Value = 283;
    pub const kCheckEqualsInternalizedString: IrOpcode_Value = 284;
    pub const kCheckEqualsSymbol: IrOpcode_Value = 285;
    pub const kCheckFloat64Hole: IrOpcode_Value = 286;
    pub const kCheckHeapObject: IrOpcode_Value = 287;
    pub const kCheckIf: IrOpcode_Value = 288;
    pub const kCheckInternalizedString: IrOpcode_Value = 289;
    pub const kCheckMaps: IrOpcode_Value = 290;
    pub const kCheckHomomorphic: IrOpcode_Value = 291;
    pub const kCheckNotTaggedHole: IrOpcode_Value = 292;
    pub const kCheckNumber: IrOpcode_Value = 293;
    pub const kCheckNumberOrUndefined: IrOpcode_Value = 294;
    pub const kCheckNumberFitsInt32: IrOpcode_Value = 295;
    pub const kCheckReceiver: IrOpcode_Value = 296;
    pub const kCheckReceiverOrNullOrUndefined: IrOpcode_Value = 297;
    pub const kCheckSmi: IrOpcode_Value = 298;
    pub const kCheckString: IrOpcode_Value = 299;
    pub const kCheckStringOrStringWrapper: IrOpcode_Value = 300;
    pub const kCheckStringOrOddball: IrOpcode_Value = 301;
    pub const kCheckSymbol: IrOpcode_Value = 302;
    pub const kCheckTurboshaftTypeOf: IrOpcode_Value = 303;
    pub const kCompareMaps: IrOpcode_Value = 304;
    pub const kConvertReceiver: IrOpcode_Value = 305;
    pub const kConvertTaggedHoleToUndefined: IrOpcode_Value = 306;
    pub const kDateNow: IrOpcode_Value = 307;
    pub const kDoubleArrayMax: IrOpcode_Value = 308;
    pub const kDoubleArrayMin: IrOpcode_Value = 309;
    pub const kEnsureWritableFastElements: IrOpcode_Value = 310;
    pub const kFastApiCall: IrOpcode_Value = 311;
    pub const kFindOrderedHashMapEntry: IrOpcode_Value = 312;
    pub const kFindOrderedHashMapEntryForInt32Key: IrOpcode_Value = 313;
    pub const kFindOrderedHashSetEntry: IrOpcode_Value = 314;
    pub const kWeakCollectionGet: IrOpcode_Value = 315;
    pub const kInitializeImmutableInObject: IrOpcode_Value = 316;
    pub const kLoadDataViewElement: IrOpcode_Value = 317;
    pub const kLoadDictionaryField: IrOpcode_Value = 318;
    pub const kLoadElement: IrOpcode_Value = 319;
    pub const kLoadField: IrOpcode_Value = 320;
    pub const kLoadFieldByIndex: IrOpcode_Value = 321;
    pub const kLoadFromObject: IrOpcode_Value = 322;
    pub const kLoadImmutableFromObject: IrOpcode_Value = 323;
    pub const kLoadMessage: IrOpcode_Value = 324;
    pub const kLoadStackArgument: IrOpcode_Value = 325;
    pub const kLoadTypedElement: IrOpcode_Value = 326;
    pub const kMaybeGrowFastElements: IrOpcode_Value = 327;
    pub const kNewArgumentsElements: IrOpcode_Value = 328;
    pub const kNewConsString: IrOpcode_Value = 329;
    pub const kNewDoubleElements: IrOpcode_Value = 330;
    pub const kNewSmiOrObjectElements: IrOpcode_Value = 331;
    pub const kNumberIsFinite: IrOpcode_Value = 332;
    pub const kNumberIsFloat64Hole: IrOpcode_Value = 333;
    pub const kNumberIsInteger: IrOpcode_Value = 334;
    pub const kNumberIsMinusZero: IrOpcode_Value = 335;
    pub const kNumberIsNaN: IrOpcode_Value = 336;
    pub const kNumberIsSafeInteger: IrOpcode_Value = 337;
    pub const kObjectIsArrayBufferView: IrOpcode_Value = 338;
    pub const kObjectIsBigInt: IrOpcode_Value = 339;
    pub const kObjectIsCallable: IrOpcode_Value = 340;
    pub const kObjectIsConstructor: IrOpcode_Value = 341;
    pub const kObjectIsDetectableCallable: IrOpcode_Value = 342;
    pub const kObjectIsFiniteNumber: IrOpcode_Value = 343;
    pub const kObjectIsInteger: IrOpcode_Value = 344;
    pub const kObjectIsMinusZero: IrOpcode_Value = 345;
    pub const kObjectIsNaN: IrOpcode_Value = 346;
    pub const kObjectIsNonCallable: IrOpcode_Value = 347;
    pub const kObjectIsNumber: IrOpcode_Value = 348;
    pub const kObjectIsReceiver: IrOpcode_Value = 349;
    pub const kObjectIsSafeInteger: IrOpcode_Value = 350;
    pub const kObjectIsSmi: IrOpcode_Value = 351;
    pub const kObjectIsString: IrOpcode_Value = 352;
    pub const kObjectIsSymbol: IrOpcode_Value = 353;
    pub const kObjectIsUndetectable: IrOpcode_Value = 354;
    pub const kPlainPrimitiveToFloat64: IrOpcode_Value = 355;
    pub const kPlainPrimitiveToNumber: IrOpcode_Value = 356;
    pub const kPlainPrimitiveToWord32: IrOpcode_Value = 357;
    pub const kRestLength: IrOpcode_Value = 358;
    pub const kRuntimeAbort: IrOpcode_Value = 359;
    pub const kStoreDataViewElement: IrOpcode_Value = 360;
    pub const kStoreElement: IrOpcode_Value = 361;
    pub const kStoreField: IrOpcode_Value = 362;
    pub const kStoreMessage: IrOpcode_Value = 363;
    pub const kStoreSignedSmallElement: IrOpcode_Value = 364;
    pub const kStoreToObject: IrOpcode_Value = 365;
    pub const kStoreTypedElement: IrOpcode_Value = 366;
    pub const kStringCharCodeAt: IrOpcode_Value = 367;
    pub const kStringCodePointAt: IrOpcode_Value = 368;
    pub const kStringConcat: IrOpcode_Value = 369;
    pub const kStringFromCodePointAt: IrOpcode_Value = 370;
    pub const kStringFromSingleCharCode: IrOpcode_Value = 371;
    pub const kStringFromSingleCodePoint: IrOpcode_Value = 372;
    pub const kStringIndexOf: IrOpcode_Value = 373;
    pub const kStringLength: IrOpcode_Value = 374;
    pub const kStringWrapperLength: IrOpcode_Value = 375;
    pub const kStringSubstring: IrOpcode_Value = 376;
    pub const kStringLocaleCompareIntl: IrOpcode_Value = 377;
    pub const kStringToLowerCaseIntl: IrOpcode_Value = 378;
    pub const kStringToNumber: IrOpcode_Value = 379;
    pub const kStringToUpperCaseIntl: IrOpcode_Value = 380;
    pub const kToBoolean: IrOpcode_Value = 381;
    pub const kTransitionAndStoreElement: IrOpcode_Value = 382;
    pub const kTransitionAndStoreNonNumberElement: IrOpcode_Value = 383;
    pub const kTransitionAndStoreNumberElement: IrOpcode_Value = 384;
    pub const kTransitionElementsKind: IrOpcode_Value = 385;
    pub const kTransitionElementsKindOrCheckMap: IrOpcode_Value = 386;
    pub const kTypedArrayLength: IrOpcode_Value = 387;
    pub const kTypeOf: IrOpcode_Value = 388;
    pub const kUnsigned32Divide: IrOpcode_Value = 389;
    pub const kVerifyType: IrOpcode_Value = 390;
    pub const kGetContinuationPreservedEmbedderData: IrOpcode_Value = 391;
    pub const kSetContinuationPreservedEmbedderData: IrOpcode_Value = 392;
    pub const kWord32Clz: IrOpcode_Value = 393;
    pub const kWord32Ctz: IrOpcode_Value = 394;
    pub const kInt32AbsWithOverflow: IrOpcode_Value = 395;
    pub const kWord32ReverseBits: IrOpcode_Value = 396;
    pub const kWord32ReverseBytes: IrOpcode_Value = 397;
    pub const kWord32And: IrOpcode_Value = 398;
    pub const kWord32Or: IrOpcode_Value = 399;
    pub const kWord32Xor: IrOpcode_Value = 400;
    pub const kWord32Shl: IrOpcode_Value = 401;
    pub const kWord32Shr: IrOpcode_Value = 402;
    pub const kWord32Sar: IrOpcode_Value = 403;
    pub const kWord32Rol: IrOpcode_Value = 404;
    pub const kWord32Ror: IrOpcode_Value = 405;
    pub const kInt32Add: IrOpcode_Value = 406;
    pub const kInt32AddWithOverflow: IrOpcode_Value = 407;
    pub const kInt32Sub: IrOpcode_Value = 408;
    pub const kInt32SubWithOverflow: IrOpcode_Value = 409;
    pub const kInt32Mul: IrOpcode_Value = 410;
    pub const kInt32MulWithOverflow: IrOpcode_Value = 411;
    pub const kInt32MulHigh: IrOpcode_Value = 412;
    pub const kInt32Div: IrOpcode_Value = 413;
    pub const kInt32Mod: IrOpcode_Value = 414;
    pub const kUint32Div: IrOpcode_Value = 415;
    pub const kUint32Mod: IrOpcode_Value = 416;
    pub const kUint32MulHigh: IrOpcode_Value = 417;
    pub const kWord64And: IrOpcode_Value = 418;
    pub const kWord64Or: IrOpcode_Value = 419;
    pub const kWord64Xor: IrOpcode_Value = 420;
    pub const kWord64Shl: IrOpcode_Value = 421;
    pub const kWord64Shr: IrOpcode_Value = 422;
    pub const kWord64Sar: IrOpcode_Value = 423;
    pub const kWord64Rol: IrOpcode_Value = 424;
    pub const kWord64Ror: IrOpcode_Value = 425;
    pub const kWord64RolLowerable: IrOpcode_Value = 426;
    pub const kWord64RorLowerable: IrOpcode_Value = 427;
    pub const kInt64Add: IrOpcode_Value = 428;
    pub const kInt64AddWithOverflow: IrOpcode_Value = 429;
    pub const kInt64Sub: IrOpcode_Value = 430;
    pub const kInt64SubWithOverflow: IrOpcode_Value = 431;
    pub const kInt64Mul: IrOpcode_Value = 432;
    pub const kInt64MulHigh: IrOpcode_Value = 433;
    pub const kInt64MulWithOverflow: IrOpcode_Value = 434;
    pub const kInt64Div: IrOpcode_Value = 435;
    pub const kInt64Mod: IrOpcode_Value = 436;
    pub const kUint64Div: IrOpcode_Value = 437;
    pub const kUint64Mod: IrOpcode_Value = 438;
    pub const kUint64MulHigh: IrOpcode_Value = 439;
    pub const kWord32Equal: IrOpcode_Value = 440;
    pub const kWord64Equal: IrOpcode_Value = 441;
    pub const kInt32LessThan: IrOpcode_Value = 442;
    pub const kInt32LessThanOrEqual: IrOpcode_Value = 443;
    pub const kUint32LessThan: IrOpcode_Value = 444;
    pub const kUint32LessThanOrEqual: IrOpcode_Value = 445;
    pub const kInt64LessThan: IrOpcode_Value = 446;
    pub const kInt64LessThanOrEqual: IrOpcode_Value = 447;
    pub const kUint64LessThan: IrOpcode_Value = 448;
    pub const kUint64LessThanOrEqual: IrOpcode_Value = 449;
    pub const kFloat32Equal: IrOpcode_Value = 450;
    pub const kFloat32LessThan: IrOpcode_Value = 451;
    pub const kFloat32LessThanOrEqual: IrOpcode_Value = 452;
    pub const kFloat64Equal: IrOpcode_Value = 453;
    pub const kFloat64LessThan: IrOpcode_Value = 454;
    pub const kFloat64LessThanOrEqual: IrOpcode_Value = 455;
    pub const kFloat32Add: IrOpcode_Value = 456;
    pub const kFloat32Sub: IrOpcode_Value = 457;
    pub const kFloat32Mul: IrOpcode_Value = 458;
    pub const kFloat32Div: IrOpcode_Value = 459;
    pub const kFloat32Max: IrOpcode_Value = 460;
    pub const kFloat32Min: IrOpcode_Value = 461;
    pub const kFloat32Abs: IrOpcode_Value = 462;
    pub const kFloat32Neg: IrOpcode_Value = 463;
    pub const kFloat32RoundDown: IrOpcode_Value = 464;
    pub const kFloat32RoundTiesEven: IrOpcode_Value = 465;
    pub const kFloat32RoundTruncate: IrOpcode_Value = 466;
    pub const kFloat32RoundUp: IrOpcode_Value = 467;
    pub const kFloat32Sqrt: IrOpcode_Value = 468;
    pub const kFloat64Atan2: IrOpcode_Value = 469;
    pub const kFloat64Max: IrOpcode_Value = 470;
    pub const kFloat64Min: IrOpcode_Value = 471;
    pub const kFloat64Add: IrOpcode_Value = 472;
    pub const kFloat64Sub: IrOpcode_Value = 473;
    pub const kFloat64Mul: IrOpcode_Value = 474;
    pub const kFloat64Div: IrOpcode_Value = 475;
    pub const kFloat64Mod: IrOpcode_Value = 476;
    pub const kFloat64Pow: IrOpcode_Value = 477;
    pub const kFloat64Abs: IrOpcode_Value = 478;
    pub const kFloat64Acos: IrOpcode_Value = 479;
    pub const kFloat64Acosh: IrOpcode_Value = 480;
    pub const kFloat64Asin: IrOpcode_Value = 481;
    pub const kFloat64Asinh: IrOpcode_Value = 482;
    pub const kFloat64Atan: IrOpcode_Value = 483;
    pub const kFloat64Atanh: IrOpcode_Value = 484;
    pub const kFloat64Cbrt: IrOpcode_Value = 485;
    pub const kFloat64Cos: IrOpcode_Value = 486;
    pub const kFloat64Cosh: IrOpcode_Value = 487;
    pub const kFloat64Exp: IrOpcode_Value = 488;
    pub const kFloat64Expm1: IrOpcode_Value = 489;
    pub const kFloat64Log: IrOpcode_Value = 490;
    pub const kFloat64Log1p: IrOpcode_Value = 491;
    pub const kFloat64Log10: IrOpcode_Value = 492;
    pub const kFloat64Log2: IrOpcode_Value = 493;
    pub const kFloat64Neg: IrOpcode_Value = 494;
    pub const kFloat64RoundDown: IrOpcode_Value = 495;
    pub const kFloat64RoundTiesAway: IrOpcode_Value = 496;
    pub const kFloat64RoundTiesEven: IrOpcode_Value = 497;
    pub const kFloat64RoundTruncate: IrOpcode_Value = 498;
    pub const kFloat64RoundUp: IrOpcode_Value = 499;
    pub const kFloat64Sin: IrOpcode_Value = 500;
    pub const kFloat64Sinh: IrOpcode_Value = 501;
    pub const kFloat64Sqrt: IrOpcode_Value = 502;
    pub const kFloat64Tan: IrOpcode_Value = 503;
    pub const kFloat64Tanh: IrOpcode_Value = 504;
    pub const kWord32AtomicLoad: IrOpcode_Value = 505;
    pub const kWord32AtomicStore: IrOpcode_Value = 506;
    pub const kWord32AtomicExchange: IrOpcode_Value = 507;
    pub const kWord32AtomicCompareExchange: IrOpcode_Value = 508;
    pub const kWord32AtomicAdd: IrOpcode_Value = 509;
    pub const kWord32AtomicSub: IrOpcode_Value = 510;
    pub const kWord32AtomicAnd: IrOpcode_Value = 511;
    pub const kWord32AtomicOr: IrOpcode_Value = 512;
    pub const kWord32AtomicXor: IrOpcode_Value = 513;
    pub const kWord32AtomicPairLoad: IrOpcode_Value = 514;
    pub const kWord32AtomicPairStore: IrOpcode_Value = 515;
    pub const kWord32AtomicPairAdd: IrOpcode_Value = 516;
    pub const kWord32AtomicPairSub: IrOpcode_Value = 517;
    pub const kWord32AtomicPairAnd: IrOpcode_Value = 518;
    pub const kWord32AtomicPairOr: IrOpcode_Value = 519;
    pub const kWord32AtomicPairXor: IrOpcode_Value = 520;
    pub const kWord32AtomicPairExchange: IrOpcode_Value = 521;
    pub const kWord32AtomicPairCompareExchange: IrOpcode_Value = 522;
    pub const kWord64AtomicLoad: IrOpcode_Value = 523;
    pub const kWord64AtomicStore: IrOpcode_Value = 524;
    pub const kWord64AtomicAdd: IrOpcode_Value = 525;
    pub const kWord64AtomicSub: IrOpcode_Value = 526;
    pub const kWord64AtomicAnd: IrOpcode_Value = 527;
    pub const kWord64AtomicOr: IrOpcode_Value = 528;
    pub const kWord64AtomicXor: IrOpcode_Value = 529;
    pub const kWord64AtomicExchange: IrOpcode_Value = 530;
    pub const kWord64AtomicCompareExchange: IrOpcode_Value = 531;
    pub const kAbortCSADcheck: IrOpcode_Value = 532;
    pub const kDebugBreak: IrOpcode_Value = 533;
    pub const kComment: IrOpcode_Value = 534;
    pub const kLoad: IrOpcode_Value = 535;
    pub const kLoadImmutable: IrOpcode_Value = 536;
    pub const kStore: IrOpcode_Value = 537;
    pub const kStorePair: IrOpcode_Value = 538;
    pub const kStoreTrustedPointer: IrOpcode_Value = 539;
    pub const kStackSlot: IrOpcode_Value = 540;
    pub const kWord32Popcnt: IrOpcode_Value = 541;
    pub const kWord64Popcnt: IrOpcode_Value = 542;
    pub const kWord64Clz: IrOpcode_Value = 543;
    pub const kWord64Ctz: IrOpcode_Value = 544;
    pub const kWord64ClzLowerable: IrOpcode_Value = 545;
    pub const kWord64CtzLowerable: IrOpcode_Value = 546;
    pub const kWord64ReverseBits: IrOpcode_Value = 547;
    pub const kWord64ReverseBytes: IrOpcode_Value = 548;
    pub const kSimd128ReverseBytes: IrOpcode_Value = 549;
    pub const kInt64AbsWithOverflow: IrOpcode_Value = 550;
    pub const kBitcastTaggedToWord: IrOpcode_Value = 551;
    pub const kBitcastTaggedToWordForTagAndSmiBits: IrOpcode_Value = 552;
    pub const kBitcastWordToTagged: IrOpcode_Value = 553;
    pub const kBitcastWordToTaggedSigned: IrOpcode_Value = 554;
    pub const kTruncateFloat64ToWord32: IrOpcode_Value = 555;
    pub const kChangeFloat32ToFloat64: IrOpcode_Value = 556;
    pub const kChangeFloat64ToInt32: IrOpcode_Value = 557;
    pub const kChangeFloat64ToInt64: IrOpcode_Value = 558;
    pub const kChangeFloat64ToUint32: IrOpcode_Value = 559;
    pub const kChangeFloat64ToUint64: IrOpcode_Value = 560;
    pub const kFloat64SilenceNaN: IrOpcode_Value = 561;
    pub const kTruncateFloat64ToInt64: IrOpcode_Value = 562;
    pub const kTruncateFloat64ToUint32: IrOpcode_Value = 563;
    pub const kTruncateFloat32ToInt32: IrOpcode_Value = 564;
    pub const kTruncateFloat32ToUint32: IrOpcode_Value = 565;
    pub const kTryTruncateFloat32ToInt64: IrOpcode_Value = 566;
    pub const kTryTruncateFloat64ToInt64: IrOpcode_Value = 567;
    pub const kTryTruncateFloat32ToUint64: IrOpcode_Value = 568;
    pub const kTryTruncateFloat64ToUint64: IrOpcode_Value = 569;
    pub const kTryTruncateFloat64ToInt32: IrOpcode_Value = 570;
    pub const kTryTruncateFloat64ToUint32: IrOpcode_Value = 571;
    pub const kChangeInt32ToFloat64: IrOpcode_Value = 572;
    pub const kChangeInt32ToInt64: IrOpcode_Value = 573;
    pub const kChangeInt64ToFloat64: IrOpcode_Value = 574;
    pub const kChangeUint32ToFloat64: IrOpcode_Value = 575;
    pub const kChangeUint32ToUint64: IrOpcode_Value = 576;
    pub const kChangeFloat16RawBitsToFloat64: IrOpcode_Value = 577;
    pub const kTruncateFloat64ToFloat32: IrOpcode_Value = 578;
    pub const kTruncateFloat64ToFloat16RawBits: IrOpcode_Value = 579;
    pub const kTruncateInt64ToInt32: IrOpcode_Value = 580;
    pub const kRoundFloat64ToInt32: IrOpcode_Value = 581;
    pub const kRoundInt32ToFloat32: IrOpcode_Value = 582;
    pub const kRoundInt64ToFloat32: IrOpcode_Value = 583;
    pub const kRoundInt64ToFloat64: IrOpcode_Value = 584;
    pub const kRoundUint32ToFloat32: IrOpcode_Value = 585;
    pub const kRoundUint64ToFloat32: IrOpcode_Value = 586;
    pub const kRoundUint64ToFloat64: IrOpcode_Value = 587;
    pub const kBitcastFloat32ToInt32: IrOpcode_Value = 588;
    pub const kBitcastFloat64ToInt64: IrOpcode_Value = 589;
    pub const kBitcastInt32ToFloat32: IrOpcode_Value = 590;
    pub const kBitcastInt64ToFloat64: IrOpcode_Value = 591;
    pub const kFloat64ExtractLowWord32: IrOpcode_Value = 592;
    pub const kFloat64ExtractHighWord32: IrOpcode_Value = 593;
    pub const kFloat64InsertLowWord32: IrOpcode_Value = 594;
    pub const kFloat64InsertHighWord32: IrOpcode_Value = 595;
    pub const kWord32Select: IrOpcode_Value = 596;
    pub const kWord64Select: IrOpcode_Value = 597;
    pub const kFloat32Select: IrOpcode_Value = 598;
    pub const kFloat64Select: IrOpcode_Value = 599;
    pub const kLoadStackCheckOffset: IrOpcode_Value = 600;
    pub const kLoadFramePointer: IrOpcode_Value = 601;
    pub const kLoadStackPointer: IrOpcode_Value = 602;
    pub const kSetStackPointer: IrOpcode_Value = 603;
    pub const kLoadParentFramePointer: IrOpcode_Value = 604;
    pub const kLoadRootRegister: IrOpcode_Value = 605;
    pub const kUnalignedLoad: IrOpcode_Value = 606;
    pub const kUnalignedStore: IrOpcode_Value = 607;
    pub const kInt32PairAdd: IrOpcode_Value = 608;
    pub const kInt32PairSub: IrOpcode_Value = 609;
    pub const kInt32PairMul: IrOpcode_Value = 610;
    pub const kWord32PairShl: IrOpcode_Value = 611;
    pub const kWord32PairShr: IrOpcode_Value = 612;
    pub const kWord32PairSar: IrOpcode_Value = 613;
    pub const kTrappingLoad: IrOpcode_Value = 614;
    pub const kTrappingStore: IrOpcode_Value = 615;
    pub const kLoadTrapOnNull: IrOpcode_Value = 616;
    pub const kStoreTrapOnNull: IrOpcode_Value = 617;
    pub const kMemoryBarrier: IrOpcode_Value = 618;
    pub const kSignExtendWord8ToInt32: IrOpcode_Value = 619;
    pub const kSignExtendWord16ToInt32: IrOpcode_Value = 620;
    pub const kSignExtendWord8ToInt64: IrOpcode_Value = 621;
    pub const kSignExtendWord16ToInt64: IrOpcode_Value = 622;
    pub const kSignExtendWord32ToInt64: IrOpcode_Value = 623;
    pub const kStackPointerGreaterThan: IrOpcode_Value = 624;
    pub const kTraceInstruction: IrOpcode_Value = 625;
    pub const kF64x2Splat: IrOpcode_Value = 626;
    pub const kF64x2ExtractLane: IrOpcode_Value = 627;
    pub const kF64x2ReplaceLane: IrOpcode_Value = 628;
    pub const kF64x2MoveLane: IrOpcode_Value = 629;
    pub const kF64x2Abs: IrOpcode_Value = 630;
    pub const kF64x2Neg: IrOpcode_Value = 631;
    pub const kF64x2Sqrt: IrOpcode_Value = 632;
    pub const kF64x2Add: IrOpcode_Value = 633;
    pub const kF64x2Sub: IrOpcode_Value = 634;
    pub const kF64x2Mul: IrOpcode_Value = 635;
    pub const kF64x2Div: IrOpcode_Value = 636;
    pub const kF64x2Min: IrOpcode_Value = 637;
    pub const kF64x2Max: IrOpcode_Value = 638;
    pub const kF64x2Eq: IrOpcode_Value = 639;
    pub const kF64x2Ne: IrOpcode_Value = 640;
    pub const kF64x2Lt: IrOpcode_Value = 641;
    pub const kF64x2Le: IrOpcode_Value = 642;
    pub const kF64x2Qfma: IrOpcode_Value = 643;
    pub const kF64x2Qfms: IrOpcode_Value = 644;
    pub const kF64x2Pmin: IrOpcode_Value = 645;
    pub const kF64x2Pmax: IrOpcode_Value = 646;
    pub const kF64x2Ceil: IrOpcode_Value = 647;
    pub const kF64x2Floor: IrOpcode_Value = 648;
    pub const kF64x2Trunc: IrOpcode_Value = 649;
    pub const kF64x2NearestInt: IrOpcode_Value = 650;
    pub const kF64x2ConvertLowI32x4S: IrOpcode_Value = 651;
    pub const kF64x2ConvertLowI32x4U: IrOpcode_Value = 652;
    pub const kF64x2PromoteLowF32x4: IrOpcode_Value = 653;
    pub const kF32x4Splat: IrOpcode_Value = 654;
    pub const kF32x4ExtractLane: IrOpcode_Value = 655;
    pub const kF32x4ReplaceLane: IrOpcode_Value = 656;
    pub const kF32x4MoveLane: IrOpcode_Value = 657;
    pub const kF32x4SConvertI32x4: IrOpcode_Value = 658;
    pub const kF32x4UConvertI32x4: IrOpcode_Value = 659;
    pub const kF32x4Abs: IrOpcode_Value = 660;
    pub const kF32x4Neg: IrOpcode_Value = 661;
    pub const kF32x4Sqrt: IrOpcode_Value = 662;
    pub const kF32x4Add: IrOpcode_Value = 663;
    pub const kF32x4Sub: IrOpcode_Value = 664;
    pub const kF32x4Mul: IrOpcode_Value = 665;
    pub const kF32x4Div: IrOpcode_Value = 666;
    pub const kF32x4Min: IrOpcode_Value = 667;
    pub const kF32x4Max: IrOpcode_Value = 668;
    pub const kF32x4Eq: IrOpcode_Value = 669;
    pub const kF32x4Ne: IrOpcode_Value = 670;
    pub const kF32x4Lt: IrOpcode_Value = 671;
    pub const kF32x4Le: IrOpcode_Value = 672;
    pub const kF32x4Gt: IrOpcode_Value = 673;
    pub const kF32x4Ge: IrOpcode_Value = 674;
    pub const kF32x4Qfma: IrOpcode_Value = 675;
    pub const kF32x4Qfms: IrOpcode_Value = 676;
    pub const kF32x4Pmin: IrOpcode_Value = 677;
    pub const kF32x4Pmax: IrOpcode_Value = 678;
    pub const kF32x4Ceil: IrOpcode_Value = 679;
    pub const kF32x4Floor: IrOpcode_Value = 680;
    pub const kF32x4Trunc: IrOpcode_Value = 681;
    pub const kF32x4NearestInt: IrOpcode_Value = 682;
    pub const kF32x4DemoteF64x2Zero: IrOpcode_Value = 683;
    pub const kF16x8Splat: IrOpcode_Value = 684;
    pub const kF16x8ExtractLane: IrOpcode_Value = 685;
    pub const kF16x8ReplaceLane: IrOpcode_Value = 686;
    pub const kF16x8MoveLane: IrOpcode_Value = 687;
    pub const kF16x8Abs: IrOpcode_Value = 688;
    pub const kF16x8Neg: IrOpcode_Value = 689;
    pub const kF16x8Sqrt: IrOpcode_Value = 690;
    pub const kF16x8Ceil: IrOpcode_Value = 691;
    pub const kF16x8Floor: IrOpcode_Value = 692;
    pub const kF16x8Trunc: IrOpcode_Value = 693;
    pub const kF16x8NearestInt: IrOpcode_Value = 694;
    pub const kF16x8Add: IrOpcode_Value = 695;
    pub const kF16x8Sub: IrOpcode_Value = 696;
    pub const kF16x8Mul: IrOpcode_Value = 697;
    pub const kF16x8Div: IrOpcode_Value = 698;
    pub const kF16x8Min: IrOpcode_Value = 699;
    pub const kF16x8Max: IrOpcode_Value = 700;
    pub const kF16x8Pmin: IrOpcode_Value = 701;
    pub const kF16x8Pmax: IrOpcode_Value = 702;
    pub const kF16x8Eq: IrOpcode_Value = 703;
    pub const kF16x8Ne: IrOpcode_Value = 704;
    pub const kF16x8Lt: IrOpcode_Value = 705;
    pub const kF16x8Le: IrOpcode_Value = 706;
    pub const kF16x8Gt: IrOpcode_Value = 707;
    pub const kF16x8Ge: IrOpcode_Value = 708;
    pub const kI16x8SConvertF16x8: IrOpcode_Value = 709;
    pub const kI16x8UConvertF16x8: IrOpcode_Value = 710;
    pub const kF16x8SConvertI16x8: IrOpcode_Value = 711;
    pub const kF16x8UConvertI16x8: IrOpcode_Value = 712;
    pub const kF16x8DemoteF32x4Zero: IrOpcode_Value = 713;
    pub const kF16x8DemoteF64x2Zero: IrOpcode_Value = 714;
    pub const kF32x4PromoteLowF16x8: IrOpcode_Value = 715;
    pub const kF16x8Qfma: IrOpcode_Value = 716;
    pub const kF16x8Qfms: IrOpcode_Value = 717;
    pub const kI64x2Splat: IrOpcode_Value = 718;
    pub const kI64x2SplatI32Pair: IrOpcode_Value = 719;
    pub const kI64x2ExtractLane: IrOpcode_Value = 720;
    pub const kI64x2ReplaceLane: IrOpcode_Value = 721;
    pub const kI64x2MoveLane: IrOpcode_Value = 722;
    pub const kI64x2ReplaceLaneI32Pair: IrOpcode_Value = 723;
    pub const kI64x2Abs: IrOpcode_Value = 724;
    pub const kI64x2Neg: IrOpcode_Value = 725;
    pub const kI64x2SConvertI32x4Low: IrOpcode_Value = 726;
    pub const kI64x2SConvertI32x4High: IrOpcode_Value = 727;
    pub const kI64x2UConvertI32x4Low: IrOpcode_Value = 728;
    pub const kI64x2UConvertI32x4High: IrOpcode_Value = 729;
    pub const kI64x2BitMask: IrOpcode_Value = 730;
    pub const kI64x2Shl: IrOpcode_Value = 731;
    pub const kI64x2ShrS: IrOpcode_Value = 732;
    pub const kI64x2Add: IrOpcode_Value = 733;
    pub const kI64x2Sub: IrOpcode_Value = 734;
    pub const kI64x2Mul: IrOpcode_Value = 735;
    pub const kI64x2Eq: IrOpcode_Value = 736;
    pub const kI64x2Ne: IrOpcode_Value = 737;
    pub const kI64x2GtS: IrOpcode_Value = 738;
    pub const kI64x2GeS: IrOpcode_Value = 739;
    pub const kI64x2ShrU: IrOpcode_Value = 740;
    pub const kI64x2ExtMulLowI32x4S: IrOpcode_Value = 741;
    pub const kI64x2ExtMulHighI32x4S: IrOpcode_Value = 742;
    pub const kI64x2ExtMulLowI32x4U: IrOpcode_Value = 743;
    pub const kI64x2ExtMulHighI32x4U: IrOpcode_Value = 744;
    pub const kI32x4Splat: IrOpcode_Value = 745;
    pub const kI32x4ExtractLane: IrOpcode_Value = 746;
    pub const kI32x4ReplaceLane: IrOpcode_Value = 747;
    pub const kI32x4MoveLane: IrOpcode_Value = 748;
    pub const kI32x4SConvertF32x4: IrOpcode_Value = 749;
    pub const kI32x4SConvertI16x8Low: IrOpcode_Value = 750;
    pub const kI32x4SConvertI16x8High: IrOpcode_Value = 751;
    pub const kI32x4Neg: IrOpcode_Value = 752;
    pub const kI32x4Shl: IrOpcode_Value = 753;
    pub const kI32x4ShrS: IrOpcode_Value = 754;
    pub const kI32x4Add: IrOpcode_Value = 755;
    pub const kI32x4Sub: IrOpcode_Value = 756;
    pub const kI32x4Mul: IrOpcode_Value = 757;
    pub const kI32x4MinS: IrOpcode_Value = 758;
    pub const kI32x4MaxS: IrOpcode_Value = 759;
    pub const kI32x4Eq: IrOpcode_Value = 760;
    pub const kI32x4Ne: IrOpcode_Value = 761;
    pub const kI32x4LtS: IrOpcode_Value = 762;
    pub const kI32x4LeS: IrOpcode_Value = 763;
    pub const kI32x4GtS: IrOpcode_Value = 764;
    pub const kI32x4GeS: IrOpcode_Value = 765;
    pub const kI32x4UConvertF32x4: IrOpcode_Value = 766;
    pub const kI32x4UConvertI16x8Low: IrOpcode_Value = 767;
    pub const kI32x4UConvertI16x8High: IrOpcode_Value = 768;
    pub const kI32x4ShrU: IrOpcode_Value = 769;
    pub const kI32x4MinU: IrOpcode_Value = 770;
    pub const kI32x4MaxU: IrOpcode_Value = 771;
    pub const kI32x4LtU: IrOpcode_Value = 772;
    pub const kI32x4LeU: IrOpcode_Value = 773;
    pub const kI32x4GtU: IrOpcode_Value = 774;
    pub const kI32x4GeU: IrOpcode_Value = 775;
    pub const kI32x4Abs: IrOpcode_Value = 776;
    pub const kI32x4BitMask: IrOpcode_Value = 777;
    pub const kI32x4DotI16x8S: IrOpcode_Value = 778;
    pub const kI32x4DotI8x16S: IrOpcode_Value = 779;
    pub const kI32x4AddPairwise: IrOpcode_Value = 780;
    pub const kI32x4ExtMulLowI16x8S: IrOpcode_Value = 781;
    pub const kI32x4ExtMulHighI16x8S: IrOpcode_Value = 782;
    pub const kI32x4ExtMulLowI16x8U: IrOpcode_Value = 783;
    pub const kI32x4ExtMulHighI16x8U: IrOpcode_Value = 784;
    pub const kI32x4ExtAddPairwiseI16x8S: IrOpcode_Value = 785;
    pub const kI32x4ExtAddPairwiseI16x8U: IrOpcode_Value = 786;
    pub const kI32x4TruncSatF64x2SZero: IrOpcode_Value = 787;
    pub const kI32x4TruncSatF64x2UZero: IrOpcode_Value = 788;
    pub const kI16x8Splat: IrOpcode_Value = 789;
    pub const kI16x8ExtractLaneU: IrOpcode_Value = 790;
    pub const kI16x8ExtractLaneS: IrOpcode_Value = 791;
    pub const kI16x8ReplaceLane: IrOpcode_Value = 792;
    pub const kI16x8MoveLane: IrOpcode_Value = 793;
    pub const kI16x8SConvertI8x16Low: IrOpcode_Value = 794;
    pub const kI16x8SConvertI8x16High: IrOpcode_Value = 795;
    pub const kI16x8Neg: IrOpcode_Value = 796;
    pub const kI16x8Shl: IrOpcode_Value = 797;
    pub const kI16x8ShrS: IrOpcode_Value = 798;
    pub const kI16x8SConvertI32x4: IrOpcode_Value = 799;
    pub const kI16x8Add: IrOpcode_Value = 800;
    pub const kI16x8AddSatS: IrOpcode_Value = 801;
    pub const kI16x8Sub: IrOpcode_Value = 802;
    pub const kI16x8SubSatS: IrOpcode_Value = 803;
    pub const kI16x8Mul: IrOpcode_Value = 804;
    pub const kI16x8MinS: IrOpcode_Value = 805;
    pub const kI16x8MaxS: IrOpcode_Value = 806;
    pub const kI16x8Eq: IrOpcode_Value = 807;
    pub const kI16x8Ne: IrOpcode_Value = 808;
    pub const kI16x8LtS: IrOpcode_Value = 809;
    pub const kI16x8LeS: IrOpcode_Value = 810;
    pub const kI16x8GtS: IrOpcode_Value = 811;
    pub const kI16x8GeS: IrOpcode_Value = 812;
    pub const kI16x8UConvertI8x16Low: IrOpcode_Value = 813;
    pub const kI16x8UConvertI8x16High: IrOpcode_Value = 814;
    pub const kI16x8ShrU: IrOpcode_Value = 815;
    pub const kI16x8UConvertI32x4: IrOpcode_Value = 816;
    pub const kI16x8AddSatU: IrOpcode_Value = 817;
    pub const kI16x8SubSatU: IrOpcode_Value = 818;
    pub const kI16x8MinU: IrOpcode_Value = 819;
    pub const kI16x8MaxU: IrOpcode_Value = 820;
    pub const kI16x8LtU: IrOpcode_Value = 821;
    pub const kI16x8LeU: IrOpcode_Value = 822;
    pub const kI16x8GtU: IrOpcode_Value = 823;
    pub const kI16x8GeU: IrOpcode_Value = 824;
    pub const kI16x8RoundingAverageU: IrOpcode_Value = 825;
    pub const kI16x8Q15MulRSatS: IrOpcode_Value = 826;
    pub const kI16x8Abs: IrOpcode_Value = 827;
    pub const kI16x8BitMask: IrOpcode_Value = 828;
    pub const kI16x8ExtMulLowI8x16S: IrOpcode_Value = 829;
    pub const kI16x8ExtMulHighI8x16S: IrOpcode_Value = 830;
    pub const kI16x8ExtMulLowI8x16U: IrOpcode_Value = 831;
    pub const kI16x8ExtMulHighI8x16U: IrOpcode_Value = 832;
    pub const kI16x8ExtAddPairwiseI8x16S: IrOpcode_Value = 833;
    pub const kI16x8ExtAddPairwiseI8x16U: IrOpcode_Value = 834;
    pub const kI8x16Splat: IrOpcode_Value = 835;
    pub const kI8x16ExtractLaneU: IrOpcode_Value = 836;
    pub const kI8x16ExtractLaneS: IrOpcode_Value = 837;
    pub const kI8x16ReplaceLane: IrOpcode_Value = 838;
    pub const kI8x16MoveLane: IrOpcode_Value = 839;
    pub const kI8x16SConvertI16x8: IrOpcode_Value = 840;
    pub const kI8x16Neg: IrOpcode_Value = 841;
    pub const kI8x16Shl: IrOpcode_Value = 842;
    pub const kI8x16ShrS: IrOpcode_Value = 843;
    pub const kI8x16Add: IrOpcode_Value = 844;
    pub const kI8x16AddSatS: IrOpcode_Value = 845;
    pub const kI8x16Sub: IrOpcode_Value = 846;
    pub const kI8x16SubSatS: IrOpcode_Value = 847;
    pub const kI8x16MinS: IrOpcode_Value = 848;
    pub const kI8x16MaxS: IrOpcode_Value = 849;
    pub const kI8x16Eq: IrOpcode_Value = 850;
    pub const kI8x16Ne: IrOpcode_Value = 851;
    pub const kI8x16LtS: IrOpcode_Value = 852;
    pub const kI8x16LeS: IrOpcode_Value = 853;
    pub const kI8x16GtS: IrOpcode_Value = 854;
    pub const kI8x16GeS: IrOpcode_Value = 855;
    pub const kI8x16UConvertI16x8: IrOpcode_Value = 856;
    pub const kI8x16AddSatU: IrOpcode_Value = 857;
    pub const kI8x16SubSatU: IrOpcode_Value = 858;
    pub const kI8x16ShrU: IrOpcode_Value = 859;
    pub const kI8x16MinU: IrOpcode_Value = 860;
    pub const kI8x16MaxU: IrOpcode_Value = 861;
    pub const kI8x16LtU: IrOpcode_Value = 862;
    pub const kI8x16LeU: IrOpcode_Value = 863;
    pub const kI8x16GtU: IrOpcode_Value = 864;
    pub const kI8x16GeU: IrOpcode_Value = 865;
    pub const kI8x16RoundingAverageU: IrOpcode_Value = 866;
    pub const kI8x16Popcnt: IrOpcode_Value = 867;
    pub const kI8x16Abs: IrOpcode_Value = 868;
    pub const kI8x16BitMask: IrOpcode_Value = 869;
    pub const kS128Zero: IrOpcode_Value = 870;
    pub const kS128Const: IrOpcode_Value = 871;
    pub const kS128Not: IrOpcode_Value = 872;
    pub const kS128And: IrOpcode_Value = 873;
    pub const kS128Or: IrOpcode_Value = 874;
    pub const kS128Xor: IrOpcode_Value = 875;
    pub const kS128Select: IrOpcode_Value = 876;
    pub const kS128AndNot: IrOpcode_Value = 877;
    pub const kI8x16Swizzle: IrOpcode_Value = 878;
    pub const kI8x16RelaxedLaneSelect: IrOpcode_Value = 879;
    pub const kI16x8RelaxedLaneSelect: IrOpcode_Value = 880;
    pub const kI32x4RelaxedLaneSelect: IrOpcode_Value = 881;
    pub const kI64x2RelaxedLaneSelect: IrOpcode_Value = 882;
    pub const kF32x4RelaxedMin: IrOpcode_Value = 883;
    pub const kF32x4RelaxedMax: IrOpcode_Value = 884;
    pub const kF64x2RelaxedMin: IrOpcode_Value = 885;
    pub const kF64x2RelaxedMax: IrOpcode_Value = 886;
    pub const kI32x4RelaxedTruncF32x4S: IrOpcode_Value = 887;
    pub const kI32x4RelaxedTruncF32x4U: IrOpcode_Value = 888;
    pub const kI32x4RelaxedTruncF64x2SZero: IrOpcode_Value = 889;
    pub const kI32x4RelaxedTruncF64x2UZero: IrOpcode_Value = 890;
    pub const kI16x8RelaxedQ15MulRS: IrOpcode_Value = 891;
    pub const kI16x8DotI8x16I7x16S: IrOpcode_Value = 892;
    pub const kI32x4DotI8x16I7x16AddS: IrOpcode_Value = 893;
    pub const kI8x16AddReduce: IrOpcode_Value = 894;
    pub const kI16x8AddReduce: IrOpcode_Value = 895;
    pub const kI32x4AddReduce: IrOpcode_Value = 896;
    pub const kI64x2AddReduce: IrOpcode_Value = 897;
    pub const kF32x4AddReduce: IrOpcode_Value = 898;
    pub const kF64x2AddReduce: IrOpcode_Value = 899;
    pub const kI8x16Shuffle: IrOpcode_Value = 900;
    pub const kI8x8Shuffle: IrOpcode_Value = 901;
    pub const kI8x4Shuffle: IrOpcode_Value = 902;
    pub const kI8x2Shuffle: IrOpcode_Value = 903;
    pub const kI8x1Shuffle: IrOpcode_Value = 904;
    pub const kV128AnyTrue: IrOpcode_Value = 905;
    pub const kI64x2AllTrue: IrOpcode_Value = 906;
    pub const kI32x4AllTrue: IrOpcode_Value = 907;
    pub const kI16x8AllTrue: IrOpcode_Value = 908;
    pub const kI8x16AllTrue: IrOpcode_Value = 909;
    pub const kLoadTransform: IrOpcode_Value = 910;
    pub const kLoadLane: IrOpcode_Value = 911;
    pub const kStoreLane: IrOpcode_Value = 912;
    pub const kJSEqual: IrOpcode_Value = 913;
    pub const kJSStrictEqual: IrOpcode_Value = 914;
    pub const kJSLessThan: IrOpcode_Value = 915;
    pub const kJSGreaterThan: IrOpcode_Value = 916;
    pub const kJSLessThanOrEqual: IrOpcode_Value = 917;
    pub const kJSGreaterThanOrEqual: IrOpcode_Value = 918;
    pub const kJSBitwiseOr: IrOpcode_Value = 919;
    pub const kJSBitwiseXor: IrOpcode_Value = 920;
    pub const kJSBitwiseAnd: IrOpcode_Value = 921;
    pub const kJSShiftLeft: IrOpcode_Value = 922;
    pub const kJSShiftRight: IrOpcode_Value = 923;
    pub const kJSShiftRightLogical: IrOpcode_Value = 924;
    pub const kJSAdd: IrOpcode_Value = 925;
    pub const kJSSubtract: IrOpcode_Value = 926;
    pub const kJSMultiply: IrOpcode_Value = 927;
    pub const kJSDivide: IrOpcode_Value = 928;
    pub const kJSModulus: IrOpcode_Value = 929;
    pub const kJSExponentiate: IrOpcode_Value = 930;
    pub const kJSHasInPrototypeChain: IrOpcode_Value = 931;
    pub const kJSInstanceOf: IrOpcode_Value = 932;
    pub const kJSOrdinaryHasInstance: IrOpcode_Value = 933;
    pub const kJSDecrement: IrOpcode_Value = 934;
    pub const kJSIncrement: IrOpcode_Value = 935;
    pub const kJSBitwiseNot: IrOpcode_Value = 936;
    pub const kJSNegate: IrOpcode_Value = 937;
    pub const kJSToLength: IrOpcode_Value = 938;
    pub const kJSToName: IrOpcode_Value = 939;
    pub const kJSToNumber: IrOpcode_Value = 940;
    pub const kJSToNumberConvertBigInt: IrOpcode_Value = 941;
    pub const kJSToBigInt: IrOpcode_Value = 942;
    pub const kJSToBigIntConvertNumber: IrOpcode_Value = 943;
    pub const kJSToNumeric: IrOpcode_Value = 944;
    pub const kJSToObject: IrOpcode_Value = 945;
    pub const kJSToString: IrOpcode_Value = 946;
    pub const kJSParseInt: IrOpcode_Value = 947;
    pub const kJSCloneObject: IrOpcode_Value = 948;
    pub const kJSCreate: IrOpcode_Value = 949;
    pub const kJSCreateArguments: IrOpcode_Value = 950;
    pub const kJSCreateArray: IrOpcode_Value = 951;
    pub const kJSCreateArrayFromIterable: IrOpcode_Value = 952;
    pub const kJSCreateArrayIterator: IrOpcode_Value = 953;
    pub const kJSCreateAsyncFunctionObject: IrOpcode_Value = 954;
    pub const kJSCreateBoundFunction: IrOpcode_Value = 955;
    pub const kJSCreateClosure: IrOpcode_Value = 956;
    pub const kJSCreateCollectionIterator: IrOpcode_Value = 957;
    pub const kJSCreateEmptyLiteralArray: IrOpcode_Value = 958;
    pub const kJSCreateEmptyLiteralObject: IrOpcode_Value = 959;
    pub const kJSCreateGeneratorObject: IrOpcode_Value = 960;
    pub const kJSCreateIterResultObject: IrOpcode_Value = 961;
    pub const kJSCreateKeyValueArray: IrOpcode_Value = 962;
    pub const kJSCreateLiteralArray: IrOpcode_Value = 963;
    pub const kJSCreateLiteralObject: IrOpcode_Value = 964;
    pub const kJSCreateLiteralRegExp: IrOpcode_Value = 965;
    pub const kJSCreateObject: IrOpcode_Value = 966;
    pub const kJSCreateStringWrapper: IrOpcode_Value = 967;
    pub const kJSCreatePromise: IrOpcode_Value = 968;
    pub const kJSCreateStringIterator: IrOpcode_Value = 969;
    pub const kJSCreateTypedArray: IrOpcode_Value = 970;
    pub const kJSGetTemplateObject: IrOpcode_Value = 971;
    pub const kJSLoadProperty: IrOpcode_Value = 972;
    pub const kJSLoadNamed: IrOpcode_Value = 973;
    pub const kJSLoadNamedFromSuper: IrOpcode_Value = 974;
    pub const kJSLoadGlobal: IrOpcode_Value = 975;
    pub const kJSSetKeyedProperty: IrOpcode_Value = 976;
    pub const kJSDefineKeyedOwnProperty: IrOpcode_Value = 977;
    pub const kJSSetNamedProperty: IrOpcode_Value = 978;
    pub const kJSSetPrototypeProperties: IrOpcode_Value = 979;
    pub const kJSDefineNamedOwnProperty: IrOpcode_Value = 980;
    pub const kJSStoreGlobal: IrOpcode_Value = 981;
    pub const kJSDefineKeyedOwnPropertyInLiteral: IrOpcode_Value = 982;
    pub const kJSStoreInArrayLiteral: IrOpcode_Value = 983;
    pub const kJSDeleteProperty: IrOpcode_Value = 984;
    pub const kJSHasProperty: IrOpcode_Value = 985;
    pub const kJSGetSuperConstructor: IrOpcode_Value = 986;
    pub const kJSFindNonDefaultConstructorOrConstruct: IrOpcode_Value = 987;
    pub const kJSHasContextExtension: IrOpcode_Value = 988;
    pub const kJSLoadContextNoCell: IrOpcode_Value = 989;
    pub const kJSLoadContext: IrOpcode_Value = 990;
    pub const kJSStoreContextNoCell: IrOpcode_Value = 991;
    pub const kJSStoreContext: IrOpcode_Value = 992;
    pub const kJSCreateFunctionContext: IrOpcode_Value = 993;
    pub const kJSCreateCatchContext: IrOpcode_Value = 994;
    pub const kJSCreateWithContext: IrOpcode_Value = 995;
    pub const kJSCreateBlockContext: IrOpcode_Value = 996;
    pub const kJSCall: IrOpcode_Value = 997;
    pub const kJSCallForwardVarargs: IrOpcode_Value = 998;
    pub const kJSCallWithArrayLike: IrOpcode_Value = 999;
    pub const kJSCallWithSpread: IrOpcode_Value = 1000;
    pub const kJSWasmCall: IrOpcode_Value = 1001;
    pub const kJSConstructForwardVarargs: IrOpcode_Value = 1002;
    pub const kJSConstructForwardAllArgs: IrOpcode_Value = 1003;
    pub const kJSConstruct: IrOpcode_Value = 1004;
    pub const kJSConstructWithArrayLike: IrOpcode_Value = 1005;
    pub const kJSConstructWithSpread: IrOpcode_Value = 1006;
    pub const kJSAsyncFunctionAwait: IrOpcode_Value = 1007;
    pub const kJSAsyncFunctionEnter: IrOpcode_Value = 1008;
    pub const kJSAsyncFunctionReject: IrOpcode_Value = 1009;
    pub const kJSAsyncFunctionResolve: IrOpcode_Value = 1010;
    pub const kJSCallRuntime: IrOpcode_Value = 1011;
    pub const kJSDetachContextCell: IrOpcode_Value = 1012;
    pub const kJSForInEnumerate: IrOpcode_Value = 1013;
    pub const kJSForInNext: IrOpcode_Value = 1014;
    pub const kJSForInPrepare: IrOpcode_Value = 1015;
    pub const kJSGetIterator: IrOpcode_Value = 1016;
    pub const kJSForOfNext: IrOpcode_Value = 1017;
    pub const kJSLoadMessage: IrOpcode_Value = 1018;
    pub const kJSStoreMessage: IrOpcode_Value = 1019;
    pub const kJSLoadModule: IrOpcode_Value = 1020;
    pub const kJSStoreModule: IrOpcode_Value = 1021;
    pub const kJSGetImportMeta: IrOpcode_Value = 1022;
    pub const kJSGeneratorStore: IrOpcode_Value = 1023;
    pub const kJSGeneratorRestoreContinuation: IrOpcode_Value = 1024;
    pub const kJSGeneratorRestoreContextNoCell: IrOpcode_Value = 1025;
    pub const kJSGeneratorRestoreRegister: IrOpcode_Value = 1026;
    pub const kJSGeneratorRestoreInputOrDebugPos: IrOpcode_Value = 1027;
    pub const kJSFulfillPromise: IrOpcode_Value = 1028;
    pub const kJSPerformPromiseThen: IrOpcode_Value = 1029;
    pub const kJSPromiseResolve: IrOpcode_Value = 1030;
    pub const kJSRejectPromise: IrOpcode_Value = 1031;
    pub const kJSResolvePromise: IrOpcode_Value = 1032;
    pub const kJSStackCheck: IrOpcode_Value = 1033;
    pub const kJSObjectIsArray: IrOpcode_Value = 1034;
    pub const kJSRegExpTest: IrOpcode_Value = 1035;
    pub const kJSDebugger: IrOpcode_Value = 1036;
    pub const kLast: IrOpcode_Value = (-1i32
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1) as u32;

    // Returns true if opcode for common operator.
    #[inline]
    pub unsafe fn IsCommonOpcode(value: IrOpcode_Value) -> bool {
        Self::kStart as i32 <= value as i32 && value as i32 <= Self::kStaticAssert as i32
    }

    // Returns true if opcode for control operator.
    #[inline]
    pub unsafe fn IsControlOpcode(value: IrOpcode_Value) -> bool {
        Self::kStart as i32 <= value as i32 && value as i32 <= Self::kEnd as i32
    }

    // Returns true if opcode for JavaScript operator.
    #[inline]
    pub unsafe fn IsJsOpcode(value: IrOpcode_Value) -> bool {
        Self::kJSEqual as i32 <= value as i32 && value as i32 <= Self::kJSDebugger as i32
    }

    // Returns true if opcode for machine operator.
    #[inline]
    pub unsafe fn IsMachineOpcode(value: IrOpcode_Value) -> bool {
        Self::kWord32Clz as i32 <= value as i32 && value as i32 <= Self::kTraceInstruction as i32
    }

    // Returns true iff opcode is a machine-level constant.
    #[inline]
    pub unsafe fn IsMachineConstantOpcode(value: IrOpcode_Value) -> bool {
        match value {
            Self::kInt32Constant => true,
            Self::kInt64Constant => true,
            Self::kTaggedIndexConstant => true,
            Self::kFloat32Constant => true,
            Self::kFloat64Constant => true,
            Self::kCompressedHeapConstant => true,
            Self::kRelocatableInt32Constant => true,
            Self::kRelocatableInt64Constant => true,
            _ => false,
        }
    }

    // Returns true if opcode for constant operator.
    #[inline]
    pub unsafe fn IsConstantOpcode(value: IrOpcode_Value) -> bool {
        match value {
            Self::kExternalConstant => true,
            Self::kNumberConstant => true,
            Self::kPointerConstant => true,
            Self::kHeapConstant => true,
            Self::kTrustedHeapConstant => true,
            Self::kInt32Constant => true,
            Self::kInt64Constant => true,
            Self::kTaggedIndexConstant => true,
            Self::kFloat32Constant => true,
            Self::kFloat64Constant => true,
            Self::kCompressedHeapConstant => true,
            Self::kRelocatableInt32Constant => true,
            Self::kRelocatableInt64Constant => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IsPhiOpcode(value: IrOpcode_Value) -> bool {
        value as i32 == Self::kPhi as i32 || value as i32 == Self::kEffectPhi as i32
    }

    #[inline]
    pub unsafe fn IsMergeOpcode(value: IrOpcode_Value) -> bool {
        value as i32 == Self::kMerge as i32 || value as i32 == Self::kLoop as i32
    }

    #[inline]
    pub unsafe fn IsIfProjectionOpcode(value: IrOpcode_Value) -> bool {
        Self::kIfTrue as i32 <= value as i32 && value as i32 <= Self::kIfDefault as i32
    }

    // Returns true if opcode terminates control flow in a graph (i.e.
    // respective nodes are expected to have control uses by the graphs {End}
    // node only).
    #[inline]
    pub unsafe fn IsGraphTerminator(value: IrOpcode_Value) -> bool {
        value as i32 == Self::kDeoptimize as i32
            || value as i32 == Self::kReturn as i32
            || value as i32 == Self::kTailCall as i32
            || value as i32 == Self::kTerminate as i32
            || value as i32 == Self::kThrow as i32
    }

    // Returns true if opcode can be inlined.
    #[inline]
    pub unsafe fn IsInlineeOpcode(value: IrOpcode_Value) -> bool {
        value as i32 == Self::kJSConstruct as i32 || value as i32 == Self::kJSCall as i32
    }

    // Returns true if opcode for comparison operator.
    #[inline]
    pub unsafe fn IsComparisonOpcode(value: IrOpcode_Value) -> bool {
        match value {
            Self::kJSEqual => true,
            Self::kJSStrictEqual => true,
            Self::kJSLessThan => true,
            Self::kJSGreaterThan => true,
            Self::kJSLessThanOrEqual => true,
            Self::kJSGreaterThanOrEqual => true,
            Self::kNumberEqual => true,
            Self::kNumberLessThan => true,
            Self::kNumberLessThanOrEqual => true,
            Self::kSpeculativeNumberEqual => true,
            Self::kSpeculativeNumberLessThan => true,
            Self::kSpeculativeNumberLessThanOrEqual => true,
            Self::kReferenceEqual => true,
            Self::kSameValue => true,
            Self::kSameValueNumbersOnly => true,
            Self::kNumberSameValue => true,
            Self::kStringEqual => true,
            Self::kStringLessThan => true,
            Self::kStringLessThanOrEqual => true,
            Self::kStringOrOddballStrictEqual => true,
            Self::kBigIntEqual => true,
            Self::kBigIntLessThan => true,
            Self::kBigIntLessThanOrEqual => true,
            Self::kSpeculativeBigIntEqual => true,
            Self::kSpeculativeBigIntLessThan => true,
            Self::kSpeculativeBigIntLessThanOrEqual => true,
            Self::kWord32Equal => true,
            Self::kWord64Equal => true,
            Self::kInt32LessThan => true,
            Self::kInt32LessThanOrEqual => true,
            Self::kUint32LessThan => true,
            Self::kUint32LessThanOrEqual => true,
            Self::kInt64LessThan => true,
            Self::kInt64LessThanOrEqual => true,
            Self::kUint64LessThan => true,
            Self::kUint64LessThanOrEqual => true,
            Self::kFloat32Equal => true,
            Self::kFloat32LessThan => true,
            Self::kFloat32LessThanOrEqual => true,
            Self::kFloat64Equal => true,
            Self::kFloat64LessThan => true,
            Self::kFloat64LessThanOrEqual => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IsContextChainExtendingOpcode(value: IrOpcode_Value) -> bool {
        Self::kJSCreateFunctionContext as i32 <= value as i32 && value as i32 <= Self::kJSCreateBlockContext as i32
    }
}
